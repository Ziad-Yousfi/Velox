use std::path::{Path, PathBuf};

#[cfg(windows)]
use windows_sys::Win32::Networking::WinHttp::*;

pub const DEFAULT_AI_URL: &str = "https://api.openai.com/v1/chat/completions";
pub const DEFAULT_AI_MODEL: &str = "gpt-4o-mini";

#[derive(Clone)]
pub struct AiConfig {
    pub key: String,
    pub model: String,
    pub url: String,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            key: String::new(),
            model: DEFAULT_AI_MODEL.to_string(),
            url: DEFAULT_AI_URL.to_string(),
        }
    }
}

/// Lists candidate launchers (.exe, .lnk, .bat, .cmd) inside a folder, up to 3 levels deep.
pub fn collect_candidates(folder: &Path, limit: usize) -> Vec<PathBuf> {
    fn walk(dir: &Path, depth: u32, out: &mut Vec<PathBuf>, limit: usize) {
        if depth > 3 || out.len() >= limit {
            return;
        }
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        let mut dirs = Vec::new();
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                dirs.push(p);
            } else if p.is_file() {
                let ext = p
                    .extension()
                    .map(|x| x.to_string_lossy().to_lowercase())
                    .unwrap_or_default();
                let _ = ext;
                if crate::scan::is_launchable(&p) {
                    out.push(p);
                    if out.len() >= limit {
                        return;
                    }
                }
            }
        }
        for d in dirs {
            walk(&d, depth + 1, out, limit);
        }
    }
    let mut out = Vec::new();
    walk(folder, 0, &mut out, limit);
    out
}

fn trim_chars(s: &str, max: usize) -> String {
    let t = s.trim();
    if t.chars().count() > max {
        format!("{}…", t.chars().take(max).collect::<String>())
    } else {
        t.to_string()
    }
}

/// Sends a chat completion request to an OpenAI-compatible endpoint and returns the reply text.
pub fn chat_completion(cfg: &AiConfig, prompt: &str) -> Result<String, String> {
    if cfg.key.trim().is_empty() {
        return Err(crate::i18n::t("No API key configured. Add it in Settings.").to_string());
    }
    let url = if cfg.url.trim().is_empty() { DEFAULT_AI_URL } else { cfg.url.trim() };
    let model = if cfg.model.trim().is_empty() { DEFAULT_AI_MODEL } else { cfg.model.trim() };

    let body = serde_json::json!({
        "model": model,
        "temperature": 0,
        "messages": [
            {"role": "system", "content": "Tu es un assistant pour un lanceur de jeux Windows. Tu réponds uniquement par un objet JSON valide, sans texte autour."},
            {"role": "user", "content": prompt}
        ]
    });
    let resp = http_post_json(url, cfg.key.trim(), &body.to_string())?;
    let v: serde_json::Value = serde_json::from_str(&resp)
        .map_err(|_| crate::i18n::ft("Invalid AI service response: {}", &[trim_chars(&resp, 200)]))?;
    if let Some(err) = v.get("error") {
        let msg = err
            .get("message")
            .and_then(|m| m.as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| err.to_string());
        return Err(crate::i18n::ft("AI service error: {}", &[trim_chars(&msg, 200)]));
    }
    let content = v["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| crate::i18n::t("AI service returned an empty reply.").to_string())?;
    Ok(content.to_string())
}

/// Asks the AI which executable in `folder` is the real launcher.
/// Returns (absolute exe path, suggested game name).
pub fn find_launcher(cfg: &AiConfig, folder: &Path, folder_name: &str) -> Result<(String, String), String> {
    if !folder.is_dir() {
        return Err(crate::i18n::t("Folder not found.").to_string());
    }
    let candidates = collect_candidates(folder, 80);
    if candidates.is_empty() {
        return Err(crate::i18n::t("No executable found in this folder.").to_string());
    }
    let rels: Vec<String> = candidates
        .iter()
        .map(|p| {
            p.strip_prefix(folder)
                .unwrap_or(p)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    let list = rels.join("\n");
    let prompt = format!(
        "Jeu ou dossier : « {name} ».\n\
         Dossier : {folder}\n\
         Choisis l'exécutable qui lance réellement le jeu, pas un désinstalleur, un outil de configuration, un benchmark, un anti-triche ou un redistribuable.\n\
         Réponds uniquement en JSON : {{\"exe\": \"chemin relatif exact pris dans la liste\", \"name\": \"nom propre du jeu\"}}\n\
         Liste des fichiers :\n{list}",
        name = folder_name,
        folder = folder.display(),
        list = list
    );
    let content = chat_completion(cfg, &prompt)?;

    // Extract JSON object from the reply (tolerate code fences or extra text).
    let clean = content.trim().trim_start_matches("```json").trim_start_matches("```").trim_end_matches("```").trim();
    let parsed: Option<serde_json::Value> = serde_json::from_str(clean).ok().or_else(|| {
        let start = clean.find('{')?;
        let end = clean.rfind('}')?;
        if end > start {
            serde_json::from_str(&clean[start..=end]).ok()
        } else {
            None
        }
    });
    let mut guess = String::new();
    let mut ai_name = String::new();
    if let Some(v) = &parsed {
        guess = v["exe"].as_str().unwrap_or("").replace('\\', "/").trim().trim_matches('"').to_string();
        ai_name = v["name"].as_str().unwrap_or("").trim().to_string();
    }

    let norm = |s: &str| s.replace('\\', "/").trim_start_matches("./").to_lowercase();
    let mut chosen: Option<usize> = None;
    if !guess.is_empty() {
        let g = norm(&guess);
        let g_name = g.rsplit('/').next().unwrap_or("").to_string();
        chosen = rels.iter().position(|r| norm(r) == g);
        if chosen.is_none() {
            chosen = rels.iter().position(|r| norm(r).ends_with(&format!("/{g}")));
        }
        if chosen.is_none() && !g_name.is_empty() {
            chosen = rels.iter().position(|r| norm(r).rsplit('/').next().unwrap_or("") == g_name);
        }
    }
    // Fallback: look for any candidate path or file name mentioned in the reply.
    if chosen.is_none() {
        let lower = content.to_lowercase().replace('\\', "/");
        chosen = rels.iter().position(|r| lower.contains(&norm(r)));
        if chosen.is_none() {
            chosen = rels
                .iter()
                .position(|r| lower.contains(&norm(r).rsplit('/').next().unwrap_or("")));
        }
    }
    let idx = chosen.ok_or_else(|| {
        crate::i18n::ft(
            "The AI did not pick a valid launcher. Reply: {}",
            &[trim_chars(&content.replace('\n', " "), 140)],
        )
    })?;
    let name = if ai_name.is_empty() || ai_name.chars().count() > 60 {
        folder_name.to_string()
    } else {
        ai_name
    };
    Ok((candidates[idx].to_string_lossy().to_string(), name))
}

fn parse_url(url: &str) -> Result<(String, u16, String, bool), String> {
    let (secure, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, r)
    } else {
        return Err(crate::i18n::t("Invalid URL: it must start with https:// or http://").to_string());
    };
    let (hostport, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let (host, port) = match hostport.rsplit_once(':') {
        Some((h, p)) if !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()) => (
            h.to_string(),
            p.parse::<u16>().map_err(|_| crate::i18n::t("Invalid port in the URL.").to_string())?,
        ),
        _ => (hostport.to_string(), if secure { 443 } else { 80 }),
    };
    if host.is_empty() {
        return Err(crate::i18n::t("Invalid URL: missing host.").to_string());
    }
    Ok((host, port, path.to_string(), secure))
}

#[cfg(windows)]
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Minimal HTTPS/HTTP POST using the Windows WinHTTP library (no extra TLS dependency).
#[cfg(windows)]
pub fn http_post_json(url: &str, api_key: &str, body: &str) -> Result<String, String> {
    let (host, port, path, secure) = parse_url(url)?;
    unsafe {
        let session = WinHttpOpen(
            to_wide("Velox").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err(crate::i18n::t("Could not initialize WinHTTP.").to_string());
        }
        WinHttpSetTimeouts(session, 15000, 15000, 30000, 60000);

        let connect = WinHttpConnect(session, to_wide(&host).as_ptr(), port, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err(crate::i18n::ft("Could not connect to the server “{}”.", &[host.to_string()]));
        }

        let verb = to_wide("POST");
        let obj = to_wide(&path);
        let flags: u32 = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let request = WinHttpOpenRequest(
            connect,
            verb.as_ptr(),
            obj.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("Could not create the HTTP request.").to_string());
        }

        let headers = to_wide(&format!(
            "Content-Type: application/json\r\nAccept: application/json\r\nAuthorization: Bearer {}\r\n",
            api_key
        ));
        let bytes = body.as_bytes();
        let sent = WinHttpSendRequest(
            request,
            headers.as_ptr(),
            u32::MAX,
            bytes.as_ptr() as *const core::ffi::c_void,
            bytes.len() as u32,
            bytes.len() as u32,
            0,
        );
        if sent == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("Request failed. Check the Internet connection and the API URL.").to_string());
        }
        if WinHttpReceiveResponse(request, std::ptr::null_mut()) == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("No response from the AI service (timeout or server unreachable).").to_string());
        }

        let mut status: u32 = 0;
        let mut size: u32 = 4;
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut core::ffi::c_void,
            &mut size,
            std::ptr::null_mut(),
        );

        let mut text: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut read: u32 = 0;
            let ok = WinHttpReadData(
                request,
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                buf.len() as u32,
                &mut read,
            );
            if ok == 0 || read == 0 {
                break;
            }
            text.extend_from_slice(&buf[..read as usize]);
            if text.len() > 2_000_000 {
                break;
            }
        }
        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);

        let text = String::from_utf8_lossy(&text).to_string();
        if status != 200 {
            let short = trim_chars(&text.replace('\n', " "), 240);
            return Err(crate::i18n::ft(
                "The AI service rejected the request (HTTP {}). {}",
                &[status.to_string(), short.to_string()],
            ));
        }
        Ok(text)
    }
}

#[cfg(not(windows))]
pub fn http_post_json(url: &str, api_key: &str, body: &str) -> Result<String, String> {
    let body_file = curl::temp_file("post");
    std::fs::write(&body_file, body).map_err(|e| e.to_string())?;
    let args = vec![
        "-X".to_string(),
        "POST".to_string(),
        "-H".to_string(),
        "Content-Type: application/json".to_string(),
        "-H".to_string(),
        "Accept: application/json".to_string(),
        "-H".to_string(),
        format!("Authorization: Bearer {}", api_key),
        "--data-binary".to_string(),
        format!("@{}", body_file.display()),
        url.to_string(),
    ];
    let res = curl::request(&args);
    let _ = std::fs::remove_file(&body_file);
    let (status, data) = res?;
    let text = String::from_utf8_lossy(&data).to_string();
    if status != 200 {
        let short = trim_chars(&text.replace('\n', " "), 240);
        return Err(crate::i18n::ft(
            "The AI service rejected the request (HTTP {}). {}",
            &[status.to_string(), short.to_string()],
        ));
    }
    Ok(text)
}

/// Minimal HTTPS/HTTP GET using the Windows WinHTTP library. Returns (status, body).
#[cfg(windows)]
pub fn http_get(url: &str, headers: &str) -> Result<(u32, String), String> {
    let (host, port, path, secure) = parse_url(url)?;
    unsafe {
        let session = WinHttpOpen(
            to_wide("Velox").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err(crate::i18n::t("Could not initialize WinHTTP.").to_string());
        }
        WinHttpSetTimeouts(session, 10000, 10000, 15000, 20000);

        let connect = WinHttpConnect(session, to_wide(&host).as_ptr(), port, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err(crate::i18n::ft("Could not connect to the server “{}”.", &[host.to_string()]));
        }

        let verb = to_wide("GET");
        let obj = to_wide(&path);
        let flags: u32 = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let request = WinHttpOpenRequest(
            connect,
            verb.as_ptr(),
            obj.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("Could not create the HTTP request.").to_string());
        }

        let hdr = to_wide(headers);
        if WinHttpSendRequest(request, hdr.as_ptr(), u32::MAX, std::ptr::null(), 0, 0, 0) == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("Request failed. Check the Internet connection.").to_string());
        }
        if WinHttpReceiveResponse(request, std::ptr::null_mut()) == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("No response from the server (timeout or server unreachable).").to_string());
        }

        let mut status: u32 = 0;
        let mut size: u32 = 4;
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut core::ffi::c_void,
            &mut size,
            std::ptr::null_mut(),
        );

        let mut text: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut read: u32 = 0;
            let ok = WinHttpReadData(
                request,
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                buf.len() as u32,
                &mut read,
            );
            if ok == 0 || read == 0 {
                break;
            }
            text.extend_from_slice(&buf[..read as usize]);
            if text.len() > 1_000_000 {
                break;
            }
        }
        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);
        Ok((status, String::from_utf8_lossy(&text).to_string()))
    }
}

#[cfg(not(windows))]
pub fn http_get(url: &str, headers: &str) -> Result<(u32, String), String> {
    let mut args: Vec<String> = Vec::new();
    for line in headers.lines() {
        let line = line.trim();
        if !line.is_empty() {
            args.push("-H".to_string());
            args.push(line.to_string());
        }
    }
    args.push(url.to_string());
    let (status, body) = curl::request(&args)?;
    Ok((status, String::from_utf8_lossy(&body).to_string()))
}

/// Opens a URL in the default browser.
pub fn open_url(url: &str) -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let op = to_wide("open");
        let file = to_wide(url);
        let res = ShellExecuteW(
            std::ptr::null_mut(),
            op.as_ptr(),
            file.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        );
        res as usize > 32
    }
    #[cfg(not(windows))]
    {
        let opener = if cfg!(target_os = "macos") { "open" } else { "xdg-open" };
        std::process::Command::new(opener)
            .arg(url)
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok()
    }
}

/// Minimal HTTPS/HTTP GET that returns the raw response body bytes.
#[cfg(windows)]
pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let (host, port, path, secure) = parse_url(url)?;
    unsafe {
        let session = WinHttpOpen(
            to_wide("Velox").as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if session.is_null() {
            return Err(crate::i18n::t("Could not initialize WinHTTP.").to_string());
        }
        WinHttpSetTimeouts(session, 10000, 10000, 15000, 20000);

        let connect = WinHttpConnect(session, to_wide(&host).as_ptr(), port, 0);
        if connect.is_null() {
            WinHttpCloseHandle(session);
            return Err(crate::i18n::ft("Could not connect to the server “{}”.", &[host.to_string()]));
        }

        let verb = to_wide("GET");
        let obj = to_wide(&path);
        let flags: u32 = if secure { WINHTTP_FLAG_SECURE } else { 0 };
        let request = WinHttpOpenRequest(
            connect,
            verb.as_ptr(),
            obj.as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            std::ptr::null(),
            flags,
        );
        if request.is_null() {
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("Could not create the HTTP request.").to_string());
        }

        if WinHttpSendRequest(request, std::ptr::null(), 0, std::ptr::null(), 0, 0, 0) == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("Request failed. Check the Internet connection.").to_string());
        }
        if WinHttpReceiveResponse(request, std::ptr::null_mut()) == 0 {
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            return Err(crate::i18n::t("No response from the server (timeout or server unreachable).").to_string());
        }

        let mut status: u32 = 0;
        let mut size: u32 = 4;
        WinHttpQueryHeaders(
            request,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            std::ptr::null(),
            &mut status as *mut u32 as *mut core::ffi::c_void,
            &mut size,
            std::ptr::null_mut(),
        );

        let mut data: Vec<u8> = Vec::new();
        let mut buf = [0u8; 8192];
        loop {
            let mut read: u32 = 0;
            let ok = WinHttpReadData(
                request,
                buf.as_mut_ptr() as *mut core::ffi::c_void,
                buf.len() as u32,
                &mut read,
            );
            if ok == 0 || read == 0 {
                break;
            }
            data.extend_from_slice(&buf[..read as usize]);
            if data.len() > 5_000_000 {
                break;
            }
        }
        WinHttpCloseHandle(request);
        WinHttpCloseHandle(connect);
        WinHttpCloseHandle(session);

        if status != 200 {
            return Err(crate::i18n::ft("Server returned HTTP {}.", &[status.to_string()]));
        }
        if data.is_empty() {
            return Err(crate::i18n::t("Empty response.").to_string());
        }
        Ok(data)
    }
}

#[cfg(not(windows))]
pub fn http_get_bytes(url: &str) -> Result<Vec<u8>, String> {
    let (status, data) = curl::request(&[url.to_string()])?;
    if status != 200 {
        return Err(crate::i18n::ft("Server returned HTTP {}.", &[status.to_string()]));
    }
    if data.is_empty() {
        return Err(crate::i18n::t("Empty response.").to_string());
    }
    Ok(data)
}

/// Downloads a URL to a file on disk (used for updates). No size limit in memory.
pub fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        use std::io::Write;
        let (host, port, path, secure) = parse_url(url)?;
        unsafe {
            let session = WinHttpOpen(
                to_wide("Velox").as_ptr(),
                WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
                std::ptr::null(),
                std::ptr::null(),
                0,
            );
            if session.is_null() {
                return Err(crate::i18n::t("Could not initialize WinHTTP.").to_string());
            }
            WinHttpSetTimeouts(session, 15000, 15000, 60000, 120000);
            let connect = WinHttpConnect(session, to_wide(&host).as_ptr(), port, 0);
            if connect.is_null() {
                WinHttpCloseHandle(session);
                return Err(crate::i18n::ft("Could not connect to the server “{}”.", &[host.to_string()]));
            }
            let verb = to_wide("GET");
            let obj = to_wide(&path);
            let flags: u32 = if secure { WINHTTP_FLAG_SECURE } else { 0 };
            let request = WinHttpOpenRequest(
                connect,
                verb.as_ptr(),
                obj.as_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                std::ptr::null(),
                flags,
            );
            if request.is_null() {
                WinHttpCloseHandle(connect);
                WinHttpCloseHandle(session);
                return Err(crate::i18n::t("Could not create the HTTP request.").to_string());
            }
            let hdr = to_wide("User-Agent: Velox\r\n");
            if WinHttpSendRequest(request, hdr.as_ptr(), u32::MAX, std::ptr::null(), 0, 0, 0) == 0
                || WinHttpReceiveResponse(request, std::ptr::null_mut()) == 0
            {
                WinHttpCloseHandle(request);
                WinHttpCloseHandle(connect);
                WinHttpCloseHandle(session);
                return Err(crate::i18n::t("Request failed. Check the Internet connection.").to_string());
            }
            let mut status: u32 = 0;
            let mut size: u32 = 4;
            WinHttpQueryHeaders(
                request,
                WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
                std::ptr::null(),
                &mut status as *mut u32 as *mut core::ffi::c_void,
                &mut size,
                std::ptr::null_mut(),
            );
            if status != 200 {
                WinHttpCloseHandle(request);
                WinHttpCloseHandle(connect);
                WinHttpCloseHandle(session);
                return Err(crate::i18n::ft("Server returned HTTP {}.", &[status.to_string()]));
            }
            let mut file = std::fs::File::create(dest)
                .map_err(|e| crate::i18n::ft("Could not prepare the update: {}", &[e.to_string()]))?;
            let mut buf = [0u8; 16384];
            let result = loop {
                let mut read: u32 = 0;
                let ok = WinHttpReadData(
                    request,
                    buf.as_mut_ptr() as *mut core::ffi::c_void,
                    buf.len() as u32,
                    &mut read,
                );
                if ok == 0 || read == 0 {
                    break Ok(());
                }
                if let Err(e) = file.write_all(&buf[..read as usize]) {
                    break Err(crate::i18n::ft("Could not prepare the update: {}", &[e.to_string()]));
                }
            };
            WinHttpCloseHandle(request);
            WinHttpCloseHandle(connect);
            WinHttpCloseHandle(session);
            result
        }
    }
    #[cfg(not(windows))]
    {
        let out = std::process::Command::new("curl")
            .args(["-fsSL", "--retry", "2", "--max-time", "900", "-o"])
            .arg(dest)
            .arg(url)
            .output()
            .map_err(|e| crate::i18n::ft("Download failed: {}", &[e.to_string()]))?;
        if !out.status.success() {
            let msg = String::from_utf8_lossy(&out.stderr).trim().chars().take(200).collect::<String>();
            return Err(crate::i18n::ft("Download failed: {}", &[msg]));
        }
        Ok(())
    }
}

/// Network calls on macOS and Linux use the system curl command (no extra crate).
#[cfg(not(windows))]
mod curl {
    use std::path::PathBuf;
    use std::process::Command;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    pub fn temp_file(tag: &str) -> PathBuf {
        let n = COUNTER.fetch_add(1, Ordering::Relaxed);
        std::env::temp_dir().join(format!("velox-{}-{}-{}.tmp", tag, std::process::id(), n))
    }

    /// Runs curl and returns (HTTP status, response bytes).
    pub fn request(args: &[String]) -> Result<(u32, Vec<u8>), String> {
        let out = temp_file("body");
        let mut cmd = Command::new("curl");
        cmd.args(["-sS", "-L", "--max-time", "60", "-o"]);
        cmd.arg(&out);
        cmd.args(["-w", "%{http_code}"]);
        cmd.args(args);
        let output = cmd.output().map_err(|_| {
            crate::i18n::t("Request failed. Check the Internet connection and the API URL.").to_string()
        })?;
        let status = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u32>()
            .unwrap_or(0);
        let body = std::fs::read(&out).unwrap_or_default();
        let _ = std::fs::remove_file(&out);
        if !output.status.success() && status == 0 {
            return Err(crate::i18n::t("Request failed. Check the Internet connection.").to_string());
        }
        Ok((status, body))
    }
}
