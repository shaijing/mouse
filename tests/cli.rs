use std::{env, fs, process::Command};

fn check() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_mouse"));
    cmd.arg("--check-config").env_remove("MOUSE_CONFIG");
    cmd
}

#[test]
fn check_config_respects_precedence() {
    let root = env::temp_dir().join(format!("mouse-test-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let xdg = root.join("mouse");
    fs::create_dir(&xdg).unwrap();
    let file = xdg.join("mouse.toml");
    let missing = root.join("missing.toml");

    let output = check().env("XDG_CONFIG_HOME", &root).output().unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("built-in defaults"));

    fs::write(&file, "scroll_sensitivity = 0").unwrap();
    let output = check().env("XDG_CONFIG_HOME", &root).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("scroll_sensitivity"));

    fs::write(&file, "trackpad_reverse = true").unwrap();
    let output = check()
        .env("XDG_CONFIG_HOME", &root)
        .env("MOUSE_CONFIG", &missing)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("missing.toml"));

    let output = check()
        .env("MOUSE_CONFIG", &missing)
        .arg("--config")
        .arg(&file)
        .output()
        .unwrap();
    assert!(output.status.success());
    assert!(output.stderr.is_empty());
    assert!(String::from_utf8_lossy(&output.stdout).contains("mouse.toml"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn invalid_arguments_fail_before_startup() {
    for args in [
        &["--config"][..],
        &["--unknown"],
        &["--config", "--check-config"],
        &["--config", "a", "--config", "b"],
    ] {
        let output = check().args(args).output().unwrap();
        assert_eq!(output.status.code(), Some(2));
    }
}

#[test]
fn help_and_version_skip_config_loading() {
    for (flag, expected) in [
        ("--help", "--check-config"),
        ("--version", env!("CARGO_PKG_VERSION")),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_mouse"))
            .env("MOUSE_CONFIG", "missing.toml")
            .arg(flag)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert!(output.stderr.is_empty());
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected));
    }
}

#[test]
fn runtime_logs_use_local_time_and_respect_filters() {
    for (level, zone, offset) in [
        ("info", "Asia/Shanghai", "+08:00"),
        ("error", "UTC", "+00:00"),
        ("off", "UTC", "+00:00"),
    ] {
        // An unreadable path exercises startup without installing an event tap.
        let output = Command::new(env!("CARGO_BIN_EXE_mouse"))
            .env("TZ", zone)
            .env("RUST_LOG", level)
            .args(["--config", "/dev/null/mouse.toml"])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        let log = String::from_utf8(output.stderr).unwrap();
        if level == "off" {
            assert!(log.is_empty());
            continue;
        }
        assert!(log.contains("ERROR"), "{log}");
        assert_eq!(log.contains("INFO"), level == "info");
        assert!(!log.contains('\x1b'));
        for line in log.lines() {
            assert!(
                line.split_whitespace().next().unwrap().ends_with(offset),
                "{line}"
            );
        }
    }
}
