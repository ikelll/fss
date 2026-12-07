use std::process::Command;

fn binary() -> &'static str {
    env!("CARGO_BIN_EXE_fss")
}

#[test]
#[cfg(target_os = "linux")]
fn json_handles_non_utf8_names_on_unix() {
    {
        use std::{fs, os::unix::ffi::OsStrExt};
        let dir = tempfile::tempdir().unwrap();
        let name = std::ffi::OsStr::from_bytes(b"bad-\xff");
        fs::write(dir.path().join(name), b"x").unwrap();
        let output = Command::new(binary())
            .arg("--format")
            .arg("json")
            .arg(dir.path())
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(String::from_utf8_lossy(&output.stdout).contains("bad-"));
    }
}

#[test]
fn parallel_cli_matches_serial_summary() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("a"), b"aa").unwrap();
    std::fs::create_dir(dir.path().join("d")).unwrap();
    std::fs::write(dir.path().join("d/b"), b"bbb").unwrap();
    let args = ["--format", "json", dir.path().to_str().unwrap()];
    let serial = Command::new(binary()).args(args).output().unwrap();
    let parallel = Command::new(binary())
        .args([
            "--threads",
            "2",
            "--format",
            "json",
            dir.path().to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert_eq!(serial.status.success(), parallel.status.success());
    let left: serde_json::Value = serde_json::from_slice(&serial.stdout).unwrap();
    let right: serde_json::Value = serde_json::from_slice(&parallel.stdout).unwrap();
    assert_eq!(left["apparent"], right["apparent"]);
    assert_eq!(left["files"], right["files"]);
}
