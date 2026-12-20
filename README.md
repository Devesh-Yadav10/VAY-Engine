<img src="assets/vay.png" width="132" alt="VAY">

# VAY Engine 0.9

A private Rust engine for 2D games at VAY Studios. Start with **Blank 2D scene** or open **Copper Crossing** to inspect a complete platformer. **Drop Lab** and **Signal Run** retain their dedicated editors.

## Make a game from a blank scene

1. Add a **Player**, **Pickup** and **Exit** in the left panel. Drag them to separate locations. Hold Shift while dragging to snap to quarter units. Select an object to change its name, size, position or color.
2. Click **Scene settings and HUD**. Gravity at zero gives top-down controls. For a platformer, add a wide **Block** under the player and raise gravity. Use **Hazard** for dangers and **Art** for scenery. Set width above 16 to scroll horizontally. **View** pans the editor. **Follow player** tracks the player in play mode.
3. Add HUD text. Use `{score}`, `{total}` and `{time}` to insert live values. The X and Y sliders position the text relative to the viewport. Labels stay on screen when the camera moves.
4. Click **Play**. Move with WASD or the arrow keys. Space jumps in platform mode. Collect every pickup and enter the exit. Without an exit, the scene remains a sandbox. **Stop** restores the authored level. Press R to retry.
5. Save a snapshot at any stage. Play and export require one player inside the level and clear of solid blocks. Copy the full exported folder.

### Object relationships

- The **Parent** menu preserves world position. X and Y then edit offsets from the parent. Children inherit translation only. Deleting a parent detaches its children in place. The player stays at the root.
- Four named layers control player interactions with objects. The player and target must each accept the other's layer. Uncheck the hazard layer on the player to walk through hazards. Blocks attached to the player do not block its own movement.
- F1 applies a local PNG to the selected object using the first frame of a strip. F2 stores an independent object prefab without its parent or children. The F3 animation tool remains specific to Drop Lab.
- The builder supports up to 256 objects, 16 text labels and 64 undo entries. It uses axis-aligned boxes and built-in roles. It does not run Signal Run Lua callbacks.

### Copper Crossing

Collect five copper rings and reach the violet gate. Jump before each red barrier. The visor follows the player as a child object. Open **Scene settings and HUD** to inspect the counter, timer and follow camera. The game and blank projects use the same editor and player.


## Projects and export

At launch, choose a template or filter saved projects by name. The most recently modified snapshots appear first. During editing, open **Projects & export** in the toolbar. Select a template or reopen a saved snapshot. Confirming **Replace** discards the current workspace, including unsaved edits. Save first to keep your changes.

- **Save snapshot** writes a named JSON file under `projects/`. Names accept 1–48 ASCII letters, digits, hyphens and underscores. Use a new name for each revision. Existing files are preserved.
- **Export player** creates `dist/<name>/` for the current operating system. Copy the entire directory, including `game.json` and any sprites. Keep the name `vay-player.exe` on Windows or `vay-player` on Linux. The player reads its data beside the executable and hides authoring controls.
- Both commands capture the level design. Scores, active balls and game progress reset at launch. Snapshots reference local sprite files by name. Export copies the selected PNGs, and fails if they are missing or invalid.
- The editor resolves paths relative to its working directory. Start it in a writable folder. The Drop Lab sidebar's **Save scene** is a separate quick save that overwrites `scene.local.json`.

## Editor workspace

Open a project and choose **Edit pegs** or **Edit level**. Drag the panel boundaries to resize the scene list, viewport and inspector. Select an object on the left to inspect its name, transform and type-specific components on the right. Signal Run validates role changes immediately and keeps the pilot role fixed. Drop Lab requires **Apply** for inspector changes.

The bottom shelf is available in both editors. Click a tab again to collapse it.

| Default key | Panel | Use |
| --- | --- | --- |
| F1 | Assets | Drop local PNG files onto the open editor. Assign thumbnails to the ball, peg or terrain. Existing files are never overwritten. |
| F2 | Prefabs | Select a peg or non-pilot actor, enter a unique name and save. Click a saved prefab to place an independent copy in a free position. Undo removes the placement. |
| F3 | Animator | Capture the current sprite timeline and speed for each Drop Lab state. |
| F4 | Performance | View the last 120 frame intervals, average FPS, CPU time when available, object count and particles. The graph requests continuous redraws. It measures editor frames, including idle gaps. |
| F5 | Keys | Assign F1 through F8 to the five panels. Reusing a key swaps assignments. Click **Save keys** to persist the layout shortcuts. |

Prefab definitions live in `prefabs/` and bindings in `vay-editor.local.json` in the working directory. Both stay local. Snapshots include placed objects, independently of the prefab file. The editor does not propagate subsequent changes to copies. Keep a working directory per project if you want separate asset libraries.

### Drop Lab animation states

1. Open **Animator** and **Edit timeline**. Choose an animated strip, set its in and out frames, playback speed and ping-pong mode.
2. Capture the timeline into **Idle**, **Falling** or **Scoring**. Each state uses the existing sprite assignments. For visible idle and scoring effects, assign an animated strip to pegs.
3. Close the sprite browser. A drop triggers Falling. A score takes priority for 0.45 seconds, then playback returns to Falling if a ball remains, or Idle otherwise. Each transition restarts the captured range. Empty states use the default timeline.

Animation settings travel with scenes, snapshots and exported players. The shelf and key bindings are editor-only.

## Signal Run

Move the teal ring with WASD or arrow keys. Collect every gold diamond while avoiding red patrols. The timer starts with the first movement. Press R to retry.

Choose **Edit level** to freeze play. Select an object on the board or in the scene list, then click empty space to move it. Adjust the coordinates or radius, add gold beacons, red patrols and decorative stars, or delete an object. Undo restores recent edits. Every level needs one pilot and at least one beacon. The editor validates starting positions. Playtest custom levels to check that they are winnable.

### Terrain and light

In **Edit level**, pick **Wall**, **Trail** or **Erase** and click or drag over the 16 × 9 grid. Undo restores one tile per step. Walls block the pilot and cast shadows from the moving pilot light. Trails mark the floor without blocking movement. Adjust **Light** to set its radius in board units or use zero to turn it off. The editor rejects walls on object starts and patrol paths. A custom layout can still isolate a beacon.

**Select** returns to object editing. The scene list groups objects by role. Choosing an object also switches back to Select. Older project files without a map open with an empty floor.

### Tile textures and lighting

In **Edit level**, open **Tile textures** and refresh after adding PNGs under `sprites/`. Choose separate artwork for floors, walls and trails. The editor uses the first frame of each strip. Missing files use the standard appearance in the editor and block export until fixed. The player bundle includes the PNGs you selected.

**Light** controls the pilot lamp. **Glows** controls up to 12 additional lights in object order. Moving patrols emit red light and beacons emit amber until collected. Walls block all these lights. Set either radius to zero to disable that group.

### Signal Run gameplay rules

Choose **Lua rules → Example → Apply & restart**, then close the rules window and move the pilot. Each collected beacon awards a larger bonus. A restart clears callback state. Reopened snapshots keep code inactive until you apply it. The standalone player automatically runs the saved rules. Only run trusted projects and bundles.

The script returns a function of `event, t, dt, x, y, left`. It receives elapsed seconds, step duration, pilot coordinates and the number of remaining beacons. It can keep state in local variables. Return nil to use the defaults.

| Event | Optional result |
| --- | --- |
| update | A table with speed (0–10 board units per second) and patrol (0–2 times normal speed). Defaults are 4.5 and 1. |
| start, collect, win, loss | A table with points (0–10,000 per event). |

The environment provides math and Lua language constructs. Source is limited to 16 KiB. The runtime has a 1 MiB Lua memory limit and a 25,000-instruction budget per call. Invalid drafts leave previously applied rules intact. Runtime failures disable the callback and restore default controls. Only applied source is saved and exported. This API is specific to Signal Run.

## Drop Lab effects and scripting

- **Finish particles** controls burst count, speed, lifetime, gravity, arc, size and color. Preview emits a burst near the center finish lane. At most 4,096 particles are alive at once.
- **Audio mixer** sets master, drop and score volume. Test buttons play the individual channels when an audio device is available and sound is enabled.
- **Launch script** can create a local copy of the built-in script. Enable **Watch local file** and edit `launch.local.lua` in the working directory. Use trusted scripts only. The editor checks for changes twice per second. A failed update keeps the previous curve. Turning off watching retains that curve. **Use built-in script** clears it.

Return a pure function of horizontal position, for example:

```lua
return function(x)
    return 2 * math.sin(x)
end
```

Local scripts have access to math and run with resource limits. The editor evaluates 257 evenly spaced positions over the board, clamps speed to ±12 and interpolates between samples. Sharp changes can be smoothed. Saved scenes, snapshots and exported players carry the sampled curve and effects settings. The script source stays local and watching is disabled on load.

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

## Animation timeline

In **Browse sprites**, select an animated strip. Click a frame to pause and inspect it. Drag **In** and **Out** to trim the range, toggle **Ping-pong** to reverse at each end, or use **Full** to clear the trim. The ball and peg share the same playback range, clamped to their individual strip lengths. The range and playback mode are included in snapshots and exports.

## Sprite browser

Open **Browse sprites** to preview the 12-frame Orbit animation. Assign it to pegs to see the entire board animate, then switch the pegs back to Jade. The shared clock runs at 1–30 FPS. Pause animation and use Step for frame inspection. The preview can advance while physics is paused.

1. Put a PNG in the working directory's `sprites/` folder. Use a square for a still image or a single horizontal row of equal square frames. For example, a 768 × 64 image plays as 12 frames.
2. Click **Refresh**, select the thumbnail or name from the list, then choose **Use for balls** or **Use for pegs**.
3. Save the scene to store filenames and playback speed. A missing file falls back to a built-in sprite. Restore the file and refresh to reconnect it.

The browser reads the first 32 PNG files in filename order. Each image can contain up to 64 frames within 2048 × 512 pixels and 4 MiB. Use trusted local artwork. Local sprites are ignored by Git. The export command bundles referenced PNGs in a sibling sprites folder.

## Test builds

Private main-branch CI keeps three Windows debug builds for seven days. Extract **VAY-Engine-Windows-Debug** for the editor, **CopperCrossing-Windows-Debug** for the platformer or **SignalRun-Windows-Debug** for the collection game.

For an optimized player, start the editor with `cargo run --release --locked` and choose **Export player**. The player uses a copy of the same binary. This is a local desktop export, with no installer, signing or cross-compilation. The older PowerShell script packages the editor only.

To smoke-test a standalone example in a fresh output directory on Windows:

```powershell
cargo run --locked -- --export-sample dist
./dist/SignalRun/vay-player.exe --check-game
```

## Distribution status

This is a private development build. No public license has been selected. Before sharing externally, review the code license, VAY logo and sprite permissions, dependency notices, and any assets included with a game. Commercial game projects remain separate.

## Architecture

- [Reusable objects](src/objects.rs) store a name, position, circular bounds and game-specific behavior. [Signal Run](src/signal.rs) uses these objects for its level and separate live state. [Project storage](src/project.rs) validates templates, snapshots and player bundles.

- [Simulation](src/lib.rs) owns a hecs world. Static discs have geometry. Moving discs also have a Rapier body handle and lifetime. The fixed 120 Hz loop caps elapsed time at 100 ms, limits active balls to 32 and removes stalled balls after 12 seconds.
- [Desktop application](src/main.rs) uses egui through eframe's wgpu backend. The [graphics module](src/graphics.rs) maps clicks through the camera and draws cached textures. The example draws shaded sprites, contact-style shadows and finish particles, scores exits and synthesizes tones with rodio. World coordinates span 16 by 9 units with Y increasing downwards.
- [Launch script](assets/launch.lua) returns a function from drop position to horizontal speed. Only embed trusted project scripts. The host clamps speed to 12 units per second in either direction.
- [Board](assets/board.json) stores gravity, bounce and up to 256 pegs. The loader rejects malformed settings and overlapping placements before replacing the running scene.

Run `cargo fmt --check`, `cargo test --locked` and `cargo build --locked` before merging. Tests exercise the simulation, scripting, scoring and headless editor geometry. Windows CI smoke-tests packaging with a debug build. Check GPU presentation, audio and the release build on a desktop.

## Roadmap

1. Improve per-object editing and undo for physics settings.
2. Extend the pilot light to multiple sources and support custom terrain textures.
3. Prototype a separate 3D viewport with depth testing, glTF meshes, lighting and Rapier 3D. Keep the 2D example working throughout.

Commercial games live in separate repositories and have no build dependency on this prototype.
