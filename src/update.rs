//! Checks the latest Velox release on GitHub.

pub const CURRENT_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const RELEASES_API: &str = "https://api.github.com/repos/Ziad-Yousfi/Velox/releases/latest";
pub const RELEASES_PAGE: &str = "https://github.com/Ziad-Yousfi/Velox/releases/latest";

pub struct UpdateInfo {
    pub latest: String,
    pub current: String,
    pub newer: bool,
    pub url: String,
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

/// Asks GitHub for the latest published release.
pub fn check_latest() -> Result<UpdateInfo, String> {
    let (status, body) = crate::ai::http_get(
        RELEASES_API,
        "Accept: application/vnd.github+json\r\nUser-Agent: Velox\r\n",
    )?;
    if status == 404 {
        return Err(crate::i18n::t("No release published on GitHub yet.").to_string());
    }
    if status != 200 {
        return Err(crate::i18n::ft("The GitHub server answered HTTP {}.", &[status.to_string()]));
    }
    let v: serde_json::Value =
        serde_json::from_str(&body).map_err(|_| crate::i18n::t("Invalid response from the GitHub server.").to_string())?;
    let tag = v
        .get("tag_name")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    if tag.is_empty() {
        return Err(crate::i18n::t("No release published on GitHub yet.").to_string());
    }
    let latest = tag.trim_start_matches(['v', 'V']).to_string();
    let url = v
        .get("html_url")
        .and_then(|u| u.as_str())
        .filter(|u| !u.is_empty())
        .unwrap_or(RELEASES_PAGE)
        .to_string();
    let current = CURRENT_VERSION.to_string();
    let newer = is_newer(&latest, &current);
    Ok(UpdateInfo {
        latest,
        current,
        newer,
        url,
    })
}
