use std::{fs, process::Command};
#[test]
fn player_reads_bundle_from_another_working_directory() {
    let dir = std::env::temp_dir().join(format!("vay-check-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(Command::new(env!("CARGO_BIN_EXE_vay-engine"))
        .arg("--export-sample")
        .arg(&dir)
        .status()
        .unwrap()
        .success());
    let player = dir
        .join("SignalRun")
        .join(format!("vay-player{}", std::env::consts::EXE_SUFFIX));
    let check = || {
        Command::new(&player)
            .arg("--check-game")
            .current_dir(&dir)
            .output()
            .unwrap()
            .status
            .success()
    };
    assert!(check());
    fs::write(dir.join("SignalRun/game.json"), b"{}").unwrap();
    assert!(!check());
    fs::remove_dir_all(dir).unwrap();
}
