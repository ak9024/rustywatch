use std::{
    collections::HashMap,
    fs::{metadata, remove_file},
    io::Error,
    process::{Child, Command},
};

pub fn remove(binary_path: &str) -> bool {
    match metadata(binary_path) {
        Ok(_) => remove_file(binary_path).is_ok(),
        Err(_) => true,
    }
}

pub fn exists(binary_path: &str) -> bool {
    metadata(binary_path).is_ok()
}

pub fn restart(
    binary_path: &str,
    cmd_arg: Option<&Vec<String>>,
    env_vars: &HashMap<String, String>,
    work_dir: &str,
) -> Result<Child, Error> {
    let mut cmd = Command::new(binary_path);
    if let Some(args) = cmd_arg {
        cmd.args(args);
    }
    cmd.current_dir(work_dir).envs(env_vars).spawn()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::File;
    use tempfile::tempdir;

    #[test]
    fn test_remove() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test_binary");
        File::create(&file_path).unwrap();

        assert!(remove(file_path.to_str().unwrap()));
        assert!(!exists(file_path.to_str().unwrap()));
    }

    #[test]
    fn test_exists() {
        let dir = tempdir().unwrap();
        let file_path = dir.path().join("test_binary");

        assert!(!exists(file_path.to_str().unwrap()));
        File::create(&file_path).unwrap();
        assert!(exists(file_path.to_str().unwrap()));
    }

    #[test]
    fn test_restart() {
        // Run an existing binary: executing a file this test just wrote can fail with
        // ETXTBSY when a parallel test forks while the file is still open for writing.
        let args = vec!["Test".to_string()];
        let mut child = restart("/bin/echo", Some(&args), &HashMap::new(), ".").unwrap();

        assert!(child.wait().unwrap().success());
    }
}
