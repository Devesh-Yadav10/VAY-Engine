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

#[test]
fn standalone_copper_crossing() {
    let dir = std::env::temp_dir().join(format!("vay-copper-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    assert!(Command::new(env!("CARGO_BIN_EXE_vay-engine"))
        .arg("--export-copper")
        .arg(&dir)
        .status()
        .unwrap()
        .success());
    let bundle = dir.join("CopperCrossing");
    let player = bundle.join(format!("vay-player{}", std::env::consts::EXE_SUFFIX));
    assert!(Command::new(player)
        .arg("--check-game")
        .current_dir(&dir)
        .status()
        .unwrap()
        .success());
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(bundle.join("game.json")).unwrap()).unwrap();
    assert_eq!(data["level"]["title"], "Copper Crossing");
    fs::remove_dir_all(dir).unwrap();
}
