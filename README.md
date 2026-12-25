# PvZ GOTY Trainer

A small external trainer for the Steam version of **Plants vs. Zombies GOTY** (32-bit), written in Rust with a native Windows UI.

> Intended for offline, single-player use only. Not compatible with *Plants vs. Zombies: Replanted*.

## Features

| Hotkey | Feature | Description |
|---|---|---|
| F1 | Infinite sun | Holds sun at 9999 |
| F2 | Infinite coins | Holds coins at $9,999,990 (999999 in memory) |
| F3 | No cooldown | Seed packets are ready immediately, Potato Mines arm instantly, and Chompers chew almost instantly |
| F4 | Instant kill | Zombies die from a single hit, including armored and shield-carrying zombies |
| F5 | Freeze zombies | Zombies stop walking |
| F6 | Invincible plants | Plants take no damage from zombie bites |

- Toggle features by clicking a row or pressing its hotkey.
- Hotkeys work only while the game or the trainer is in the foreground.
- The trainer reconnects automatically when the game is restarted.
- Original game bytes are restored when a feature is turned off or the trainer is closed.
- The Potato Mine and Chomper effects apply to mines planted and meals started after F3 is turned on.

## Requirements

- Windows 10 or 11
- Plants vs. Zombies GOTY (Steam), running as `popcapgame1.exe`

## Building

You need [Rust](https://rustup.rs/) (edition 2024, 1.85 or newer) and the Microsoft C++ Build Tools.

```powershell
rustup target add i686-pc-windows-msvc
cargo build --release
```

The executable is written to `target\i686-pc-windows-msvc\release\pvz-trainer.exe`.

## Usage

1. Run `pvz-trainer.exe`.
2. Start the game. The status line shows `Terhubung` (connected) once the trainer is attached.
3. Enter a level and enable the features you want.

The in-app status messages are in Indonesian.

## Project Structure

```
src/
  main.rs
  logic/
    process/   process lookup, handles, memory access
    scan/      signature (AOB) parsing and searching
    game/      game-specific signatures and offsets
    cheats/    feature catalog, value freezing, byte patching
    app.rs     connects the modules and holds state
  ui/          native window, drawing, controls, hotkeys
```

## Limitations

- Signatures were built against one game build. On other builds, some features may be unavailable.
- Invincible plants covers bites only. Crushing, smashing, and projectile attacks are not blocked.
- Coins gained while F2 is on may persist in your save. Back up your save first.
- Antivirus software may flag the trainer because it reads and writes another process's memory.

## Disclaimer

This is an unofficial, educational project. It is not affiliated with or endorsed by PopCap Games or Electronic Arts. Use it at your own risk.
