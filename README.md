# PolyVector Strata

**Version 1.0.0**

PolyVector Strata is a dark-themed desktop workspace for sculpting and inspecting 3D meshes, written in Rust with egui/eframe.

## Features

- Start screen, menu bar, tool strip, and a 3D workspace with a subtle starfield backdrop
- Import of `.obj` and `.stl` meshes, plus built-in bunny, sphere, and plane primitives
- Interactive preview tools: Shapes, Select, Sculpt, Stamp, Edit, Analysis, and Shaders
- Built-in update checker: checks GitHub Releases automatically on launch and on demand via **Help → Check for Updates...**
- The current version is shown in the window title, the About dialog, and the update dialog

## Build

Requires Rust (stable) and Cargo.

```sh
cargo build --release
```

The executable is written to `target/release/polyvector-strata.exe` on Windows.

## Updates

PolyVector Strata compares its own version against the latest published GitHub release in this repository. When a newer release is available, the app shows its version, notes, and download link.

To publish an update, create a new GitHub release with a higher version tag (for example `v1.1.0`).
