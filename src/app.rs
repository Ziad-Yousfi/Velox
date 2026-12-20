use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Datelike;
use egui::{
    Align, Align2, Color32, Context, Id, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder, Vec2,
    ViewportCommand,
};
#[cfg(any(windows, target_os = "macos"))]
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
#[cfg(any(windows, target_os = "macos"))]
use tray_icon::{MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::covers::CoverCache;
use crate::emblems::{EmblemCache, EmblemTex};
use crate::db::Database;
use crate::i18n::{self, ft, t, Lang};
use crate::models::*;
use crate::theme::*;
use crate::tracker::Tracker;
use crate::ui::library::{draw_library, draw_title_bar};
use crate::ui::widgets::*;

pub const CARD_W: f32 = 240.0;
pub const CARD_H: f32 = 306.0;

pub struct DetectedGame {
    pub name: String,
    pub exe_path: String,
    pub selected: bool,
}

pub struct AddDialogState {
    pub tab: usize,
    pub folders: Vec<String>,
    pub detected: Vec<DetectedGame>,
    pub status: String,
    pub status_error: bool,
    pub manual_name: String,
    pub manual_exe: String,
    pub manual_cover: String,
    pub manual_error: String,
    pub ai_folder: String,
    pub ai_pending: bool,
    pub ai_status: String,
    pub ai_error: bool,
    pub ai_result: Option<(String, String)>,
    pub ai_rx: Option<std::sync::mpsc::Receiver<Result<(String, String), String>>>,
}

impl AddDialogState {
    pub fn new() -> Self {
        Self {
            tab: 0,
            folders: Vec::new(),
            detected: Vec::new(),
            status: String::new(),
            status_error: false,
            manual_name: String::new(),
            manual_exe: String::new(),
            manual_cover: String::new(),
            manual_error: String::new(),
            ai_folder: String::new(),
            ai_pending: false,
            ai_status: String::new(),
            ai_error: false,
            ai_result: None,
            ai_rx: None,
        }
    }
}

pub struct EditDialogState {
    pub game_id: i64,
    pub orig_name: String,
    pub name: String,
    pub exe_path: String,
    pub cover_path: Option<String>,
    pub emblem: i64,
    pub show_emblem_picker: bool,
    pub use_real_icon: bool,
    pub show_icon_picker: bool,
    pub icon_status: String,
    pub icon_pending: bool,
    pub icon_rx: Option<std::sync::mpsc::Receiver<Result<Vec<(String, Vec<u8>, String)>, String>>>,
    pub icon_candidates: Vec<crate::ui::edit_dialog::IconCandidate>,
    pub icon_selected: Option<usize>,
    pub confirm_delete: bool,
    pub error: String,
}

pub struct StatsState {
    pub game_id: i64,
    pub game_name: String,
    pub total_playtime: i64,
    pub session_count: i64,
    pub tab: usize,
    pub daily_map: BTreeMap<String, i64>,
    pub calendar: BTreeMap<u32, i64>,
    pub year: i32,
    pub month: u32,
    pub selected_day: Option<u32>,
    pub day_sessions: Vec<Session>,
}

impl StatsState {
    pub fn load(db: &Database, game: &Game) -> Self {
        let now = chrono::Local::now().naive_local().date();
        let mut st = Self {
            game_id: game.id,
            game_name: game.name.clone(),
            total_playtime: game.total_playtime_seconds,
            session_count: db.get_game_session_count(game.id).unwrap_or(0),
            tab: 0,
            daily_map: db.get_daily_playtime(game.id, 30).unwrap_or_default(),
            calendar: BTreeMap::new(),
            year: now.year(),
            month: now.month(),
            selected_day: None,
            day_sessions: Vec::new(),
        };
        st.reload_month(db);
        st
    }

    pub fn reload_month(&mut self, db: &Database) {
        self.calendar = db.get_calendar_data(self.game_id, self.year, self.month).unwrap_or_default();
        self.selected_day = None;
        self.day_sessions.clear();
    }

    pub fn change_month(&mut self, db: &Database, delta: i32) {
        let mut y = self.year;
        let mut m = self.month as i32 + delta;
        if m < 1 {
            m = 12;
            y -= 1;
        } else if m > 12 {
            m = 1;
            y += 1;
        }
        self.year = y;
        self.month = m as u32;
        self.reload_month(db);
    }

    pub fn select_day(&mut self, db: &Database, day: u32) {
        let date = format!("{:04}-{:02}-{:02}", self.year, self.month, day);
        self.day_sessions = db.get_sessions_for_day(self.game_id, &date).unwrap_or_default();
        self.selected_day = Some(day);
    }
}

pub struct GlobalState {
    pub tab: usize,
    pub stats: CombinedStats,
    pub games: Vec<Game>,
    pub daily_map: BTreeMap<String, i64>,
}

impl GlobalState {
    pub fn load(db: &Database) -> Self {
        let stats = db.get_combined_stats().unwrap_or_default();
        let mut games = db.get_all_games().unwrap_or_default();
        games.sort_by(|a, b| b.total_playtime_seconds.cmp(&a.total_playtime_seconds).then_with(|| a.name.cmp(&b.name)));
        Self {
            tab: 0,
            stats,
            games,
            daily_map: db.get_combined_daily_playtime(30).unwrap_or_default(),
        }
    }
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub at: Instant,
}

pub struct VeloxApp {
    pub db: Database,
    pub db_dir: PathBuf,
    pub theme: Theme,
    pub theme_idx: usize,
    pub minimize_to_tray: bool,
    pub lang: Lang,
    pub games: Vec<Game>,
    pub cover_cache: CoverCache,
    pub emblem_cache: EmblemCache,
    pub tracker: Tracker,
    pub active_sessions: HashMap<i64, i64>,
    pub running: HashSet<i64>,
    #[cfg(any(windows, target_os = "macos"))]
    pub tray: Option<TrayIcon>,
    pub show_flag: Arc<AtomicBool>,
    pub quitting: bool,
    pub last_refresh: Instant,
    pub bust_tex: Option<TextureHandle>,
    pub column_tex: Option<TextureHandle>,
    pub ai_key: String,
    pub ai_model: String,
    pub ai_url: String,
    pub steamgriddb_key: String,
    pub add_dialog: Option<AddDialogState>,
    pub edit_dialog: Option<EditDialogState>,
    pub stats_dialog: Option<StatsState>,
    pub global_dialog: Option<GlobalState>,
    pub settings_open: bool,
    pub toast_state: Option<Toast>,
    pub pending_resize: Option<Vec2>,
    pub centered: bool,
    pub update_rx: Option<std::sync::mpsc::Receiver<Result<crate::update::UpdateInfo, String>>>,
    pub update_pending: bool,
    pub update_status: String,
    pub update_error: bool,
    pub update_url: Option<String>,
    pub update_asset: Option<(String, String)>,
    pub update_installing: bool,
    pub update_install_rx: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
}

fn resolve_db_path() -> PathBuf {
    // Flatpak: /app is read-only. Keep the database in the app data folder.
    if crate::update::is_flatpak() {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let dir = home.join(".local").join("share").join("velox");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("launcher.db");
    }
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));
    let exe_db = exe_dir.join("launcher.db");
    if exe_db.exists() {
        return exe_db;
    }
    if let Ok(cwd) = std::env::current_dir() {
        let cwd_db = cwd.join("launcher.db");
        if cwd_db.exists() {
            return cwd_db;
        }
    }
    exe_db
}

fn load_settings(dir: &Path) -> (usize, bool, crate::ai::AiConfig, Lang, String) {
    let mut theme_idx = 0usize;
    let mut minimize = true;
    let mut ai = crate::ai::AiConfig::default();
    let mut lang = Lang::En;
    let mut sgdb_key = String::new();
    if let Ok(text) = std::fs::read_to_string(dir.join("velox.cfg")) {
        for line in text.lines() {
            let mut parts = line.splitn(2, '=');
            let key = parts.next().unwrap_or("").trim();
            let val = parts.next().unwrap_or("").trim();
            match key {
                "theme" => theme_idx = val.parse::<usize>().unwrap_or(0),
                "minimize_to_tray" => minimize = val != "0",
                "lang" => lang = Lang::from_code(val),
                "ai_key" => ai.key = val.to_string(),
                "ai_model" => {
                    if !val.is_empty() {
                        ai.model = val.to_string();
                    }
                }
                "ai_url" => {
                    if !val.is_empty() {
                        ai.url = val.to_string();
                    }
                }
                "steamgriddb_key" => {
                    sgdb_key = val.to_string();
                }
                _ => {}
            }
        }
    }
    (theme_idx, minimize, ai, lang, sgdb_key)
}

#[cfg(any(windows, target_os = "macos"))]
fn build_tray() -> Option<TrayIcon> {
    let img = image::load_from_memory(crate::ICON_PNG).ok()?.to_rgba8();
    let (w, h) = img.dimensions();
    let icon = tray_icon::Icon::from_rgba(img.into_raw(), w, h).ok()?;
    let menu = Menu::new();
    let open = MenuItem::with_id("open", t("Open Velox"), true, None);
    let sep = PredefinedMenuItem::separator();
    let quit = MenuItem::with_id("quit", t("Quit Velox"), true, None);
    menu.append(&open).ok()?;
    menu.append(&sep).ok()?;
    menu.append(&quit).ok()?;
    TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Velox Gaming Launcher")
        .with_icon(icon)
        .build()
        .ok()
}

impl VeloxApp {
    pub fn new(cc: &eframe::CreationContext<'_>, show_flag: Arc<AtomicBool>) -> Self {
        let ctx = &cc.egui_ctx;
        install_fonts(ctx);

        let db_path = resolve_db_path();
        let db_dir = db_path.parent().map(|p| p.to_path_buf()).unwrap_or_else(|| PathBuf::from("."));
        let (theme_idx, minimize_to_tray, ai_cfg, lang, sgdb_key) = load_settings(&db_dir);
        i18n::set_lang(lang);
        let db = Database::open(&db_path).unwrap_or_else(|e| panic!("{}: {e}", t("Could not open launcher.db")));
        let themes = Theme::all();
        let theme_idx = theme_idx.min(themes.len() - 1);
        let theme = themes[theme_idx].clone();
        apply_style(ctx, &theme);

        let load_tex = |name: &str, bytes: &[u8], w: u32, h: u32| -> Option<TextureHandle> {
            let img = image::load_from_memory(bytes).ok()?;
            let rgba = img.resize_exact(w, h, image::imageops::FilterType::Triangle).to_rgba8();
            let color_image = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
            Some(ctx.load_texture(name, color_image, egui::TextureOptions::LINEAR))
        };
        // Pixel-art marble bust for the stats title, classical column for the library title.
        let bust_tex = load_tex("velox-bust", crate::BUST_PNG, 96, 100);
        let column_tex = load_tex("velox-column", crate::COLUMN_PNG, 96, 144);

        let games = db.get_all_games().unwrap_or_default();
        let tracker = Tracker::new();
        #[cfg(any(windows, target_os = "macos"))]
        let tray = build_tray();

        let mut app = Self {
            db,
            db_dir,
            theme,
            theme_idx,
            minimize_to_tray,
            lang,
            games,
            cover_cache: CoverCache::new(),
            emblem_cache: EmblemCache::new(),
            tracker,
            active_sessions: HashMap::new(),
            running: HashSet::new(),
            #[cfg(any(windows, target_os = "macos"))]
            tray,
            show_flag,
            quitting: false,
            last_refresh: Instant::now(),
            bust_tex,
            column_tex,
            ai_key: ai_cfg.key,
            ai_model: ai_cfg.model,
            ai_url: ai_cfg.url,
            steamgriddb_key: sgdb_key,
            add_dialog: None,
            edit_dialog: None,
            stats_dialog: None,
            global_dialog: None,
            settings_open: false,
            toast_state: None,
            pending_resize: None,
            centered: false,
            update_rx: None,
            update_pending: false,
            update_status: String::new(),
            update_error: false,
            update_url: None,
            update_asset: None,
            update_installing: false,
            update_install_rx: None,
        };
        app
    }

    pub fn save_settings(&self) {
        let content = format!(
            "theme={}\nminimize_to_tray={}\nlang={}\nai_key={}\nai_model={}\nai_url={}\nsteamgriddb_key={}\n",
            self.theme_idx,
            if self.minimize_to_tray { 1 } else { 0 },
            self.lang.code(),
            self.ai_key.trim(),
            self.ai_model.trim(),
            self.ai_url.trim(),
            self.steamgriddb_key.trim()
        );
        let _ = std::fs::write(self.db_dir.join("velox.cfg"), content);
    }

    pub fn set_theme(&mut self, ctx: &Context, idx: usize) {
        let themes = Theme::all();
        let idx = idx.min(themes.len() - 1);
        if idx != self.theme_idx {
            self.theme_idx = idx;
            self.theme = themes[idx].clone();
            apply_style(ctx, &self.theme);
            self.save_settings();
            self.toast(ft("Theme: {}", &[self.theme.name.to_string()]), false);
        }
    }

    pub fn set_language(&mut self, lang: Lang) {
        if lang != self.lang {
            self.lang = lang;
            i18n::set_lang(lang);
            self.save_settings();
            // Rebuild the tray menu with the new language.
            #[cfg(any(windows, target_os = "macos"))]
            {
                if let Some(tray) = self.tray.take() {
                    drop(tray);
                }
                self.tray = build_tray();
            }
            self.update_status.clear();
            self.update_url = None;
            self.update_asset = None;
        }
    }

    pub fn toast(&mut self, text: String, error: bool) {
        self.toast_state = Some(Toast {
            text,
            error,
            at: Instant::now(),
        });
    }

    pub fn refresh_games(&mut self) {
        if let Ok(g) = self.db.get_all_games() {
            self.games = g;
        }
        let ids: HashSet<i64> = self.games.iter().map(|g| g.id).collect();
        self.cover_cache.retain(&ids);
        self.last_refresh = Instant::now();
    }

    pub fn end_all_sessions(&mut self) {
        let sessions: Vec<i64> = self.active_sessions.drain().map(|(_, v)| v).collect();
        for sid in sessions {
            let _ = self.db.end_session(sid);
        }
        self.running.clear();
    }

    pub fn shutdown(&mut self, ctx: &Context) {
        self.end_all_sessions();
        self.quitting = true;
        #[cfg(any(windows, target_os = "macos"))]
        if let Some(tray) = self.tray.take() {
            drop(tray);
        }
        ctx.send_viewport_cmd(ViewportCommand::Close);
    }

    /// True when this platform has a system tray icon.
    pub fn has_tray(&self) -> bool {
        #[cfg(any(windows, target_os = "macos"))]
        {
            self.tray.is_some()
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        {
            false
        }
    }

    pub fn check_for_update(&mut self, ctx: &Context) {
        if self.update_pending {
            return;
        }
        self.update_pending = true;
        self.update_error = false;
        self.update_url = None;
        self.update_asset = None;
        self.update_status = t("Checking update…").to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::update::check_latest());
        });
        self.update_rx = Some(rx);
        ctx.request_repaint();
    }

    fn poll_update(&mut self, ctx: &Context) {
        let Some(rx) = &self.update_rx else { return };
        match rx.try_recv() {
            Ok(Ok(info)) => {
                self.update_rx = None;
                self.update_pending = false;
                if info.newer {
                    self.update_status = ft("New version available: {} (you have {}).", &[info.latest.clone(), info.current.clone()]);
                    self.update_url = Some(info.url);
                    self.update_asset = match (info.asset_url, info.asset_name) {
                        (Some(u), Some(n)) => Some((u, n)),
                        _ => None,
                    };
                } else {
                    self.update_status = ft("Velox is up to date (version {}).", &[info.current.clone()]);
                }
            }
            Ok(Err(e)) => {
                self.update_rx = None;
                self.update_pending = false;
                self.update_status = ft("Update check failed: {}", &[e]);
                self.update_error = true;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.update_rx = None;
                self.update_pending = false;
            }
        }
    }

    pub fn start_update_install(&mut self, ctx: &Context) {
        if self.update_installing || self.update_pending {
            return;
        }
        let Some((url, name)) = self.update_asset.clone() else {
            self.update_status = t("No update file found for this platform in the latest release.").to_string();
            self.update_error = true;
            return;
        };
        self.update_installing = true;
        self.update_error = false;
        self.update_status = t("Installing update…").to_string();
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(crate::update::install_update(&url, &name));
        });
        self.update_install_rx = Some(rx);
        ctx.request_repaint();
    }

    fn poll_update_install(&mut self, ctx: &Context) {
        let Some(rx) = &self.update_install_rx else { return };
        match rx.try_recv() {
            Ok(Ok(())) => {
                self.update_install_rx = None;
                self.update_installing = false;
                self.update_status = t("Update installed. Velox is restarting…").to_string();
                self.shutdown(ctx);
            }
            Ok(Err(e)) => {
                self.update_install_rx = None;
                self.update_installing = false;
                self.update_status = ft("Update install failed: {}", &[e]);
                self.update_error = true;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(Duration::from_millis(150));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.update_install_rx = None;
                self.update_installing = false;
            }
        }
    }

    fn center_window(&mut self) {
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::Graphics::Gdi::{
                GetMonitorInfoW, MonitorFromWindow, MONITOR_DEFAULTTONEAREST, MONITORINFO,
            };
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                FindWindowW, GetWindowRect, SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
            };
            let title: Vec<u16> = "Velox Gaming Launcher\0".encode_utf16().collect();
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if hwnd.is_null() {
                return;
            }
            let mon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            if mon.is_null() {
                return;
            }
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(mon, &mut mi) == 0 {
                return;
            }
            let mut rect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
            if GetWindowRect(hwnd, &mut rect) == 0 {
                return;
            }
            let w = rect.right - rect.left;
            let h = rect.bottom - rect.top;
            let work = mi.rcWork;
            let x = work.left + (work.right - work.left - w) / 2;
            let y = work.top + (work.bottom - work.top - h) / 2;
            SetWindowPos(hwnd, std::ptr::null_mut(), x, y, 0, 0, SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE);
        }
    }

    pub fn restore_window(&mut self, ctx: &Context) {
        // On Windows, drive the window directly: this works for a window hidden in the
        // tray, reduced to the taskbar, or behind another window.
        #[cfg(windows)]
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                BringWindowToTop, FindWindowW, IsIconic, SetForegroundWindow, ShowWindow, SW_RESTORE,
                SW_SHOW,
            };
            let title: Vec<u16> = "Velox Gaming Launcher\0".encode_utf16().collect();
            let hwnd = FindWindowW(std::ptr::null(), title.as_ptr());
            if !hwnd.is_null() {
                if IsIconic(hwnd) != 0 {
                    ShowWindow(hwnd, SW_RESTORE);
                }
                ShowWindow(hwnd, SW_SHOW);
                BringWindowToTop(hwnd);
                SetForegroundWindow(hwnd);
            }
        }
        // Fallback / other platforms: egui viewport commands.
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.request_repaint();
        self.refresh_games();
    }

    fn poll_tray(&mut self, ctx: &Context) {
        #[cfg(any(windows, target_os = "macos"))]
        {
            for ev in TrayIconEvent::receiver().try_iter() {
                if let TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                } = ev
                {
                    self.restore_window(ctx);
                }
            }
            for ev in MenuEvent::receiver().try_iter() {
                match ev.id.0.as_str() {
                    "open" => self.restore_window(ctx),
                    "quit" => self.shutdown(ctx),
                    _ => {}
                }
            }
        }
        #[cfg(not(any(windows, target_os = "macos")))]
        let _ = ctx;
    }

    fn poll_tracker(&mut self) {
        let ended = self.tracker.poll_ended();
        if ended.is_empty() {
            return;
        }
        for (game_id, _pid) in ended {
            if let Some(sid) = self.active_sessions.remove(&game_id) {
                let _ = self.db.end_session(sid);
            }
            self.running.remove(&game_id);
            let name = self
                .games
                .iter()
                .find(|g| g.id == game_id)
                .map(|g| g.name.clone())
                .unwrap_or_default();
            self.toast(ft("Session ended: {}", &[name]), false);
        }
        self.refresh_games();
    }

    pub fn launch_game(&mut self, ctx: &Context, game_id: i64) {
        let Some(game) = self.games.iter().find(|g| g.id == game_id).cloned() else {
            return;
        };
        if self.running.contains(&game_id) {
            self.toast(t("This game is already running.").to_string(), false);
            return;
        }
        let session_id = match self.db.start_session(game_id) {
            Ok(id) => id,
            Err(e) => {
                self.toast(ft("Database error: {}", &[e.to_string()]), true);
                return;
            }
        };
        match self.tracker.launch_and_track(&game.exe_path, game_id) {
            Ok(_pid) => {
                self.active_sessions.insert(game_id, session_id);
                self.running.insert(game_id);
                self.toast(ft("Launching {}…", &[game.name.clone()]), false);
                // Step aside for the game: reduce Velox to the taskbar.
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
            Err(e) => {
                let _ = self.db.end_session(session_id);
                self.toast(ft("Failed: {}", &[e.replace('\n', " ")]), true);
            }
        }
        ctx.request_repaint();
    }

    pub fn open_add_dialog(&mut self) {
        self.add_dialog = Some(AddDialogState::new());
    }

    pub fn open_edit(&mut self, game_id: i64) {
        if let Ok(Some(g)) = self.db.get_game(game_id) {
            self.edit_dialog = Some(EditDialogState {
                game_id: g.id,
                orig_name: g.name.clone(),
                name: g.name,
                exe_path: g.exe_path,
                cover_path: g.cover_image_path.clone(),
                emblem: g.emblem,
                show_emblem_picker: false,
                use_real_icon: g.cover_image_path.as_ref().map(|p| p.contains("game_icons")).unwrap_or(false),
                show_icon_picker: false,
                icon_status: String::new(),
                icon_pending: false,
                icon_rx: None,
                icon_candidates: Vec::new(),
                icon_selected: None,
                confirm_delete: false,
                error: String::new(),
            });
        }
    }

    pub fn open_stats(&mut self, game_id: i64) {
        if let Ok(Some(g)) = self.db.get_game(game_id) {
            self.stats_dialog = Some(StatsState::load(&self.db, &g));
        }
    }

    pub fn open_global(&mut self) {
        self.global_dialog = Some(GlobalState::load(&self.db));
    }

    fn draw_resize_grip(&mut self, ctx: &Context) {
        let screen = ctx.screen_rect();
        let grip = Rect::from_min_size(
            Pos2::new(screen.right() - 16.0, screen.bottom() - 16.0),
            Vec2::splat(16.0),
        );
        egui::Area::new(Id::new("velox-resize"))
            .order(egui::Order::Foreground)
            .fixed_pos(grip.min)
            .show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::drag());
                let p = ui.painter();
                let c = self.theme.text_dim;
                p.line_segment(
                    [Pos2::new(rect.right() - 3.0, rect.bottom() - 9.0), Pos2::new(rect.right() - 9.0, rect.bottom() - 3.0)],
                    Stroke::new(1.4, c),
                );
                p.line_segment(
                    [Pos2::new(rect.right() - 3.0, rect.bottom() - 14.0), Pos2::new(rect.right() - 14.0, rect.bottom() - 3.0)],
                    Stroke::new(1.4, c),
                );
                if resp.hovered() || resp.dragged() {
                    ctx.set_cursor_icon(egui::CursorIcon::ResizeNwSe);
                }
                if resp.drag_started() {
                    self.pending_resize = Some(screen.size());
                }
                if resp.dragged() {
                    if let Some(pending) = &mut self.pending_resize {
                        *pending += resp.drag_delta();
                        let target = Vec2::new(pending.x.max(980.0), pending.y.max(520.0));
                        ctx.send_viewport_cmd(ViewportCommand::InnerSize(target));
                    }
                }
                if resp.drag_stopped() {
                    self.pending_resize = None;
                }
            });
    }

    fn show_toast(&mut self, ctx: &Context) {
        let Some(t) = &self.toast_state else { return; };
        if t.at.elapsed() > Duration::from_secs(4) {
            self.toast_state = None;
            return;
        }
        let th = self.theme.clone();
        let (fill, border, text_col) = if t.error {
            (mix(th.modal, th.danger, 0.25), th.danger, th.text)
        } else {
            (th.modal, th.accent, th.text)
        };
        egui::Area::new(Id::new("velox-toast"))
            .order(egui::Order::Foreground)
            .anchor(Align2::CENTER_BOTTOM, [0.0, -22.0])
            .interactable(false)
            .show(ctx, |ui| {
                egui::Frame::new()
                    .fill(fill)
                    .stroke(Stroke::new(1.5, border))
                    .corner_radius(cr(4))
                    .fill(fill)
                    .inner_margin(egui::Margin::symmetric(18, 10))
                    .show(ui, |ui| {
                        ui.label(egui::RichText::new(&t.text).font(f_semi(15.0)).color(text_col));
                    });
            });
    }
}

impl eframe::App for VeloxApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        self.theme.bg_bottom.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &Context, _frame: &mut eframe::Frame) {
        if !self.centered {
            self.center_window();
            self.centered = true;
        }
        if self.show_flag.swap(false, Ordering::SeqCst) {
            self.restore_window(ctx);
        }
        self.poll_tray(ctx);
        self.poll_update(ctx);
        self.poll_update_install(ctx);
        self.poll_tracker();

        if self.last_refresh.elapsed() > Duration::from_secs(10) {
            self.refresh_games();
        }

        if ctx.input(|i| i.viewport().close_requested()) {
            if self.quitting || !self.minimize_to_tray || !self.has_tray() {
                self.end_all_sessions();
            } else {
                ctx.send_viewport_cmd(ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
            }
        }

        // Marble backdrop painted first inside the panel, below every widget.
        let screen = ctx.screen_rect();
        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(self.theme.bg)
                    .inner_margin(egui::Margin::same(0)),
            )
            .show(ctx, |ui| {
                let p = ui.painter().clone();
                paint_glass_background(&p, screen, &self.theme);
                draw_title_bar(self, ui, ctx);
                self.draw_header(ui);
                draw_library(self, ui, ctx);
            });

        self.draw_resize_grip(ctx);

        if self.add_dialog.is_some() {
            self.show_add_dialog(ctx);
        }
        if self.edit_dialog.is_some() {
            self.show_edit_dialog(ctx);
        }
        if self.stats_dialog.is_some() {
            self.show_stats_dialog(ctx);
        }
        if self.global_dialog.is_some() {
            self.show_global_dialog(ctx);
        }
        if self.settings_open {
            self.show_settings_dialog(ctx);
        }

        self.show_toast(ctx);
        ctx.request_repaint_after(Duration::from_secs(1));
    }
}

impl VeloxApp {
    fn draw_header(&mut self, ui: &mut Ui) {
        let th = self.theme.clone();
        let avail_w = ui.available_width();
        let (rect, _) = ui.allocate_exact_size(Vec2::new(avail_w, 66.0), Sense::hover());
        let painter = ui.painter().clone();

        // Small column before the title.
        let mut tx = rect.left() + 22.0;
        let col_h = 44.0;
        let col_w = col_h * (2.0 / 3.0);
        if let Some(col) = &self.column_tex {
            let cr_col = Rect::from_min_size(
                Pos2::new(tx, rect.center().y - col_h / 2.0),
                Vec2::new(col_w, col_h),
            );
            painter.image(
                col.id(),
                cr_col,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            tx = cr_col.right() + 10.0;
        }
        let title = t("Game library");
        let title_g = painter.layout_no_wrap(title.to_string(), f_bold(25.0), th.text);
        let ty = rect.center().y - title_g.size().y / 2.0;
        let title_w = title_g.size().x;
        painter.galley(Pos2::new(tx, ty), title_g, th.text);

        // Count plaque
        let n = self.games.len();
        if n > 0 {
            let text = if n > 1 { ft("{} games", &[n.to_string()]) } else { ft("{} game", &[n.to_string()]) };
            let g = painter.layout_no_wrap(text, f_semi(13.5), th.text_dim);
            let pw = g.size().x + 20.0;
            let pr = Rect::from_min_size(
                Pos2::new(tx + title_w + 14.0, rect.center().y - 12.0),
                Vec2::new(pw, 24.0),
            );
            painter.rect_filled(pr.translate(Vec2::new(2.0, 2.0)), cr(3), glass(th.shadow, 45));
            painter.rect_filled(pr, cr(3), th.surface);
            painter.rect_stroke(pr, cr(3), Stroke::new(1.5, th.border), StrokeKind::Inside);
            painter.galley(pr.center() - g.size() / 2.0, g, th.text_dim);
        }

        // right buttons
        let right_rect = Rect::from_min_size(
            Pos2::new(rect.right() - 360.0, rect.center().y - 19.0),
            Vec2::new(336.0, 38.0),
        );
        let mut h_ui = ui.new_child(UiBuilder::new().max_rect(right_rect).layout(Layout::right_to_left(Align::Center)));
        h_ui.spacing_mut().item_spacing.x = 8.0;
        if icon_button(&mut h_ui, 38.0, Icon::Settings, &th, t("Settings"), false).clicked() {
            self.settings_open = true;
        }
        if icon_button(&mut h_ui, 38.0, Icon::Stats, &th, t("Global statistics"), false).clicked() {
            self.open_global();
        }
        if button(&mut h_ui, 132.0, 38.0, t("+  ADD"), Btn::Primary, &th).clicked() {
            self.open_add_dialog();
        }

        // Roman meander frieze at the bottom of the header.
        draw_meander(
            &painter,
            Rect::from_min_size(
                Pos2::new(rect.left() + 24.0, rect.bottom() - 15.0),
                Vec2::new(rect.width() - 48.0, 7.0),
            ),
            glass(th.border, 150),
        );
    }
}

pub fn now_date_parts() -> (i32, u32, u32) {
    let d = chrono::Local::now().naive_local().date();
    (d.year(), d.month(), d.day())
}

pub fn arc_str(s: &str) -> Arc<str> {
    Arc::from(s)
}
