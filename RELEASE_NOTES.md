# Velox 2.3.0 — Release Notes

**Release date:** December 20, 2026

Velox 2.3.0 adds in-app update installation on all platforms (Windows, Linux, Flatpak, macOS) and a Flatpak package. It keeps the features of 2.2.0: four languages, update check in settings, Internet game icons from SteamGridDB.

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

### Game icons from the Internet
- New **SteamGridDB (square icons)** field in **Settings**. Paste your own SteamGridDB API key to use it. The key is saved in `velox.cfg`.
- In **Game Settings**, choose an icon from the built-in Roman emblems or search the Internet for the game.
- Internet results appear in a popup. The popup shows up to 24 square PNG icons in a scrolling grid.
- Pick an icon, then click **Validate**. Velox downloads it, crops it to a square and resizes it to 300 x 300.
- Without a SteamGridDB key, Velox falls back to Steam icons.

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
| `Velox-Setup.exe` | 10.0 MB | Windows installer (recommended) |
| `Velox.exe` | 12.7 MB | Windows portable executable |
| `Velox-linux-x86_64.tar.gz` | 10.6 MB | Linux (64-bit): `Velox` and `README.md` |
| `Velox-macOS.zip` | 21.2 MB | macOS `Velox.app` (Intel and Apple Silicon) |

All files are built by the **Build downloads** GitHub Actions workflow, run by hand.

SHA-256:

```
9932f087f97acd487db13b560a9569574316a8e7ff889404027543e18bd2e6d8  Velox-Setup.exe
153b5b9ed06e7ed3192de1ae78c0d996e92f209384155f0ec701806e57138f00  Velox.exe
0ef73a51dc0d854d03eedc4f0278e9abde0413c79edaf6c406b1eee54a585f67  Velox-linux-x86_64.tar.gz
e5d4da865e3bbe91803e4fba64d63a20b9ec94854208d73c452a09eeaca97bf8  Velox-macOS.zip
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
- SteamGridDB icon search needs a free SteamGridDB API key and an Internet connection.
- The Linux build has no tray icon. Closing the window quits Velox on Linux.
- The macOS app is signed locally (ad-hoc). On first start, right-click the app and choose **Open**.

---

## License

MIT
