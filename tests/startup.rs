#![cfg(unix)]

use std::{fs, path::Path, process::Command};

fn launcher(root: &Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_skylauncher"));
    command
        .arg("--diagnostics")
        .env_remove("DISPLAY")
        .env_remove("WAYLAND_DISPLAY")
        .env("XDG_STATE_HOME", root.join("state"))
        .env("XDG_CACHE_HOME", root.join("cache"))
        .env("MI_LAUNCHER_DATA", root.join("data"));
    command
}

#[test]
fn diagnostics_reports_missing_python_without_a_display() {
    let root = tempfile::tempdir().unwrap();
    let result = launcher(root.path())
        .env("MI_LAUNCHER_PYTHON", root.path().join("missing-python"))
        .output()
        .unwrap();
    assert!(!result.status.success());
    let report = String::from_utf8_lossy(&result.stdout);
    assert!(report.contains("Python"), "{report}");
    let logs = root.path().join("state/skylauncher/logs");
    for file in ["launcher.log", "backend.log", "crash.log"] {
        assert!(logs.join(file).is_file(), "{file}");
    }
}

#[test]
fn diagnostics_reports_an_unwritable_cache() {
    let root = tempfile::tempdir().unwrap();
    fs::write(root.path().join("cache"), b"not a directory").unwrap();
    let result = launcher(root.path()).output().unwrap();
    assert!(!result.status.success());
    let report = String::from_utf8_lossy(&result.stdout);
    assert!(report.contains("caché"), "{report}");
}

#[test]
fn diagnostics_classifies_backend_stderr_without_saving_payloads() {
    use std::os::unix::fs::PermissionsExt;

    let root = tempfile::tempdir().unwrap();
    let python = root.path().join("interpreter");
    fs::write(
        &python,
        "#!/bin/sh\nprintf '%s\\n' 'ModuleNotFoundError: synthetic-secret' >&2\nexit 1\n",
    )
    .unwrap();
    fs::set_permissions(&python, fs::Permissions::from_mode(0o700)).unwrap();
    let result = launcher(root.path())
        .env("MI_LAUNCHER_PYTHON", python)
        .output()
        .unwrap();
    assert!(!result.status.success());
    let logs = root.path().join("state/skylauncher/logs");
    assert!(fs::read_to_string(logs.join("backend.log"))
        .unwrap()
        .contains("ModuleNotFoundError"));
    for entry in fs::read_dir(logs).unwrap() {
        assert!(!fs::read_to_string(entry.unwrap().path())
            .unwrap()
            .contains("synthetic-secret"));
    }
}
