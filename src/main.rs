#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ai;
mod app;
mod ar_tables;
mod i18n;
mod covers;
mod db;
mod models;
mod scan;
mod theme;
mod tracker;
mod ui;
mod update;

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

mod emblems;
mod emblem_bytes;

pub const ICON_PNG: &[u8] = include_bytes!("../assets/velox_icon.png");
pub const BUST_PNG: &[u8] = include_bytes!("../assets/roman/bust.png");
pub const COLUMN_PNG: &[u8] = include_bytes!("../assets/roman/column.png");
const INSTANCE_PORT: u16 = 49210;

fn main() -> eframe::Result<()> {
    // Single instance: try to bind the local port first. Binding is instant.
    // If the port is already taken, another Velox is running (maybe hidden in the tray):
    // ask it to show its window and exit.
    let show_flag = Arc::new(AtomicBool::new(false));
    match std::net::TcpListener::bind(("127.0.0.1", INSTANCE_PORT)) {
        Ok(listener) => {
            let flag = show_flag.clone();
            std::thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let mut buf = [0u8; 16];
                    let mut s = stream;
                    let _ = s.read(&mut buf);
                    flag.store(true, Ordering::SeqCst);
                }
            });
        }
        Err(_) => {
            if let Ok(mut stream) = std::net::TcpStream::connect(("127.0.0.1", INSTANCE_PORT)) {
                let _ = stream.write_all(b"show");
                let _ = stream.flush();
            }
            return Ok(());
        }
    }

    // Windows taskbar identity (grouping + icon)
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
        let id: Vec<u16> = "velox.gaming.launcher.2.0\0".encode_utf16().collect();
        let _ = SetCurrentProcessExplicitAppUserModelID(id.as_ptr());
    }

    let icon = (|| -> Option<egui::IconData> {
        let img = image::load_from_memory(ICON_PNG).ok()?.to_rgba8();
        let (w, h) = img.dimensions();
        Some(egui::IconData {
            rgba: img.into_raw(),
            width: w,
            height: h,
        })
    })();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("Velox Gaming Launcher")
        .with_app_id("velox.gaming.launcher.2.0")
        .with_inner_size([1180.0, 660.0])
        .with_min_inner_size([980.0, 540.0])
        .with_decorations(false)
        .with_resizable(true);
    if let Some(ic) = icon {
        viewport = viewport.with_icon(Arc::new(ic));
    }

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Velox Gaming Launcher",
        options,
        Box::new(move |cc| Ok(Box::new(app::VeloxApp::new(cc, show_flag)))),
    )
}
