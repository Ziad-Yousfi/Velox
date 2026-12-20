use std::collections::HashMap;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

/// Launches game executables and tracks their processes in a background thread.
pub struct Tracker {
    pids: Arc<Mutex<HashMap<u32, i64>>>,
    running: Arc<AtomicBool>,
    handle: Option<thread::JoinHandle<()>>,
    ended_rx: mpsc::Receiver<(i64, u32)>,
}

impl Tracker {
    pub fn new() -> Self {
        let (tx, rx) = mpsc::channel();
        let pids: Arc<Mutex<HashMap<u32, i64>>> = Arc::new(Mutex::new(HashMap::new()));
        let running = Arc::new(AtomicBool::new(true));

        let pids_bg = pids.clone();
        let running_bg = running.clone();
        let handle = thread::spawn(move || {
            while running_bg.load(Ordering::Relaxed) {
                let snapshot: Vec<(u32, i64)> = {
                    let map = pids_bg.lock().unwrap();
                    map.iter().map(|(pid, gid)| (*pid, *gid)).collect()
                };

                for (pid, game_id) in snapshot {
                    if is_process_running(pid) {
                        continue;
                    }
                    // The launched process may be a wrapper that started a child game process.
                    let active_child = find_child_pids(pid).into_iter().find(|c| is_process_running(*c));
                    let mut map = pids_bg.lock().unwrap();
                    if map.get(&pid) != Some(&game_id) {
                        continue;
                    }
                    if let Some(child) = active_child {
                        map.remove(&pid);
                        map.insert(child, game_id);
                        continue;
                    }
                    map.remove(&pid);
                    drop(map);
                    let _ = tx.send((game_id, pid));
                }

                for _ in 0..15 {
                    if !running_bg.load(Ordering::Relaxed) {
                        break;
                    }
                    thread::sleep(Duration::from_millis(100));
                }
            }
        });

        Self {
            pids,
            running,
            handle: Some(handle),
            ended_rx: rx,
        }
    }

    /// Launch a game and start tracking it. Returns the PID.
    pub fn launch_and_track(&self, exe_path: &str, game_id: i64) -> Result<u32, String> {
        let trimmed = exe_path.trim().trim_matches('"').trim_matches('\'');
        let path = Path::new(trimmed);
        if !path.exists() {
            return Err(crate::i18n::ft("Executable not found:\n{}", &[trimmed.to_string()]));
        }
        let exe_dir = path.parent().map(|p| p.to_path_buf());
        let lower = trimmed.to_lowercase();
        let is_shortcut = lower.ends_with(".lnk") || lower.ends_with(".bat") || lower.ends_with(".cmd");

        let pid = if is_shortcut {
            shell_execute(trimmed, exe_dir.as_deref(), "open")
                .ok_or_else(|| crate::i18n::t("Could not launch the shortcut (access denied?)").to_string())?
        } else {
            match spawn_process(trimmed, exe_dir.as_deref()) {
                Ok(pid) => pid,
                Err(e) if e.kind == LaunchErrorKind::ElevationRequired => {
                    shell_execute(trimmed, exe_dir.as_deref(), "runas")
                        .ok_or_else(|| crate::i18n::t("Administrator elevation (UAC) was refused or cancelled.").to_string())?
                }
                Err(e) => return Err(e.message),
            }
        };

        self.pids.lock().unwrap().insert(pid, game_id);
        Ok(pid)
    }

    /// Drain finished sessions: returns (game_id, pid).
    pub fn poll_ended(&self) -> Vec<(i64, u32)> {
        let mut out = Vec::new();
        while let Ok(item) = self.ended_rx.try_recv() {
            out.push(item);
        }
        out
    }

    pub fn is_running(&self, game_id: i64) -> bool {
        self.pids.lock().unwrap().values().any(|g| *g == game_id)
    }
}

impl Drop for Tracker {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

// ─────────────────────────── Windows implementation ───────────────────────────

#[derive(PartialEq)]
enum LaunchErrorKind {
    ElevationRequired,
    Other,
}

struct LaunchError {
    kind: LaunchErrorKind,
    message: String,
}

#[cfg(windows)]
fn spawn_process(exe: &str, dir: Option<&Path>) -> Result<u32, LaunchError> {
    use std::os::windows::process::CommandExt;
    use windows_sys::Win32::System::Threading::CREATE_NEW_PROCESS_GROUP;

    let mut cmd = Command::new(exe);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    cmd.creation_flags(CREATE_NEW_PROCESS_GROUP);
    match cmd.spawn() {
        Ok(child) => Ok(child.id()),
        Err(e) => {
            let code = e.raw_os_error().unwrap_or(0);
            let elevation = code == 740 || code == 5;
            Err(LaunchError {
                kind: if elevation { LaunchErrorKind::ElevationRequired } else { LaunchErrorKind::Other },
                message: crate::i18n::ft("Could not launch “{}”: {}", &[exe.to_string(), e.to_string()]),
            })
        }
    }
}

#[cfg(not(windows))]
fn spawn_process(exe: &str, dir: Option<&Path>) -> Result<u32, LaunchError> {
    let mut cmd = Command::new(exe);
    if let Some(d) = dir {
        cmd.current_dir(d);
    }
    match cmd.spawn() {
        Ok(child) => Ok(child.id()),
        Err(e) => Err(LaunchError {
            kind: LaunchErrorKind::Other,
            message: crate::i18n::ft("Could not launch “{}”: {}", &[exe.to_string(), e.to_string()]),
        }),
    }
}

#[cfg(windows)]
fn is_process_running(pid: u32) -> bool {
    use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ACCESS_DENIED, WAIT_TIMEOUT};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, WaitForSingleObject, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SYNCHRONIZE,
    };
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_SYNCHRONIZE, 0, pid);
        if handle.is_null() {
            // Access denied means the process exists (e.g. elevated game).
            return GetLastError() == ERROR_ACCESS_DENIED;
        }
        let result = WaitForSingleObject(handle, 0);
        CloseHandle(handle);
        result == WAIT_TIMEOUT
    }
}

#[cfg(target_os = "linux")]
fn is_process_running(pid: u32) -> bool {
    Path::new(&format!("/proc/{pid}")).exists()
}

#[cfg(all(unix, not(target_os = "linux")))]
fn is_process_running(pid: u32) -> bool {
    Command::new("ps")
        .args(["-p", &pid.to_string()])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(windows)]
fn find_child_pids(parent_pid: u32) -> Vec<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };
    let mut children = Vec::new();
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap.is_null() || snap == INVALID_HANDLE_VALUE {
            return children;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        if Process32FirstW(snap, &mut entry) != 0 {
            loop {
                if entry.th32ParentProcessID == parent_pid && entry.th32ProcessID != parent_pid {
                    children.push(entry.th32ProcessID);
                }
                if Process32NextW(snap, &mut entry) == 0 {
                    break;
                }
            }
        }
        CloseHandle(snap);
    }
    children
}

#[cfg(target_os = "linux")]
fn find_child_pids(parent_pid: u32) -> Vec<u32> {
    std::fs::read_to_string(format!("/proc/{parent_pid}/task/{parent_pid}/children"))
        .map(|s| s.split_whitespace().filter_map(|p| p.parse().ok()).collect())
        .unwrap_or_default()
}

#[cfg(all(unix, not(target_os = "linux")))]
fn find_child_pids(parent_pid: u32) -> Vec<u32> {
    Command::new("pgrep")
        .args(["-P", &parent_pid.to_string()])
        .output()
        .map(|o| {
            String::from_utf8_lossy(&o.stdout)
                .split_whitespace()
                .filter_map(|p| p.parse().ok())
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(windows)]
fn shell_execute(exe_path: &str, dir: Option<&Path>, verb: &str) -> Option<u32> {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::System::Threading::GetProcessId;
    use windows_sys::Win32::UI::Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW};
    use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    let wide = |s: &str| -> Vec<u16> { s.encode_utf16().chain(std::iter::once(0)).collect() };
    let verb_w = wide(verb);
    let file_w = wide(exe_path);
    let dir_w = dir.map(|d| wide(&d.to_string_lossy()));

    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verb_w.as_ptr();
        info.lpFile = file_w.as_ptr();
        if let Some(d) = &dir_w {
            info.lpDirectory = d.as_ptr();
        }
        info.nShow = SW_SHOWNORMAL;
        if ShellExecuteExW(&mut info) == 0 {
            return None;
        }
        if info.hProcess.is_null() {
            return None;
        }
        let pid = GetProcessId(info.hProcess);
        CloseHandle(info.hProcess);
        if pid == 0 { None } else { Some(pid) }
    }
}

#[cfg(not(windows))]
fn shell_execute(_exe_path: &str, _dir: Option<&Path>, _verb: &str) -> Option<u32> {
    None
}
