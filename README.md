<img src="docs/terminal.png" width="320" alt="VAY in copper and teal terminal blocks">

# VAY Engine 1.0.1

A private Rust engine for 2D games at VAY Studios. Start with **Blank 2D scene** or open **Copper Crossing** to inspect a complete platformer. **Drop Lab** and **Signal Run** retain their dedicated editors.

Run `bash scripts/vay.sh` or `cargo run --locked -- --banner` for the [source engraving](src/main.rs) without opening the editor. The launcher and toolbar logo use the same block lettering.

## Start here

[User guide](docs/Guide.md) covers installation, recovery, scene creation, collision settings, Lua callbacks, keyboard controls and game export.

| Entry point | Use |
| --- | --- |
| Blank 2D | Build a top-down game or platformer with up to 16 linked scenes. |
| Copper Crossing | Inspect a side-scrolling game with a follow camera, HUD and parented artwork. |
| Drop Lab | Edit a Rapier pegboard with animated sprites, sound and finish effects. |
| Signal Run | Paint terrain and change a timed collection game with Lua. |

## Private Windows builds

On private pushes to main, [Engine checks](https://github.com/vaytechlounge/VAY-Engine/actions/workflows/ci.yml) builds optimized x64 binaries and retains the installer, portable editor and two standalone games for 14 days. These builds are unsigned. The installer is per-user. The portable editor writes to the working directory.

## Run on Windows

Install stable Rust with the MSVC toolchain and Visual Studio Build Tools with Desktop development with C++. Use a recent graphics driver. From PowerShell:

```powershell
git clone https://github.com/vaytechlounge/VAY-Engine.git
Set-Location VAY-Engine
cargo run --locked
```

On Debian or Ubuntu install build-essential, pkg-config and libasound2-dev alongside Rust. Run from a graphical session with a wgpu-compatible adapter. Audio is optional at runtime.

## Packaging and tests

From the repository root in PowerShell with Rust and Inno Setup 6 installed, use a fresh output directory for sample exports.

```powershell
cargo fmt --check
cargo test --locked
cargo build --release --locked
./target/release/vay-engine.exe --self-test
./scripts/package.ps1
./target/release/vay-engine.exe --export-sample dist
./target/release/vay-engine.exe --export-copper dist
./dist/SignalRun/vay-player.exe --check-game
./dist/CopperCrossing/vay-player.exe --check-game
```

The installer definition is in [packaging/VAY.iss](packaging/VAY.iss). The release workflow installs into a temporary directory, verifies the guide, runs the installed self-test and checks uninstallation. The self-test checks the template, logo, headless launcher drawing and scripted launch. The player check loads game data without a display. Neither replaces a desktop graphics and audio test.

Version 1 reads v0.9 single-scene builder projects as one-scene sequences. New project files can reference code and multiple scenes. Keep old backups when switching editor versions. The maximum serialized project size is 8 MiB.

## Distribution status

This is a private development build. No public license has been selected. Before sharing externally, review the code license, VAY logo and sprite permissions, dependency notices, and any assets included with a game. Commercial game projects remain separate.

## Architecture

- [Scene sequencing](src/builder/sequence.rs) maintains the ordered campaign while editing one active scene. [Recovery](src/recovery.rs) commits changed snapshots using same-directory renames.

- [Reusable objects](src/objects.rs) store a name, position, circular bounds and game-specific behavior. [Signal Run](src/signal.rs) uses these objects for its level and separate live state. [Project storage](src/project.rs) validates templates, snapshots and player bundles.

- [Simulation](src/lib.rs) owns a hecs world. Static discs have geometry. Moving discs also have a Rapier body handle and lifetime. The fixed 120 Hz loop caps elapsed time at 100 ms, limits active balls to 32 and removes stalled balls after 12 seconds.
- [Desktop application](src/main.rs) uses egui through eframe's wgpu backend. The [graphics module](src/graphics.rs) maps clicks through the camera and draws cached textures. The example draws shaded sprites, contact-style shadows and finish particles, scores exits and synthesizes tones with rodio. World coordinates span 16 by 9 units with Y increasing downwards.
- [Launch script](assets/launch.lua) returns a function from drop position to horizontal speed. Only embed trusted project scripts. The host clamps speed to 12 units per second in either direction.
- [Board](assets/board.json) stores gravity, bounce and up to 256 pegs. The loader rejects malformed settings and overlapping placements before replacing the running scene.

Run `cargo fmt --check`, `cargo test --locked` and `cargo build --locked` before merging. Tests exercise the simulation, scripting, scoring and headless editor geometry. Windows CI checks optimized packaging. Check GPU presentation, audio and the release build on a desktop.

## Roadmap

1. Improve per-object editing and undo for physics settings.
2. Extend the pilot light to multiple sources and support custom terrain textures.
3. Prototype a separate 3D viewport with depth testing, glTF meshes, lighting and Rapier 3D. Keep the 2D example working throughout.

Commercial games live in separate repositories and have no build dependency on this prototype.
