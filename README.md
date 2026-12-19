# VAY Engine

A small Rust engine for 2D experiments at VAY Studios. The first example, **Drop Lab**, is a playable pegboard and a live scene editor. Try to land a ball in the 100-point lane, remove the middle peg, then repeat the same drop.

## Run on Windows

Install stable Rust with the MSVC toolchain and Visual Studio Build Tools with Desktop development with C++. Use a recent graphics driver. From PowerShell:

```powershell
git clone https://github.com/vaytechlounge/VAY-Engine.git
Set-Location VAY-Engine
cargo run --locked
```

On Debian or Ubuntu install build-essential, pkg-config and libasound2-dev alongside Rust. Run from a graphical session with a wgpu-compatible adapter. Audio is optional at runtime.

| Control | Effect |
| --- | --- |
| Click in Play | Drop at the pointer's horizontal position |
| Space / R | Pause or resume / clear the round |
| Edit pegs | Freeze play. Click a peg to remove it or a free spot to add one. Each edit clears the round. |
| Gravity / Bounce | Change acceleration live or restart with new restitution |
| Save scene / Load | Overwrite or read scene.local.json in the working directory |
| Restore factory board | Restore embedded settings and geometry in memory |

## Build a demo

Run `./scripts/export.ps1` on Windows to build and package the executable in `dist/DropLab-Windows.zip`. The board and script are embedded at compile time. To ship your own layout, copy the saved JSON into `assets/board.json` and rebuild. Local saves, scores and active balls stay out of the archive. This packages Drop Lab only.

## Architecture

- [Simulation](src/lib.rs) owns a hecs world. Static discs have geometry. Moving discs also have a Rapier body handle and lifetime. The fixed 120 Hz loop caps elapsed time at 100 ms, limits active balls to 32 and removes stalled balls after 12 seconds.
- [Desktop application](src/main.rs) uses egui through eframe's wgpu backend. It draws procedural discs, contact-style shadows and finish particles, scores exits and synthesizes tones with rodio. World coordinates span 16 by 9 units with Y increasing downwards.
- [Launch script](assets/launch.lua) returns a function from drop position to horizontal speed. Only embed trusted project scripts. The host clamps speed to 12 units per second in either direction.
- [Board](assets/board.json) stores gravity, bounce and up to 256 peg centers. The loader rejects malformed settings and overlapping placements before replacing the running scene.

Run `cargo fmt --check`, `cargo test --locked` and `cargo build --locked` before merging. Tests exercise the simulation, scripting, scoring and headless editor geometry. Check GPU presentation, audio and Windows packaging on a desktop.

## Roadmap

1. Add texture handles, sprite batches, camera transforms, an audio mixer and scene undo.
2. Add 2D light maps, shadow occlusion, script reload and reusable project export.
3. Prototype a separate 3D viewport with depth testing, glTF meshes, lighting and Rapier 3D. Keep the 2D example working throughout.

Commercial games live in separate repositories and have no build dependency on this prototype.
