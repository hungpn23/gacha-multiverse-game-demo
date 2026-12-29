# Crossy Road

Crossy Road is a single-player voxel arcade game built with [Rust](https://www.rust-lang.org/) and [Bevy 0.20.1](https://bevy.org/). Help a chicken cross busy roads, railway tracks, and rivers. Dodge traffic, watch for flashing rail warnings, and ride floating logs to reach the next bank.

Your score is the farthest row you reach in a run. Coins collected during a run are added to your lifetime total when the run ends. The game saves your best score and total coins locally.

## Download and play

Get the ZIP for **Windows x64** or **macOS Apple Silicon** from the [itch.io game page](https://hungpn23.itch.io/crossy-road). The current builds run as desktop apps. A browser build is planned.

### Windows x64

1. Extract the entire ZIP.
2. Open `Crossy Road.exe` in the extracted folder. Keep `assets/` beside the executable.

### macOS Apple Silicon

1. Extract the ZIP and open `Crossy Road.app`.
2. If macOS blocks the app because it cannot verify the developer, open **System Settings → Privacy & Security** after attempting to launch it.
3. Find the notice for the app, click **Open Anyway**, and confirm when prompted.

The macOS package produced by this repository uses ad-hoc signing. [Apple's instructions for opening an app from an unidentified developer](https://support.apple.com/guide/mac-help/open-a-mac-app-from-an-unidentified-developer-mh40616/mac)

## Controls

| Input | Action |
| --- | --- |
| **Enter** or **Start Game** | Start a run |
| **WASD** or **arrow keys** | Hop one tile in the chosen direction |
| **R**, **Enter**, or **Play Again** | Start a new run from the Game Over screen |

## Run from source

Install [Rust and Cargo with rustup](https://rustup.rs/) and the native build tools for your platform. On macOS, install the Xcode Command Line Tools. For a native Windows MSVC build, install the Visual Studio Build Tools with the **Desktop development with C++** workload. The build has been checked with Rust 1.100.0.

From the repository root, run:

```sh
cargo run --locked
```

Run `cargo run --locked --features dev` to enable Bevy dynamic linking and the debug tools. Add `--release` to use them in a release build. **Tab** toggles FPS and the World Inspector. **P** logs the player's position.

To compile a release build with the packaging feature set:

```sh
cargo build --release --locked --no-default-features
```

On Windows, copy `assets/` beside `target/release/crossy-road.exe` before launching it, or use the Windows ZIP below.

## Build release ZIPs

Run the scripts from the repository root. Both build with `--release --locked --no-default-features` and include the game's models, sound effects, and asset credits.

### macOS Apple Silicon

Use an Apple Silicon Mac with the `aarch64-apple-darwin` Rust toolchain and Xcode Command Line Tools.

```sh
./scripts/build-macos.sh
```

The script bundles and signs `Crossy Road.app` and writes `tmp/itch-macos/crossy-road-<version>-macos-arm64.zip`. Inside the app, `Contents/MacOS/assets` links to `../Resources/assets` so Bevy can find the assets beside the executable.

### Windows x64 from macOS

Download [LLVM MinGW's UCRT macOS toolchain](https://github.com/mstorsjo/llvm-mingw/releases), extract it, and add its `bin/` directory to `PATH`. The script uses `x86_64-w64-mingw32-clang`, `llvm-ar`, `rsync`, and `zip`.

```sh
rustup target add x86_64-pc-windows-gnullvm
export PATH="/path/to/llvm-mingw/bin:$PATH"
./scripts/build-windows.sh
```

The script writes `tmp/itch-windows/crossy-road-<version>-windows-x64.zip`, with `Crossy Road.exe` and `assets/` at the archive root.

## Save data

The game writes `progress.json` with `best_score` and `total_coins` at the end of a run.

| Launch method | Save file |
| --- | --- |
| Windows (debug and release) | `%LOCALAPPDATA%\Crossy Road\progress.json` |
| macOS (debug and release) | `~/Library/Application Support/Crossy Road/progress.json` |
| `cargo run` from the repo root on Linux | `progress.json` in the repo root |

## Project layout

```text
assets/
├── models/         GLB models and model animations
├── sfx/            WAV sound effects
└── CREDITS.txt     Asset attribution
scripts/
├── build-macos.sh
└── build-windows.sh
src/
├── main.rs         App entry point and plugin registration
├── macos.rs        macOS save directory
├── windows.rs      Windows save directory
├── audio/          Sound loading and playback
├── camera/         Camera setup and follow movement
├── common/         Shared traits
├── debug/          Development-only FPS, inspector, and position tools
├── game/           Run state, collision rules, screens, HUD, and save data
├── player/         Input, hopping, and character animation
└── world/          Row generation, obstacles, vehicles, rivers, and coin entities
.context/          Project requirements and development board
```

See the [project requirements](.context/Requirements.md) and [development board](.context/Board/Board.base) for background on the rewrite.

## Checks

```sh
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

## Credits

The chicken model is by Spagheti and is licensed under CC BY 4.0. It was resized, reoriented, and recolored for the game. [Asset credits](assets/CREDITS.txt)
