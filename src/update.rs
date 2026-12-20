//! Checks the latest Velox release on GitHub and installs it.

use std::path::Path;

use crate::i18n::{ft, t};

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API: &str = "https://api.github.com/repos/Ziad-Yousfi/Velox/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/Ziad-Yousfi/Velox/releases/latest";
pub const FLATPAK_APP_ID: &str = "io.github.ziad_yousfi.Velox";

pub struct UpdateInfo {
    pub latest: String,
    pub current: String,
    pub newer: bool,
    pub url: String,
    pub asset_name: Option<String>,
    pub asset_url: Option<String>,
}

fn parse_version(s: &str) -> Vec<u64> {
    s.trim()
        .trim_start_matches(['v', 'V'])
        .split(|c: char| !c.is_ascii_digit())
        .filter(|p| !p.is_empty())
        .map(|p| p.parse::<u64>().unwrap_or(0))
        .collect()
}

/// True if `latest` is strictly newer than `current` (numeric comparison). Unknown formats give false.
pub fn is_newer(latest: &str, current: &str) -> bool {
    let a = parse_version(latest);
    let b = parse_version(current);
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let n = a.len().max(b.len());
    for i in 0..n {
        let x = a.get(i).copied().unwrap_or(0);
        let y = b.get(i).copied().unwrap_or(0);
        if x != y {
            return x > y;
        }
    }
    false
}

/// True when Velox runs inside a Flatpak sandbox.
pub fn is_flatpak() -> bool {
    std::env::var_os("FLATPAK_ID").is_some()
}

/// Name of the release file that fits this version of Velox.
pub fn asset_name_for_platform() -> &'static str {
    if cfg!(windows) {
        "Velox-Setup.exe"
    } else if cfg!(target_os = "macos") {
        "Velox-macOS.zip"
    } else if is_flatpak() {
        "Velox-x86_64.flatpak"
    } else {
        "Velox-linux-x86_64.tar.gz"
    }
}

/// Asks GitHub for the latest published release.
pub fn check_latest() -> Result<UpdateInfo, String> {
    let (status, body) = crate::ai::http_get(
        RELEASES_API,
        "Accept: application/vnd.github+json\r\nUser-Agent: Velox\r\n",
    )?;
    if status == 404 {
        return Err(t("No release published on GitHub yet.").to_string());
    }
    if status != 200 {
        return Err(ft("The GitHub server answered HTTP {}.", &[status.to_string()]));
    }
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|_| t("Invalid response from the GitHub server.").to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() {
        return Err(t("No release published on GitHub yet.").to_string());
    }
    let latest = tag.trim_start_matches(['v', 'V']).to_string();
    let url = v
        .get("html_url")
        .and_then(|u| u.as_str())
        .filter(|u| !u.is_empty())
        .unwrap_or(RELEASES_PAGE)
        .to_string();

    // Find the release file for this platform (installer, archive or bundle).
    let wanted = asset_name_for_platform();
    let mut asset_name = None;
    let mut asset_url = None;
    if let Some(assets) = v.get("assets").and_then(|a| a.as_array()) {
        for asset in assets {
            let name = asset.get("name").and_then(|n| n.as_str()).unwrap_or("");
            if name == wanted {
                let dl = asset
                    .get("browser_download_url")
                    .and_then(|u| u.as_str())
                    .unwrap_or("");
                if !dl.is_empty() {
                    asset_name = Some(name.to_string());
                    asset_url = Some(dl.to_string());
                    break;
                }
            }
        }
    }

    let current = CURRENT_VERSION.to_string();
    let newer = is_newer(&latest, &current);
    Ok(UpdateInfo {
        latest,
        current,
        newer,
        url,
        asset_name,
        asset_url,
    })
}

fn temp_update_dir() -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("velox-update-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    dir
}

/// Downloads the update file and starts the installation.
/// On success, the caller must close Velox (the new version starts by itself).
pub fn install_update(url: &str, name: &str) -> Result<(), String> {
    if is_flatpak() {
        return install_flatpak(url);
    }
    let dir = temp_update_dir();
    std::fs::create_dir_all(&dir)
        .map_err(|e| ft("Could not prepare the update: {}", &[e.to_string()]))?;
    let file = dir.join(name);
    download(url, &file)?;

    #[cfg(windows)]
    {
        install_windows(&file)
    }
    #[cfg(target_os = "macos")]
    {
        install_macos(&file, &dir)
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        install_linux(&file, &dir)
    }
}

fn download(url: &str, dest: &Path) -> Result<(), String> {
    crate::ai::download_file(url, dest)
}

#[cfg(windows)]
fn install_windows(setup: &Path) -> Result<(), String> {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    // Write a small script that waits for Velox to close, then runs the installer silently.
    let script = setup.with_file_name("install-update.cmd");
    let content = format!(
        "@echo off\r\nping -n 3 127.0.0.1 >nul\r\nstart \"\" /wait \"{}\" /S\r\n",
        setup.display()
    );
    std::fs::write(&script, content)
        .map_err(|e| ft("Could not start the installer: {}", &[e.to_string()]))?;
    std::process::Command::new("cmd")
        .arg("/C")
        .arg(&script)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| ft("Could not start the installer: {}", &[e.to_string()]))?;
    Ok(())
}

#[cfg(not(windows))]
fn spawn_detached(script: &str, args: &[String]) -> Result<(), String> {
    use std::process::Stdio;
    std::process::Command::new("/bin/sh")
        .arg("-c")
        .arg(script)
        .arg("velox-update")
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| ft("Could not start the installer: {}", &[e.to_string()]))?;
    Ok(())
}

#[cfg(target_os = "linux")]
fn install_linux(archive: &Path, dir: &Path) -> Result<(), String> {
    let status = std::process::Command::new("tar")
        .arg("-xzf")
        .arg(archive)
        .arg("-C")
        .arg(dir)
        .status()
        .map_err(|e| ft("Could not extract the update: {}", &[e.to_string()]))?;
    if !status.success() {
        return Err(ft("Could not extract the update: {}", &[status.to_string()]));
    }
    let new_bin = [dir.join("velox-linux").join("Velox"), dir.join("Velox")]
        .into_iter()
        .find(|p| p.exists())
        .ok_or_else(|| t("Could not extract the update.").to_string())?;
    let exe = std::env::current_exe()
        .map_err(|e| ft("Could not replace Velox. Use the release page to update.", &[]).to_string() + &format!(" ({e})"))?;
    let staged = exe.with_file_name("Velox.new");
    std::fs::copy(&new_bin, &staged).map_err(|_| {
        t("Could not replace Velox. Use the release page to update.").to_string()
    })?;
    let pid = std::process::id().to_string();
    let script = r#"
while kill -0 "$1" 2>/dev/null; do sleep 0.2; done
mv -f "$2" "$3" || exit 1
chmod +x "$3" || exit 1
"$3" >/dev/null 2>&1 &
"#;
    spawn_detached(
        script,
        &[
            pid,
            staged.to_string_lossy().to_string(),
            exe.to_string_lossy().to_string(),
        ],
    )
}

#[cfg(target_os = "macos")]
fn install_macos(archive: &Path, dir: &Path) -> Result<(), String> {
    let extract = dir.join("app");
    std::fs::create_dir_all(&extract)
        .map_err(|e| ft("Could not extract the update: {}", &[e.to_string()]))?;
    let status = std::process::Command::new("ditto")
        .args(["-x", "-k"])
        .arg(archive)
        .arg(&extract)
        .status()
        .map_err(|e| ft("Could not extract the update: {}", &[e.to_string()]))?;
    if !status.success() {
        return Err(ft("Could not extract the update: {}", &[status.to_string()]));
    }
    let new_app = extract.join("Velox.app");
    if !new_app.exists() {
        return Err(t("Could not extract the update.").to_string());
    }
    let exe = std::env::current_exe()
        .map_err(|e| ft("Could not replace Velox. Use the release page to update.", &[]).to_string() + &format!(" ({e})"))?;
    let app = exe
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        .ok_or_else(|| t("Could not replace Velox. Use the release page to update.").to_string())?;
    let app_path = app.to_string_lossy().to_string();
    let pid = std::process::id().to_string();
    let script = r#"
while kill -0 "$1" 2>/dev/null; do sleep 0.2; done
rm -rf "$3" || exit 1
cp -R "$2" "$3" || exit 1
open "$3"
"#;
    spawn_detached(
        script,
        &[
            pid,
            new_app.to_string_lossy().to_string(),
            app_path,
        ],
    )
}

fn install_flatpak(url: &str) -> Result<(), String> {
    // The host downloads the bundle and reinstalls Velox, then starts the new version.
    let script = r#"
d=$(mktemp -d) || exit 1
curl -fsSL "$1" -o "$d/velox.flatpak" || { rm -rf "$d"; exit 1; }
flatpak install --user --noninteractive --reinstall "$d/velox.flatpak" || { rm -rf "$d"; exit 1; }
rm -rf "$d"
nohup sh -c 'sleep 2; flatpak run io.github.ziad_yousfi.Velox' >/dev/null 2>&1 &
exit 0
"#;
    let output = std::process::Command::new("flatpak-spawn")
        .args(["--host", "sh", "-c", script, "_", url])
        .output()
        .map_err(|e| ft("Could not start the installer: {}", &[e.to_string()]))?;
    if !output.status.success() {
        return Err(t("Could not replace Velox. Use the release page to update.").to_string());
    }
    Ok(())
}
