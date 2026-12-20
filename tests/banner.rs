use std::process::Command;

#[test]
fn banner_exits_without_graphics_or_terminal_escapes() {
    let out = Command::new(env!("CARGO_BIN_EXE_vay-engine"))
        .arg("--banner")
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(!text.contains('\x1b'));
    assert!(text.starts_with("█████████"));
    assert!(text.contains(env!("CARGO_PKG_VERSION")));
    assert!(text.contains("VAY STUDIOS"));
}

#[test]
fn self_test_does_not_print_the_banner() {
    let out = Command::new(env!("CARGO_BIN_EXE_vay-engine"))
        .arg("--self-test")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(!String::from_utf8_lossy(&out.stdout).contains("█████████"));
}

#[cfg(unix)]
#[test]
fn standalone_shell_matches_engine() {
    let shell = Command::new("bash").arg("scripts/vay.sh").output().unwrap();
    assert!(shell.status.success());
    let engine = Command::new(env!("CARGO_BIN_EXE_vay-engine"))
        .arg("--banner")
        .output()
        .unwrap();
    assert!(engine.status.success());
    let rows = String::from_utf8(shell.stdout).unwrap();
    assert_eq!(rows.lines().count(), 20);
    assert!(engine.stdout.starts_with(rows.as_bytes()));
}
