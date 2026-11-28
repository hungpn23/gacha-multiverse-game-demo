# Gacha Multiverse Game Demo

A learning project built with Rust and Bevy. The longer-term goal is a playable 3D first-person arena shooter; the current application is an early greeting example, not a playable game.

## Current application

On startup, the application creates three people. It changes Elaina Proctor's name to Elaina Hume and prints a greeting for each person to the terminal approximately every two seconds. The order of the greetings is not guaranteed.

## Getting started

The project declares Bevy 0.20.1. From the project root, run:

```sh
cargo run
```

The application opens a window and prints greetings in the terminal. Close the window to exit. Running it requires a working graphical environment.

## Project contents

- [`src/main.rs`](src/main.rs) contains the current application.
- [`Cargo.toml`](Cargo.toml) declares the project settings and dependencies.
- [`.context/`](.context/) is an Obsidian vault with learning notes and project documentation, primarily in Vietnamese:
  - [Project map](.context/Maps/Project%20map.md) is the starting point for the vault.
  - [Learning guide](.context/Learn.md) explains Rust fundamentals and the current application.
  - [Overview](.context/Overview.md) describes the intended arena shooter, resources and progress journal.
  - [Board](.context/Board.md) tracks goal-oriented tasks and subtasks using Folia Kanban.
  - [Application overview](.context/Codebase/Overview/Hello%20application.md) describes the current code.
