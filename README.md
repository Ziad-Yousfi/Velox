<div align="center">
  <p>
    <a href="README.md"><b>English</b></a> &nbsp;•&nbsp; <a href="README.fr.md">Français</a>
  </p>

  <img src="assets/velox_icon.png" alt="Velox" width="180" />

  <h1>VELOX</h1>
  <p><strong>A lightweight game library, launcher and playtime tracker for Windows, in Rust, with a Roman-inspired interface.</strong></p>

  <p>
    <img src="https://img.shields.io/badge/Version-2.0.0-A12B1E?style=for-the-badge" alt="Version 2.0.0" />
    <img src="https://img.shields.io/badge/Rust-2021-B08D4F?style=for-the-badge&logo=rust&logoColor=white" alt="Rust" />
    <img src="https://img.shields.io/badge/GUI-egui%200.31-1C1915?style=for-the-badge" alt="egui" />
    <img src="https://img.shields.io/badge/Database-SQLite-003B57?style=for-the-badge&logo=sqlite&logoColor=white" alt="SQLite" />
    <img src="https://img.shields.io/badge/Platform-Windows-1C1915?style=for-the-badge&logo=windows&logoColor=white" alt="Windows" />
    <img src="https://img.shields.io/badge/License-MIT-3F7A46?style=for-the-badge" alt="MIT" />
  </p>
</div>

---

## About

**Velox** (*"swift"* in Latin) is a complete rewrite of the original Python/PyQt6 launcher in Rust. It keeps your games in one place, launches them, measures the time you spend on each one, and shows clear statistics.

The interface uses a Roman theme: a white marble background, black ink outlines, Pompeian red and antique gold accents, Marcellus and EB Garamond fonts, and illustrations of a marble bust and an Ionic column. The Velox icon is a cybernetic Roman bust with gold kintsugi cracks and an antique winged helmet.

The whole application is one small executable (`Velox.exe`). Images, fonts and the icon are built into the file.

---

## Features

### Game library
- Card grid that adapts to the window size.
- Each card shows the game name, its cover (or a Roman emblem), the total playtime, the last session date, and three buttons: **JOUER**, statistics, and edit/settings.
- If a game has no cover image, Velox gives it one of **30 Roman emblems** at random (column, crown, torch, mask, helmet, temple, sword, lyre, etc.).
- If the game icon file is missing, the emblem shows the initials of the game.

### Adding games
- **Scanner des dossiers**: choose one or more folders. Velox scans them for game executables and suggests the best `.exe` for each game.
- **Manuel (.exe)**: pick a game file by hand, then set the name, the cover image and the emblem.
- **IA (clé API)**: choose a game folder. Velox sends the list of executables to an AI (OpenAI-compatible service) and it picks the real launcher. The API key, model and API URL are set in **Paramètres** and stored in `velox.cfg`. Velox does not include any API key.

### Edit and delete
- Rename a game, change its executable, its cover or its emblem (a 10 × 3 picker, plus an **Aléatoire** button).
- Delete a game with a confirmation step.

### Launch and playtime tracking
- **JOUER** starts the game and records a session.
- Velox follows the game process and its child processes. The session closes when the game really ends.
- Session data: start date and time, end time, and duration in seconds, stored in a local SQLite database.
- Games that ask for administrator rights are started through Windows UAC.
- Shortcuts (`.lnk`, `.bat`, `.cmd`) are supported.

### Statistics for each game
- Summary strip: total time, number of sessions, average session, current month total.
- **Playtime quotidien**: bar chart of the last 30 days with hover details.
- **Calendrier**: monthly heatmap with 5 intensity levels, playtime shown in each active day, month navigation, and the list of sessions for a selected day.

### Global statistics
- **Comparatif par jeu**: 2-axis chart of playtime (hours) per game, with hover details and share of total time.
- **Statistiques combinées**: key figures (total time, number of games, sessions, average, favourite game), a 30-day combined activity chart, and a playtime breakdown per game.

### Interface and themes
- Three themes, changed in settings:
  - **Marbre Blanc** (default)
  - **Parchemin**
  - **Nuit & Or**
- Frameless window with custom title bar, minimize, maximize and close buttons.
- French interface.

### Tray and single instance
- Closing the window can hide Velox in the notification area (option in settings). A left click on the tray icon brings the window back; the menu has **Ouvrir Velox** and **Éteindre Velox**.
- Start Velox a second time while it is already running: the existing window comes to the front; no second process is opened.

### Light on resources
- Compiled in Rust with release optimizations (`opt-level = "s"`, LTO, strip).
- No web renderer, no network access, no ads.

---

## Usage

1. Run `Velox.exe`.
2. Click **+ AJOUTER** to add games by folder scan or manually.
3. Click **JOUER** to start a game. Velox tracks the time automatically when the game ends.
4. Open the statistics window from a card to see the 30-day chart and the calendar.
5. Open the global statistics from the header to compare all games.

### Files created next to `Velox.exe`
| File | Role |
| --- | --- |
| `launcher.db` | SQLite database: games and sessions |
| `velox.cfg` | Settings: selected theme, minimize to tray, AI key/model/URL |

Covers you pick are kept where they are; Velox only stores their path.

---

## Build from source

Requirements:
- Rust (stable), target `x86_64-pc-windows-gnu` (see `rust-toolchain.toml`).
- MinGW-w64 toolchain (linker, `windres` for the executable icon).

```bash
cargo build --release
```

The binary is written to `target/release/velox.exe`. Copy it as `Velox.exe` next to your database.

Notes:
- `.cargo/config.toml` and `build.rs` point to the MinGW toolchain used during development. Change the paths to match your own installation.
- `build.rs` embeds `assets/velox.ico` as the icon of the Windows executable. Create the `.ico` with `assets/velox_icon.png` if you change the icon.

---

## Project structure

```
Velox/
├── Cargo.toml, build.rs, rust-toolchain.toml
├── src/
│   ├── main.rs         window, single instance, window icon
│   ├── app.rs          app state, header, launch and refresh loop
│   ├── db.rs           SQLite access and migrations
│   ├── models.rs       data types and formatting helpers
│   ├── tracker.rs      game launch, process tracking, session end
│   ├── scan.rs         folder scan and executable detection
│   ├── covers.rs       cover image cache
│   ├── emblems.rs      30 vector Roman emblems
│   ├── theme.rs        Roman themes and embedded fonts
│   └── ui/             title bar, library, add, edit, statistics, global stats, settings, widgets
└── assets/
    ├── velox_icon.png, velox.ico, velox.rc
    ├── fonts/          Marcellus, EB Garamond
    └── roman/          marble bust, Ionic column
```

---

## Technology

- [eframe / egui](https://github.com/emilk/egui) 0.31 (glow backend) for the interface.
- [rusqlite](https://github.com/rusqlite/rusqlite) 0.32 (bundled SQLite) for storage.
- [chrono](https://github.com/chronotope/chrono) for dates and times.
- [image](https://github.com/image-rs/image) for PNG/JPEG decoding.
- [rfd](https://github.com/PolyMeilex/rfd) for file and folder dialogs.
- [tray-icon](https://github.com/tauri-apps/tray-icon) for the notification area icon.
- [windows-sys](https://github.com/microsoft/windows-rs) for Windows APIs (taskbar identity, process checks).

---

## License

MIT
