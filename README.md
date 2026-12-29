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

Run these commands from the repository root. Cargo uses the `dev` profile by default. The separate `dev` feature enables the developer tools in either profile.

| Profile | Game only | With developer tools |
| --- | --- | --- |
| `dev` (debug) | `cargo run --locked` | `cargo run --locked --features dev` |
| `release` | `cargo run --locked --release` | `cargo run --locked --release --features dev` |

With `--features dev`, Bevy uses dynamic linking. **Tab** toggles the FPS counter, frame time graph, and World Inspector. **P** logs the player's position. Windows uses the GUI subsystem in both profiles, so the game does not open a console for logs.

To compile the release executable without running it, use `cargo build --release --locked`. When launching the executable directly from `target/release/`, place a copy of `assets/` beside it. With `cargo run`, Bevy uses the repository's `assets/` directory automatically.

## Build release ZIPs

Both scripts build the `crossy-road` binary with `--release --locked` and leave the `dev` feature off. They package the application icon, models, sound effects, and asset credits. The ZIP filenames use the version from `Cargo.toml`.

Run the scripts from the repository root on macOS with Xcode Command Line Tools and `rsync` installed.

### macOS Apple Silicon

Use an Apple Silicon Mac with the `aarch64-apple-darwin` Rust toolchain.

```sh
./scripts/build-macos.sh
```

The script writes `tmp/itch-macos/crossy-road-<version>-macos-arm64.zip` containing the signed `Crossy Road.app`. It installs `icons/crossy-road.icns` in `Contents/Resources/` and registers it in `Info.plist`. The symbolic link `Contents/MacOS/assets` points to `../Resources/assets` so Bevy can find the assets beside the executable.

### Windows x64 from macOS

Download and extract [LLVM MinGW's UCRT macOS toolchain](https://github.com/mstorsjo/llvm-mingw/releases). Replace the example path below with its `bin/` directory. It must provide `x86_64-w64-mingw32-clang`, `x86_64-w64-mingw32-windres`, and `llvm-ar`. The script also requires `zip`.

```sh
rustup target add x86_64-pc-windows-gnullvm
export PATH="/path/to/llvm-mingw/bin:$PATH"
./scripts/build-windows.sh
```

The script uses `windres` and `cargo rustc` to embed `icons/crossy-road.ico` in `Crossy Road.exe`. It writes `tmp/itch-windows/crossy-road-<version>-windows-x64.zip` with the executable and `assets/` at the archive root.

## Save data

The game reads `progress.json` at startup and saves `best_score` and `total_coins` at the end of a run. On Windows and macOS, local builds and packaged releases share the same save for each user, including runs with `--features dev`.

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
icons/
├── crossy-road.icns  macOS app icon
└── crossy-road.ico   Windows executable icon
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
├── debug/          FPS, inspector, and position tools enabled by the dev feature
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
cargo clippy --locked --all-targets --features dev -- -D warnings
cargo test --locked
```

## Credits

The chicken model is by Spagheti and is licensed under CC BY 4.0. It was resized, reoriented, and recolored for the game. [Asset credits](assets/CREDITS.txt)
