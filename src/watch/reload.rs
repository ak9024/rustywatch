use crate::{
    config::schema::{CommandType, Workspace},
    watch::{binary, command},
};
use binary::{exists, remove, restart};
use command::{buf_reader_async, exec};
use futures::future::join_all;
use log::{error, info, warn};
use std::collections::HashMap;
use std::env;
use std::path::Path;
use std::process::Child;
use std::time::Duration;
use sysinfo::{Pid, System};
use tokio::{sync::watch, time::timeout};

/// How long to wait for the output of a killed command to end.
const STOP_TIMEOUT: Duration = Duration::from_secs(2);

/// Kills `root` and everything it started. Commands run through a shell, so
/// killing only the direct child would leave the real process running.
// shortcut: a process whose parent already exited is not found and keeps running. Process groups would
// find it, but then Ctrl-C in the terminal no longer reaches the commands.
fn kill_tree(root: u32) {
    let mut system = System::new();
    system.refresh_processes();

    let mut tree = vec![Pid::from_u32(root)];
    let mut next = 0;
    while next < tree.len() {
        let parent = tree[next];
        tree.extend(
            system
                .processes()
                .iter()
                .filter(|(_, process)| process.parent() == Some(parent))
                .map(|(pid, _)| *pid),
        );
        next += 1;
    }

    // Parents first, so a supervisor cannot respawn a child we just killed.
    for process in tree.iter().filter_map(|pid| system.process(*pid)) {
        process.kill();
    }
}

/// Execute commands based on CommandType
/// Commands are executed in the specified working directory
///
/// A message on `stop` kills the commands that are still running.
async fn execute_commands(
    cmd: &CommandType,
    env_vars: &HashMap<String, String>,
    work_dir: &str,
    stop: &watch::Receiver<()>,
) {
    let tasks: Vec<_> = cmd
        .iter()
        .filter(|c| !c.trim().is_empty())
        .map(|c| {
            let c = c.to_string();
            let env_vars = env_vars.clone();
            let work_dir = work_dir.to_string();
            let mut stop = stop.clone();
            async move {
                match exec(&c, &env_vars, &work_dir).await {
                    Ok(child) => {
                        let pid = child.id();
                        let output = buf_reader_async(child);
                        tokio::pin!(output);

                        let result = tokio::select! {
                            result = &mut output => result,
                            Ok(()) = stop.changed() => {
                                if let Some(pid) = pid {
                                    kill_tree(pid);
                                }
                                // A survivor can hold the pipes open forever, which would
                                // block every later reload.
                                match timeout(STOP_TIMEOUT, output).await {
                                    Ok(result) => result,
                                    Err(_) => {
                                        warn!("`{}` left a process running in the background", c);
                                        Ok(())
                                    }
                                }
                            }
                        };
                        if let Err(e) = result {
                            error!("Failed to read command output: {}", e);
                        }
                    }
                    Err(e) => error!("Failed to run command: {}", e),
                }
            }
        })
        .collect();

    // `CommandType::Multiple` runs every command in parallel, not in sequence.
    join_all(tasks).await;
}

/// Resolves `bin_path` to an absolute path.
///
/// Absolute paths are used as-is; relative paths resolve against
/// `cwd + work_dir + bin_path`, i.e. relative to the workspace directory rather
/// than to the process working directory.
pub fn resolve_bin_path(bin_path: &str, work_dir: &str) -> String {
    if Path::new(bin_path).is_absolute() {
        return bin_path.to_string();
    }

    env::current_dir()
        .map(|cwd| {
            cwd.join(work_dir)
                .join(bin_path)
                .to_string_lossy()
                .to_string()
        })
        .unwrap_or_else(|_| {
            Path::new(work_dir)
                .join(bin_path)
                .to_string_lossy()
                .to_string()
        })
}

/// Kills any previously spawned binary, runs the workspace command(s), then
/// respawns the binary at `bin_path` if one is configured.
///
/// `running_binary` is updated in place: it holds the newly spawned child, or
/// `None` when the workspace has no binary or the build did not produce one.
///
/// A message on `stop` kills the commands that are still running, which lets
/// this return even if one of them never exits by itself.
pub async fn reload(
    running_binary: &mut Option<Child>,
    workspace: &Workspace,
    env_vars: &HashMap<String, String>,
    stop: &watch::Receiver<()>,
) {
    let work_dir = workspace.dir.as_str();

    // Kill old binary if running
    if let Some(ref mut child) = running_binary {
        match child.kill() {
            Ok(_) => info!("Restarting..."),
            Err(e) => error!("Failed to restart binary: {:?}", e.to_string()),
        }
    }

    let Some(bin_path) = workspace.bin_path.as_deref() else {
        execute_commands(&workspace.cmd, env_vars, work_dir, stop).await;
        return;
    };

    let absolute_bin_path = resolve_bin_path(bin_path, work_dir);

    if !remove(&absolute_bin_path) {
        error!("Failed to remove stale binary: {}", absolute_bin_path);
        return;
    }

    if !exists(&absolute_bin_path) {
        execute_commands(&workspace.cmd, env_vars, work_dir, stop).await;
    }

    // Prevent restart in test environment
    if cfg!(test) {
        return;
    }

    // Skip restart if binary doesn't exist after build
    if !exists(&absolute_bin_path) {
        *running_binary = None;
        return;
    }

    // Restart the binary using absolute path
    match restart(
        &absolute_bin_path,
        workspace.bin_arg.as_ref(),
        env_vars,
        work_dir,
    ) {
        Ok(child) => *running_binary = Some(child),
        Err(e) => {
            error!("Failed to restart binary: {:?}", e.to_string());
            error!("Please check your <bin_path>: {}", absolute_bin_path);
            *running_binary = None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::process::Command;

    #[tokio::test]
    async fn test_reload_with_no_binary() {
        let mut running_binary = None;
        let workspace = Workspace::new(".").cmd("echo test");
        let env_vars = HashMap::new();

        reload(
            &mut running_binary,
            &workspace,
            &env_vars,
            &watch::channel(()).1,
        )
        .await;
        assert!(running_binary.is_none());
    }

    #[tokio::test]
    async fn test_reload_with_binary() {
        let mut running_binary = Some(Command::new("sleep").arg("1000").spawn().unwrap());
        let workspace = Workspace::new(".")
            .cmd("echo test")
            .bin_path("test_binary")
            .bin_arg(["arg1", "arg2"]);
        let env_vars = HashMap::new();

        reload(
            &mut running_binary,
            &workspace,
            &env_vars,
            &watch::channel(()).1,
        )
        .await;
        assert!(running_binary.is_some());
    }

    #[tokio::test]
    async fn test_reload_with_multiple_commands() {
        let mut running_binary = None;
        let workspace = Workspace::new(".").cmds(["echo first", "echo second", "echo third"]);
        let env_vars = HashMap::new();

        reload(
            &mut running_binary,
            &workspace,
            &env_vars,
            &watch::channel(()).1,
        )
        .await;
        assert!(running_binary.is_none());
    }

    #[tokio::test]
    async fn test_reload_skips_blank_commands() {
        let mut running_binary = None;
        let workspace = Workspace::new(".");
        let env_vars = HashMap::new();

        reload(
            &mut running_binary,
            &workspace,
            &env_vars,
            &watch::channel(()).1,
        )
        .await;
        assert!(running_binary.is_none());
    }

    #[test]
    fn test_resolve_bin_path_keeps_absolute() {
        assert_eq!(resolve_bin_path("/usr/bin/echo", "api"), "/usr/bin/echo");
    }

    #[test]
    fn test_resolve_bin_path_joins_workspace_dir() {
        let resolved = resolve_bin_path("target/debug/api", "api");
        let expected = env::current_dir()
            .unwrap()
            .join("api")
            .join("target/debug/api");

        assert_eq!(resolved, expected.to_string_lossy());
    }
}
