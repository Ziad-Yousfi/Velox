# Velox 2.0.0 — Release Notes

**Release date:** December 16, 2026

Velox 2.0.0 is a complete rewrite of the launcher in Rust. It is now one small executable, with no Python and no installer runtime. Your game list and playtime history stay compatible with the previous version.

---

## Highlights

### Full Rust rewrite
- One native executable (`Velox.exe`, about 9.6 MB). No Python, no PyQt6.
- Lower memory use and a faster start: the window opens in under one second.
- Single-instance logic is faster: starting Velox a second time brings the existing window back in under 0.1 second.

### New Roman interface
- White marble background with black ink outlines, Pompeian red and antique gold accents.
- Fonts: Marcellus for titles and EB Garamond for body text, both built into the file.
- Marble bust and Ionic column illustrations, placed next to the statistics and library titles.
- New Velox icon: a Roman bust with a winged helmet, gold kintsugi cracks and a cyan visor. It is the icon of the executable, the window and the tray.

### Three themes
- **Marbre Blanc** (default)
- **Parchemin**
- **Nuit & Or**

### 30 Roman emblems
- Every new game without a cover image gets a random Roman emblem (column, crown, torch, mask, helmet, temple, sword, lyre and more).
- You can change the emblem in the edit window with a 10 × 3 picker or the **Aléatoire** button.
- Existing games get an emblem automatically on first start.

### AI launcher search (optional)
- New **IA (clé API)** tab in the add window.
- Choose a game folder. Velox sends the list of executables to an AI and it picks the real launcher.
- Works with any OpenAI-compatible API: OpenAI, OpenRouter, Groq, Mistral, DeepSeek and others.
- Set your API key, model and API URL in **Paramètres**. They are stored in `velox.cfg`.
- No API key is included with Velox. The app does not use the AI unless you ask for it.

### Installer
- New `Velox-Setup.exe`: per-user install, no administrator rights needed.
- Creates Desktop and Start Menu shortcuts and an entry in Installed Apps.
- Uninstall keeps `launcher.db` and `velox.cfg` so your data is not lost.
- You can still download and run `Velox.exe` alone if you prefer.

### Game library and tracking
- Card grid that adapts to the window size, with cover image or emblem, total playtime and last played date.
- Add games by folder scan or manually, edit name, executable, cover and emblem, delete with confirmation.
- Launch games from Velox. Playtime is tracked through the game process and its child processes, until the game fully closes.
- Games that need administrator rights are launched through Windows UAC.
- Shortcuts (`.lnk`, `.bat`, `.cmd`) are supported.

### Statistics
- Per game: total time, sessions, average session, month total, 30-day bar chart, monthly calendar heatmap with 5 levels and session details for each day.
- Global: playtime comparison chart per game, key figures (total time, games, sessions, average, favourite game), 30-day combined activity chart and time breakdown per game.

### Tray and settings
- Closing the window can hide Velox in the notification area. Left click restores it; the menu has **Ouvrir Velox** and **Éteindre Velox**.
- Settings: theme, minimize to tray, AI key/model/URL.

---

## Downloads

| File | Size | Description |
| --- | --- | --- |
| `Velox-Setup.exe` | 6.9 MB | Installer (recommended) |
| `Velox.exe` | 9.6 MB | Portable executable |

SHA-256:

```
d452f393e19641ccf47948b90cd733eec45103891b77afd8251a1e5b5ac745e8  Velox-Setup.exe
d56353dd29a3d6489b1bb6b61043aa43e5e94a2a8bff28ab706df238d781da61  Velox.exe
```

---

## Upgrade from 1.0.0

- Keep your `launcher.db` file next to `Velox.exe` (or let the installer use your existing data folder). Velox updates the database on first start and keeps all games and sessions.
- The old Python files are no longer needed. Delete `gaming-launcher/` if you still have it.

---

## Requirements

- Windows 10 or Windows 11 (64-bit).
- Internet access only for the optional AI launcher search.

---

## Known limits

- The interface is in French.
- AI launcher search needs your own API key and a compatible service. Results depend on the model and the files in the folder.

---

## License

MIT
