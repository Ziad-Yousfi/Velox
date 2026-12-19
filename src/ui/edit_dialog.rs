use egui::{Align, Align2, Color32, Context, Id, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2};

use crate::app::VeloxApp;
use crate::i18n::{ft, t};
use crate::emblems::{EmblemTex, EMBLEM_COUNT};
use crate::models::initials;
use crate::theme::*;
use crate::ui::widgets::*;

impl VeloxApp {
    pub fn show_edit_dialog(&mut self, ctx: &Context) {
        let Some(mut dlg) = self.edit_dialog.take() else { return; };
        let th = self.theme.clone();

        // Delete confirmation
        if dlg.confirm_delete {
            let mut confirm = false;
            let mut cancel = false;
            let closed = modal_shell(
                ctx,
                "edit-confirm",
                t("DELETE THIS GAME?"),
                None,
                Vec2::new(430.0, 200.0),
                &th,
                |ui| {
                    label_wrapped(
                        ui,
                        &ft(
                            "“{}” will be removed from the Velox library.\nYour game files will not be touched.",
                            &[dlg.name.clone()],
                        ),
                        f_reg(15.0),
                        th.text_dim,
                    );
                    ui.add_space(16.0);
                    ui.horizontal(|ui| {
                        if button(ui, 100.0, 34.0, t("Cancel"), Btn::Outline, &th).clicked() {
                            cancel = true;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if button(ui, 130.0, 34.0, t("Delete"), Btn::DangerSolid, &th).clicked() {
                                confirm = true;
                            }
                        });
                    });
                },
            );
            if confirm {
                if let Err(e) = self.db.delete_game(dlg.game_id) {
                    self.toast(ft("Delete error: {}", &[e.to_string()]), true);
                    self.edit_dialog = Some(dlg);
                    return;
                }
                if let Some(c) = &dlg.cover_path {
                    if c.contains("game_icons") {
                        let _ = std::fs::remove_file(c);
                    }
                }
                self.cover_cache.invalidate(dlg.game_id);
                self.refresh_games();
                self.toast(t("Game removed from the library.").to_string(), false);
                return;
            }
            if closed || cancel {
                dlg.confirm_delete = false;
            }
            // Keep the confirmation open until the user answers.
            self.edit_dialog = Some(dlg);
            return;
        }

        let mut preview = self.cover_cache.texture(ctx, dlg.game_id, dlg.cover_path.as_deref());
        // Poll a pending real-icon download.
        let rx_opt = dlg.icon_rx.take();
        if let Some(rx) = rx_opt {
            match rx.try_recv() {
                Ok(Ok(path)) => {
                    dlg.cover_path = Some(path);
                    preview = self.cover_cache.texture(ctx, dlg.game_id, dlg.cover_path.as_deref());
                    dlg.icon_status = t("Icon downloaded.").to_string();
                    dlg.icon_pending = false;
                }
                Ok(Err(e)) => {
                    dlg.icon_status = e;
                    dlg.icon_pending = false;
                    dlg.use_real_icon = false;
                    dlg.cover_path = None;
                    preview = None;
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => {
                    dlg.icon_rx = Some(rx);
                }
                Err(_) => {
                    dlg.icon_pending = false;
                }
            }
        }
        let emblem_tex = self.emblem_cache.texture(ctx, dlg.emblem);
        let emblem_thumbs: Vec<Option<EmblemTex>> = (0..EMBLEM_COUNT)
            .map(|i| self.emblem_cache.texture(ctx, i as i64))
            .collect();
        let mut clear_close = false;
        let mut save = false;

        let window_closed = modal_shell(
            ctx,
            "edit-dialog",
            t("GAME SETTINGS"),
            None,
            Vec2::new(520.0, 620.0),
            &th,
            |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                let w = ui.available_width();

                section_title(ui, t("Game name"), &th);
                text_input(
                    ui,
                    Id::new("edit-name"),
                    &mut dlg.name,
                    t("Enter the game name…"),
                    &th,
                    w,
                    dlg.error == "name",
                );

                ui.add_space(5.0);
                section_title(ui, t("Game executable (.exe, .lnk)"), &th);
                ui.horizontal(|ui| {
                    let bw = 114.0;
                    let iw = (ui.available_width() - bw - 8.0).max(100.0);
                    text_input(
                        ui,
                        Id::new("edit-exe"),
                        &mut dlg.exe_path,
                        t("Path to the executable…"),
                        &th,
                        iw,
                        dlg.error == "exe",
                    );
                    if button(ui, bw, 36.0, t("Browse…"), Btn::Outline, &th).clicked() {
                        let start = std::path::Path::new(dlg.exe_path.trim())
                            .parent()
                            .map(|p| p.to_path_buf());
                        let mut dialog = rfd::FileDialog::new()
                            .set_title(t("Select the game executable"))
                            .add_filter(t("Executables"), &["exe", "lnk", "bat", "cmd"]);
                        if let Some(dir) = start {
                            if dir.exists() {
                                dialog = dialog.set_directory(dir);
                            }
                        }
                        if let Some(path) = dialog.pick_file() {
                            dlg.exe_path = path.to_string_lossy().to_string();
                            ctx.request_repaint();
                        }
                    }
                });

                ui.add_space(6.0);
                section_title(ui, t("Cover image (1:1)"), &th);
                ui.horizontal(|ui| {
                    let size = 116.0;
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
                    let p = ui.painter();
                    match &preview {
                        Some(t) => {
                            p.image(
                                t.id(),
                                rect,
                                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                                Color32::WHITE,
                            );
                            p.rect_stroke(rect, cr(12), Stroke::new(1.0, th.highlight), StrokeKind::Inside);
                        }
                        None => crate::emblems::draw_emblem_cover(p, rect, dlg.emblem, &initials(&dlg.name), &th, emblem_tex.as_ref()),
                    }

                    ui.vertical(|ui| {
                        ui.add_space(4.0);
                        if button(ui, 170.0, 34.0, t("Change image…"), Btn::Outline, &th).clicked() {
                            if let Some(path) = rfd::FileDialog::new()
                                .set_title(t("Select a square image"))
                                .add_filter(t("Images"), &["png", "jpg", "jpeg", "webp", "bmp"])
                                .pick_file()
                            {
                                dlg.cover_path = Some(path.to_string_lossy().to_string());
                                ctx.request_repaint();
                            }
                        }
                        if button(ui, 170.0, 30.0, t("Reset picture"), Btn::Ghost, &th).clicked() {
                            dlg.cover_path = None;
                            ctx.request_repaint();
                        }
                        ui.label(
                            egui::RichText::new(t("PNG, JPG, WEBP, BMP\nSquare 1:1 recommended"))
                                .font(f_reg(12.5))
                                .color(th.text_dim),
                        );
                    });
                });

                ui.add_space(4.0);
                // Option: fetch the real game icon from the Internet.
                ui.horizontal(|ui| {
                    let mut on = dlg.use_real_icon;
                    let resp = toggle(ui, &mut on, &th);
                    if resp.clicked() {
                        if on {
                            dlg.use_real_icon = true;
                            // Download automatically with one click if no real icon yet.
                            if dlg.cover_path.as_ref().map(|p| !p.contains("game_icons")).unwrap_or(true) && !dlg.icon_pending {
                                dlg.icon_pending = true;
                                dlg.icon_status = t("Downloading icon…").to_string();
                                let (tx, rx) = std::sync::mpsc::channel();
                                let db_dir = self.db_dir.clone();
                                let gid = dlg.game_id;
                                let name = dlg.name.clone();
                                std::thread::spawn(move || {
                                    let _ = tx.send(fetch_real_game_icon(&db_dir, gid, &name));
                                });
                                dlg.icon_rx = Some(rx);
                            }
                        } else {
                            dlg.use_real_icon = false;
                            dlg.cover_path = None;
                            preview = None;
                            dlg.icon_status.clear();
                            dlg.icon_pending = false;
                            dlg.icon_rx = None;
                        }
                    }
                    ui.label(
                        egui::RichText::new(t("Use the real game icon from the Internet"))
                            .font(f_semi(13.5))
                            .color(th.text),
                    );
                    if dlg.icon_pending {
                        ui.label(egui::RichText::new(t("Downloading…")).font(f_reg(12.5)).color(th.text_dim));
                    }
                });
                if !dlg.icon_status.is_empty() {
                    ui.label(
                        egui::RichText::new(&dlg.icon_status)
                            .font(f_reg(12.5))
                            .color(if dlg.icon_status == t("Icon downloaded.") { th.accent } else { th.danger }),
                    );
                }

                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(ft("Roman emblem: {}", &[crate::emblems::emblem_name(dlg.emblem).to_string()]))
                            .font(f_semi(13.5))
                            .color(th.text),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, 92.0, 24.0, t("Random"), Btn::Outline, &th).clicked() {
                            dlg.emblem = crate::emblems::random_emblem();
                        }
                    });
                });
                crate::ui::widgets::emblem_picker(ui, &mut dlg.emblem, &th, &emblem_thumbs);

                if dlg.error == "empty" {
                    ui.label(
                        egui::RichText::new(t("The name and executable are required."))
                            .font(f_semi(13.5))
                            .color(th.danger),
                    );
                }

                ui.add_space(8.0);
                // Danger zone
                let (danger_rect, _) = ui.allocate_exact_size(Vec2::new(w, 58.0), Sense::hover());
                {
                    let p = ui.painter();
                    glass_panel(
                        p,
                        danger_rect,
                        12,
                        glass(th.danger, if th.dark { 30 } else { 28 }),
                        glass(th.danger, if th.dark { 130 } else { 150 }),
                        None,
                        None,
                    );
                    p.text(
                        Pos2::new(danger_rect.left() + 14.0, danger_rect.top() + 10.0),
                        Align2::LEFT_TOP,
                        t("Delete game"),
                        f_bold(16.0),
                        th.danger,
                    );
                    p.text(
                        Pos2::new(danger_rect.left() + 14.0, danger_rect.top() + 32.0),
                        Align2::LEFT_TOP,
                        t("Remove this game from the Velox library."),
                        f_reg(13.0),
                        th.text_dim,
                    );
                }
                let del_rect = Rect::from_min_size(
                    Pos2::new(danger_rect.right() - 14.0 - 112.0, danger_rect.center().y - 16.0),
                    Vec2::new(112.0, 32.0),
                );
                let mut del_ui = ui.new_child(UiBuilder::new().max_rect(del_rect));
                if button(&mut del_ui, 112.0, 32.0, t("Delete"), Btn::Danger, &th).clicked() {
                    dlg.confirm_delete = true;
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if button(ui, 100.0, 36.0, t("Cancel"), Btn::Outline, &th).clicked() {
                        clear_close = true;
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, 140.0, 36.0, t("Save"), Btn::Primary, &th).clicked() {
                            let name = dlg.name.trim().to_string();
                            let exe = dlg.exe_path.trim().trim_matches('"').to_string();
                            if name.is_empty() {
                                dlg.error = "name".to_string();
                            } else if exe.is_empty() {
                                dlg.error = "exe".to_string();
                            } else {
                                dlg.name = name;
                                dlg.exe_path = exe;
                                save = true;
                            }
                        }
                    });
                });
                });
            },
        );

        if save {
            let _ = self.db.update_game(
                dlg.game_id,
                dlg.name.trim(),
                dlg.cover_path.as_deref(),
                dlg.exe_path.trim(),
                dlg.emblem,
            );
            self.cover_cache.invalidate(dlg.game_id);
            self.refresh_games();
            self.toast(ft("“{}” updated.", &[dlg.name.trim().to_string()]), false);
            return;
        }
        if window_closed || clear_close {
            return;
        }
        self.edit_dialog = Some(dlg);
    }
}

fn url_encode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn fetch_real_game_icon(db_dir: &std::path::Path, game_id: i64, name: &str) -> Result<String, String> {
    let term = if name.trim().is_empty() { "game" } else { name.trim() };
    let url = format!(
        "https://store.steampowered.com/api/storesearch/?term={}&l=english&cc=US",
        url_encode(term)
    );
    let (status, body) = crate::ai::http_get(&url, "")?;
    if status != 200 {
        return Err(crate::i18n::ft("Icon search failed (HTTP {}).", &[status.to_string()]));
    }
    let v: serde_json::Value = serde_json::from_str(&body)
        .map_err(|_| crate::i18n::t("Invalid search response.").to_string())?;
    let img_url = v
        .get("items")
        .and_then(|i| i.as_array())
        .and_then(|a| a.first())
        .and_then(|i| i.get("tiny_image"))
        .and_then(|u| u.as_str())
        .ok_or_else(|| crate::i18n::t("No icon found for this game.").to_string())?;

    let bytes = crate::ai::http_get_bytes(img_url)?;
    let dir = db_dir.join("game_icons");
    std::fs::create_dir_all(&dir)
        .map_err(|e| crate::i18n::ft("Could not create the icon folder: {}", &[e.to_string()]))?;
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let path = dir.join(format!("game_{}_{}.png", game_id, ts));
    std::fs::write(&path, bytes)
        .map_err(|e| crate::i18n::ft("Could not save the icon: {}", &[e.to_string()]))?;
    Ok(path.to_string_lossy().to_string())
}
