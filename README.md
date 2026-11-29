# Gacha Multiverse Game Demo

A learning project built with Rust and Bevy. The longer-term goal is a playable 3D first-person arena shooter. The current application is an early scene setup and is not yet a playable game.

## Current application

On startup, the application displays a floor, two boxes and a light. The blue box rotates at a steady speed.

## Getting started

The project declares Bevy 0.20.1. From the project root, run:

```sh
cargo run
```

The application opens a window. Close the window to exit. Running it requires a working graphical environment.

## Project contents

- [`src/main.rs`](src/main.rs) initializes the application.
- [`src/scene.rs`](src/scene.rs) sets up the scene and rotates the blue box.
- [`Cargo.toml`](Cargo.toml) declares the project settings and dependencies.
- [`.context/`](.context/) is an Obsidian vault with learning notes and project documentation, primarily in Vietnamese:
  - [Project map](.context/Maps/Project%20map.md) is the starting point for the vault.
  - [Rust learning map](.context/Maps/Rust%20learning%20map.md) links to individual learning notes.
  - [Overview](.context/Overview.md) describes the intended arena shooter, resources and progress journal.
  - [Board](.context/Board.md) tracks goal-oriented tasks and subtasks using Folia Kanban.
