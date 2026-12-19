<img src="assets/vay.png" width="132" alt="VAY">

# VAY Engine 0.4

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
| Edit pegs | Freeze play. Select or drag a peg, click free space to add one, or use Delete in the inspector. Each committed change clears the round. |
| Undo / Redo | In edit mode, step through 64 peg edits. Loading or restoring a board clears history. |
| Camera / Fit | Zoom up to 4×, right-drag to pan, or fit the full board. Zoom affects the view only. |
| Gravity / Bounce | Change acceleration live or restart with new restitution |
| Save scene / Load | Overwrite or read scene.local.json in the working directory |
| Restore factory board | Restore embedded settings and geometry in memory |

## Scene editor

Choose **Edit pegs** to open the scene panel on the right. Expand **Pegs** to select an object by name. **Focus** centers the camera as far as the board edges allow. The hierarchy currently lists the board’s static pegs and shows a read-only count of runtime balls.

1. Choose a peg in the list or on the board. Rename it, adjust X and Y, set the clockwise angle or scale from 0.5× to 2×. The outline previews the transform. Red marks an invalid placement.
2. Choose **Apply** to commit or **Revert** to discard. Apply before changing selection, dragging, leaving edit mode or saving. **Snap** rounds coordinates to quarter units. A completed drag counts as one undo step.
3. **Duplicate** places a copy on a nearby free spot along the same row or column. **Delete** removes the selection. Both operations support undo and redo.
4. Choose **Play** and drop a ball. Scale changes both the sprite and its circular physics collider. Rotation changes the sprite only. Use an asymmetric sprite to see the angle clearly.

Old coordinate pairs still load. New saves use objects with position, degrees, scale and name. The Rust field `Scene.pegs` now holds `Vec<Peg>`. Construct a default peg with `Peg::new(position)`. Keep a copy of older saves if you plan to use an older editor.

## Sprite browser

Open **Browse sprites** to preview the 12-frame Orbit animation. Assign it to pegs to see the entire board animate, then switch the pegs back to Jade. The shared clock runs at 1–30 FPS. Pause animation and use Step for frame inspection. The preview can advance while physics is paused.

1. Put a PNG in the working directory's `sprites/` folder. Use a square for a still image or a single horizontal row of equal square frames. For example, a 768 × 64 image plays as 12 frames.
2. Click **Refresh**, select the thumbnail or name from the list, then choose **Use for balls** or **Use for pegs**.
3. Save the scene to store filenames and playback speed. A missing file falls back to a built-in sprite. Restore the file and refresh to reconnect it.

The browser reads the first 32 PNG files in filename order. Each image can contain up to 64 frames within 2048 × 512 pixels and 4 MiB. Use trusted local artwork. Local sprites are ignored by Git and excluded from the executable. Distribute any custom PNGs separately in a `sprites/` folder alongside the demo and launch from that directory.

## Build a demo

On main, Windows CI retains a **DropLab-Windows-Debug** artifact for seven days. Extract the archive before running the executable. This is a test build.


Run `./scripts/export.ps1` on Windows to build and package the executable in `dist/DropLab-Windows.zip`. The board and script are embedded at compile time. To ship your own layout, copy the saved JSON into `assets/board.json` and rebuild. Local saves, scores and active balls stay out of the archive. This packages Drop Lab only.

## Architecture

- [Simulation](src/lib.rs) owns a hecs world. Static discs have geometry. Moving discs also have a Rapier body handle and lifetime. The fixed 120 Hz loop caps elapsed time at 100 ms, limits active balls to 32 and removes stalled balls after 12 seconds.
- [Desktop application](src/main.rs) uses egui through eframe's wgpu backend. The [graphics module](src/graphics.rs) maps clicks through the camera and draws cached textures. The example draws shaded sprites, contact-style shadows and finish particles, scores exits and synthesizes tones with rodio. World coordinates span 16 by 9 units with Y increasing downwards.
- [Launch script](assets/launch.lua) returns a function from drop position to horizontal speed. Only embed trusted project scripts. The host clamps speed to 12 units per second in either direction.
- [Board](assets/board.json) stores gravity, bounce and up to 256 pegs. The loader rejects malformed settings and overlapping placements before replacing the running scene.

Run `cargo fmt --check`, `cargo test --locked` and `cargo build --locked` before merging. Tests exercise the simulation, scripting, scoring and headless editor geometry. Windows CI smoke-tests packaging with a debug build. Check GPU presentation, audio and the release build on a desktop.

## Roadmap

1. Extend scene editing to runtime objects and add undo for physics settings.
2. Add 2D light maps, shadow occlusion, script reload and reusable project export.
3. Prototype a separate 3D viewport with depth testing, glTF meshes, lighting and Rapier 3D. Keep the 2D example working throughout.

Commercial games live in separate repositories and have no build dependency on this prototype.
