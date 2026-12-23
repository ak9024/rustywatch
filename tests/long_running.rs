//! A command that never exits must still be restarted when a file changes.
#![cfg(unix)]

use std::{
    fs,
    path::Path,
    process::{Child, Command},
    thread::sleep,
    time::{Duration, Instant},
};

struct KillOnDrop(Child);

impl Drop for KillOnDrop {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

/// Waits until `log` holds at least `count` pids, one per command start.
fn wait_for_starts(log: &Path, count: usize) -> Vec<String> {
    let deadline = Instant::now() + Duration::from_secs(15);
    loop {
        let pids: Vec<String> = fs::read_to_string(log)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect();
        if pids.len() >= count {
            return pids;
        }
        assert!(
            Instant::now() < deadline,
            "command started {} time(s), expected {count}",
            pids.len()
        );
        sleep(Duration::from_millis(50));
    }
}

/// Waits until `pid` is gone. A zombie counts: it is dead, just not reaped yet.
fn wait_for_exit(pid: &str) {
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let output = Command::new("ps")
            .args(["-o", "stat=", "-p", pid])
            .output()
            .unwrap();
        let stat = String::from_utf8_lossy(&output.stdout).trim().to_string();
        if stat.is_empty() || stat.starts_with('Z') {
            return;
        }
        assert!(Instant::now() < deadline, "process {pid} is still running");
        sleep(Duration::from_millis(50));
    }
}

/// Runs `cmd`, which must append a pid to `../pids`, edits a watched file, and
/// returns the pid of the first run once the command has started again.
fn first_pid_after_restart(cmd: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    // Outside the watched directory, so writing it does not trigger a reload.
    let log = root.path().join("pids");
    fs::create_dir(&app).unwrap();
    fs::write(app.join("main.txt"), "one").unwrap();
    fs::write(
        root.path().join("rustywatch.yaml"),
        format!("workspaces:\n- dir: app\n  cmd: '{cmd}'\n"),
    )
    .unwrap();

    let _rustywatch = KillOnDrop(
        Command::new(env!("CARGO_BIN_EXE_rustywatch"))
            .current_dir(root.path())
            .spawn()
            .unwrap(),
    );

    let first = wait_for_starts(&log, 1)[0].clone();
    // Let the platform watcher register before the edit.
    sleep(Duration::from_secs(1));
    fs::write(app.join("main.txt"), "two").unwrap();

    wait_for_starts(&log, 2);
    first
}

// The logged pid is that of `sleep`, a grandchild of rustywatch: killing only
// the shell would leave it running. It expires on its own if a test dies.

#[test]
fn a_change_restarts_a_command_that_never_exits() {
    let first = first_pid_after_restart("sleep 40 & echo $! >> ../pids; wait");
    wait_for_exit(&first);
}

#[test]
fn a_detached_process_does_not_block_the_next_reload() {
    // The shell exits at once, so `sleep` is orphaned and keeps the pipes open.
    first_pid_after_restart("sleep 40 & echo $! >> ../pids");
}
