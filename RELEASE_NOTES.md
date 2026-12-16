# Velox 2.2.0 — Release Notes

**Release date:** December 16, 2026

Velox 2.2.0 adds four languages, an update check in the settings, and fixes for the window coming back from the tray, the window position at start and game deletion.

---

## What's new

### Four languages
- The interface is now in English by default.
- Choose the language in **Settings**: **English**, **Français**, **العربية** or **Español**.
- The choice is saved in `velox.cfg` and applies to the whole interface: library, add window, edit window, statistics, settings, messages and the tray menu.
- Arabic text uses a built-in Arabic font (Noto Naskh Arabic). Letters are joined and read right to left, inside a layout that stays left to right.

### Update check in settings
- New **Check for updates** button in **Settings**.
- Velox asks GitHub for the latest published release and compares it with your version.
- If you are up to date, Velox shows your current version.
- If a newer version exists, Velox shows its number and an **Open** button that opens the release page in your browser.
- The check runs in the background and does not block the window. It runs only when you click the button.

---

## Fixes

### Window restore from tray and shortcut
- Fixed: Velox sometimes did not show its window when you clicked the tray icon, the **Open Velox** menu item or the desktop shortcut while Velox was already running.
- Velox now asks Windows directly to restore, show and focus its window. This works when the window is hidden in the notification area, reduced to the taskbar, or behind another window.

### Window centered on start
- The window now opens in the center of the screen work area. Velox accounts for the taskbar and display scaling.

### Game deletion
- Fixed: games could be refused deletion or the confirmation dialog closed before you answered.
- The confirmation now waits for **Delete**, **Cancel** or the close button.
- If deletion fails, Velox shows the error in a message at the bottom of the window.

### Launching a game
- Velox now reduces itself to the taskbar when a game starts, so the game window is not covered.

---

## Downloads

| File | Size | Description |
| --- | --- | --- |
| `Velox-Setup.exe` | 6.7 MB | Installer (recommended) |
| `Velox.exe` | 9.5 MB | Portable executable |

SHA-256:

```
fdab9cebd0dcf27721057fc2105e86cd1a05e923bedf21feb7a809a595169b8f  Velox-Setup.exe
ca8b19393c383638fcecf53c20cf90606202d4f85e27bd772c43b2b02ee35389  Velox.exe
```

---

## Upgrade from 2.0.0

- Run `Velox-Setup.exe` or replace your `Velox.exe` file.
- Your games, playtime history and settings stay as they are. `launcher.db` and `velox.cfg` are kept.
- Velox speaks English by default after the update. Set your language again in **Settings** if you want French or another language.
- The AI launcher search and its API key work the same way.

---

## Requirements

- Windows 10 or Windows 11 (64-bit).
- Internet access for the update check (only when you click the button) and for the optional AI launcher search.

---

## Known limits

- The interface is left to right in all languages, including Arabic. Arabic letters are correct but buttons and headings are not mirrored.
- The update check reads the latest GitHub release. It does not download or install the update for you.
- AI launcher search needs your own API key and a compatible service.

---

## License

MIT
