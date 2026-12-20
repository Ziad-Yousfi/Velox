use std::path::{Path, PathBuf};

const IGNORE_PATTERNS: &[&str] = &[
    "unins",
    "uninstall",
    "setup",
    "install",
    "crash",
    "report",
    "helper",
    "launcher_helper",
    "cefsubprocess",
    "cef_subprocess",
    "dxsetup",
    "vcredist",
    "vc_redist",
    "unarc",
    "7z",
    "7zg",
    "dotnet",
    "directx",
    "physxcooking",
    "uplayinstaller",
    "easyanticheat",
    "battleye",
    "be_service",
    "steamerrorreporter",
    "steamwebhelper",
    "gameoverlayui",
    "winstore.app",
];

/// True if the file can be launched as a game on this platform.
/// Windows uses .exe files; macOS and Linux use files with the executable bit.
pub fn is_launchable(path: &Path) -> bool {
    if !path.is_file() {
        return false;
    }
    #[cfg(windows)]
    {
        let is_exe = path
            .extension()
            .map(|x| x.to_string_lossy().eq_ignore_ascii_case("exe"))
            .unwrap_or(false);
        return is_exe && is_likely_game_exe(path);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let is_exec = std::fs::metadata(path)
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false);
        return is_exec && is_likely_game_exe(path);
    }
}

/// Adds the executable filter only on Windows. On macOS and Linux the file
/// picker shows all files, because game binaries often have no extension.
pub trait ExeFilter {
    fn with_exe_filter(self) -> Self;
}

impl ExeFilter for rfd::FileDialog {
    fn with_exe_filter(self) -> Self {
        #[cfg(windows)]
        {
            self.add_filter(crate::i18n::t("Executables"), &["exe", "lnk", "bat", "cmd"])
        }
        #[cfg(not(windows))]
        {
            self
        }
    }
}

pub fn is_likely_game_exe(exe_path: &Path) -> bool {
    let name = exe_path
        .file_stem()
        .map(|s| s.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    !IGNORE_PATTERNS.iter().any(|p| name.contains(p))
}

pub fn find_best_exe(folder: &Path) -> Option<PathBuf> {
    if !folder.is_dir() {
        return None;
    }
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = std::fs::read_dir(folder) {
        for e in entries.flatten() {
            let p = e.path();
            if is_launchable(&p) {
                candidates.push(p);
            }
        }
    }
    if candidates.is_empty() {
        if let Ok(entries) = std::fs::read_dir(folder) {
            for e in entries.flatten() {
                let sub = e.path();
                if sub.is_dir() {
                    if let Ok(sub_entries) = std::fs::read_dir(&sub) {
                        for se in sub_entries.flatten() {
                            let p = se.path();
                            if is_launchable(&p) {
                                candidates.push(p);
                            }
                        }
                    }
                }
            }
        }
    }
    if candidates.is_empty() {
        return None;
    }
    if candidates.len() == 1 {
        return Some(candidates[0].clone());
    }

    let norm = |s: &str| s.to_lowercase().replace([' ', '-', '_'], "");
    let folder_name = norm(&folder.file_name()?.to_string_lossy());
    for c in &candidates {
        if let Some(stem) = c.file_stem() {
            let stem_n = norm(&stem.to_string_lossy());
            if !folder_name.is_empty()
                && (stem_n == folder_name || folder_name.contains(&stem_n) || stem_n.contains(&folder_name))
            {
                return Some(c.clone());
            }
        }
    }
    candidates
        .into_iter()
        .max_by_key(|p| std::fs::metadata(p).map(|m| m.len()).unwrap_or(0))
}

pub fn pretty_name(folder: &Path) -> String {
    let mut name = folder
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| crate::i18n::t("Game").to_string());
    let lower = name.to_lowercase();
    for suffix in [
        "_win64", "_win32", "-win64", "-win32", "_release", "-release", "_game", "-game",
    ] {
        if lower.ends_with(suffix) {
            let new_len = name.len() - suffix.len();
            name.truncate(new_len);
            break;
        }
    }
    title_case(&name.replace(['_', '-'], " "))
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut chars = w.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}
