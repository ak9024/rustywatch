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

fn is_alive(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .output()
        .unwrap()
        .status
        .success()
}

#[test]
fn a_change_restarts_a_command_that_never_exits() {
    let root = tempfile::tempdir().unwrap();
    let app = root.path().join("app");
    // Outside the watched directory, so writing it does not trigger a reload.
    let log = root.path().join("pids");
    fs::create_dir(&app).unwrap();
    fs::write(app.join("main.txt"), "one").unwrap();
    // The pid is that of `sleep`, a grandchild of rustywatch: killing only the
    // shell would leave it running. It expires on its own if the test dies.
    fs::write(
        root.path().join("rustywatch.yaml"),
        "workspaces:\n- dir: app\n  cmd: 'sleep 40 & echo $! >> ../pids; wait'\n",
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
    assert!(!is_alive(&first), "the previous process is still running");
}
