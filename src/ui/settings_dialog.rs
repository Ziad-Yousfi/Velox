use egui::{Align, Align2, Context, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Vec2};

use crate::app::VeloxApp;
use crate::i18n::{ft, t, Lang};
use crate::theme::*;
use crate::ui::widgets::*;

impl VeloxApp {
    pub fn show_settings_dialog(&mut self, ctx: &Context) {
        let th = self.theme.clone();
        let themes = Theme::all();
        let mut clear_close = false;
        let mut pending_theme = self.theme_idx;
        let mut pending_lang = self.lang;
        let mut minimize = self.minimize_to_tray;
        let mut ai_key = self.ai_key.clone();
        let mut ai_model = self.ai_model.clone();
        let mut ai_url = self.ai_url.clone();
        let mut sgdb_key = self.steamgriddb_key.clone();
        let mut do_check_update = false;
        let mut do_install_update = false;
        let update_status = self.update_status.clone();
        let update_error = self.update_error;
        let update_url = self.update_url.clone();
        let update_pending = self.update_pending;
        let update_installing = self.update_installing;

        let window_closed = modal_shell(
            ctx,
            "settings-dialog",
            t("SETTINGS"),
            None,
            Vec2::new(620.0, 760.0),
            &th,
            |ui| {
                egui::ScrollArea::vertical().id_salt("settings-scroll").max_height(660.0).auto_shrink([false, false]).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 5.0;
                section_title(ui, t("Interface theme"), &th);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    for (i, theme) in themes.iter().enumerate() {
                        let selected = i == self.theme_idx;
                        let (rect, resp) = ui.allocate_exact_size(Vec2::new(176.0, 100.0), Sense::click());
                        let hovered = resp.hovered();
                        let p = ui.painter();
                        let outline = if selected {
                            theme.accent
                        } else if hovered {
                            th.accent
                        } else {
                            th.border_hl
                        };
                        glass_panel(p, rect, 16, theme.surface, outline, Some(theme.highlight), Some(theme.shadow));
                        if hovered || selected {
                            glass_glow(p, rect, 16, if selected { theme.accent } else { th.accent }, 0.6);
                            glass_panel(p, rect, 16, theme.surface_strong, outline, Some(theme.highlight), None);
                        }
                        // mini window preview
                        let preview = Rect::from_min_size(
                            Pos2::new(rect.left() + 12.0, rect.top() + 10.0),
                            Vec2::new(rect.width() - 24.0, 52.0),
                        );
                        p.rect_filled(preview, cr(8), theme.bg_bottom);
                        p.circle_filled(Pos2::new(preview.left() + 18.0, preview.top() + 10.0), 26.0, glass(theme.glow1, 110));
                        p.circle_filled(Pos2::new(preview.right() - 16.0, preview.bottom() - 4.0), 28.0, glass(theme.glow2, 110));
                        p.rect_filled(preview, cr(8), theme.surface);
                        p.rect_stroke(preview, cr(8), Stroke::new(1.0, theme.border_hl), StrokeKind::Inside);
                        p.rect_filled(Rect::from_min_size(Pos2::new(preview.left() + 8.0, preview.top() + 16.0), Vec2::new(30.0, 7.0)), cr(4), theme.accent);
                        p.rect_filled(Rect::from_min_size(Pos2::new(preview.left() + 8.0, preview.top() + 28.0), Vec2::new(48.0, 5.0)), cr(3), theme.accent2);
                        p.rect_filled(Rect::from_min_size(Pos2::new(preview.left() + 8.0, preview.top() + 38.0), Vec2::new(24.0, 5.0)), cr(3), theme.border_hl);
                        p.text(
                            Pos2::new(rect.left() + 12.0, rect.bottom() - 22.0),
                            Align2::LEFT_CENTER,
                            theme.name,
                            f_semi(14.5),
                            theme.text,
                        );
                        if selected {
                            p.circle_filled(Pos2::new(rect.right() - 14.0, rect.top() + 14.0), 9.0, theme.accent);
                            draw_icon(p, Pos2::new(rect.right() - 14.0, rect.top() + 14.0), 10.0, Icon::Check, theme.on_accent, 1.8);
                        }
                        if resp.clicked() {
                            pending_theme = i;
                        }
                    }
                });

                ui.add_space(2.0);
                // Language row
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t("Language")).font(f_semi(15.0)).color(th.text_dim));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.spacing_mut().item_spacing.x = 8.0;
                        for lang in Lang::ALL.into_iter().rev() {
                            let selected = lang == self.lang;
                            let kind = if selected { Btn::Primary } else { Btn::Outline };
                            if button(ui, 104.0, 30.0, lang.native_name(), kind, &th).clicked() {
                                pending_lang = lang;
                            }
                        }
                    });
                });

                ui.add_space(4.0);
                // Toggle row (only on platforms with a system tray icon)
                #[cfg(not(any(windows, target_os = "macos")))]
                let _ = &mut minimize;
                #[cfg(any(windows, target_os = "macos"))]
                {
                let (row, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 54.0), Sense::hover());
                {
                    let p = ui.painter();
                    glass_panel(p, row, 12, th.surface_strong, th.border, Some(th.highlight), Some(th.shadow));
                    p.text(
                        Pos2::new(row.left() + 16.0, row.top() + 10.0),
                        Align2::LEFT_TOP,
                        t("Close to system tray"),
                        f_semi(16.0),
                        th.text,
                    );
                    p.text(
                        Pos2::new(row.left() + 16.0, row.top() + 30.0),
                        Align2::LEFT_TOP,
                        t("The cross hides Velox in the notification area."),
                        f_reg(13.0),
                        th.text_dim,
                    );
                }
                let toggle_rect = Rect::from_min_size(Pos2::new(row.right() - 14.0 - 44.0, row.center().y - 12.0), Vec2::new(44.0, 24.0));
                let mut toggle_ui = ui.new_child(egui::UiBuilder::new().max_rect(toggle_rect));
                toggle(&mut toggle_ui, &mut minimize, &th);
                }

                ui.add_space(4.0);
                section_title(ui, t("AI assistant — launcher search (API key)"), &th);
                ui.label(
                    egui::RichText::new(t("Works with OpenAI, OpenRouter, Groq, Mistral, DeepSeek… The key is stored in velox.cfg."))
                        .font(f_reg(12.5))
                        .color(th.text_dim),
                );
                let iw = ui.available_width();
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new(t("API key")).font(f_semi(13.5)).color(th.text_dim));
                });
                text_input(ui, egui::Id::new("settings-ai-key"), &mut ai_key, "sk-…", &th, iw, false);
                ui.horizontal(|ui| {
                    let half = (iw - 10.0) / 2.0;
                    ui.vertical(|ui| {
                        ui.set_width(half);
                        ui.label(egui::RichText::new(t("Model")).font(f_semi(13.5)).color(th.text_dim));
                        text_input(
                            ui,
                            egui::Id::new("settings-ai-model"),
                            &mut ai_model,
                            crate::ai::DEFAULT_AI_MODEL,
                            &th,
                            half,
                            false,
                        );
                    });
                    ui.add_space(10.0);
                    ui.vertical(|ui| {
                        ui.set_width(half);
                        ui.label(egui::RichText::new(t("API URL (chat completions)")).font(f_semi(13.5)).color(th.text_dim));
                        text_input(
                            ui,
                            egui::Id::new("settings-ai-url"),
                            &mut ai_url,
                            crate::ai::DEFAULT_AI_URL,
                            &th,
                            half,
                            false,
                        );
                    });
                });

                ui.add_space(2.0);
                section_title(ui, t("SteamGridDB (square icons)"), &th);
                ui.label(
                    egui::RichText::new(t("Optional API key. Used to fetch 1:1 icons from SteamGridDB."))
                        .font(f_reg(12.5))
                        .color(th.text_dim),
                );
                text_input(ui, egui::Id::new("settings-sgdb-key"), &mut sgdb_key, "API key…", &th, iw, false);

                ui.add_space(2.0);
                // Update row: version label + check button + status.
                ui.horizontal(|ui| {
                    ui.label(
                        egui::RichText::new(ft(
                            "Velox {} — Rust + egui — light, fast, no ads.",
                            &[crate::update::CURRENT_VERSION.to_string()],
                        ))
                        .font(f_reg(13.5))
                        .color(th.text_dim),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        let label = if update_pending { t("Checking…") } else { t("Check for updates") };
                        if button(ui, 190.0, 30.0, label, Btn::Outline, &th).clicked() && !update_pending {
                            do_check_update = true;
                        }
                        if update_url.is_some() {
                            if button(ui, 96.0, 30.0, t("Open"), Btn::Outline, &th).clicked() {
                                if let Some(u) = &update_url {
                                    crate::ai::open_url(u);
                                }
                            }
                            if !update_installing && !update_pending {
                                if button(ui, 170.0, 30.0, t("Install update"), Btn::Primary, &th).clicked() {
                                    do_install_update = true;
                                }
                            }
                        }
                    });
                });
                if !update_status.is_empty() {
                    let col = if update_error { th.danger } else if update_url.is_some() { th.accent } else { th.text_dim };
                    ui.label(
                        egui::RichText::new(&update_status)
                            .font(if update_url.is_some() { f_semi(13.5) } else { f_reg(13.0) })
                            .color(col),
                    );
                }

                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if button(ui, 120.0, 36.0, t("Close"), Btn::Primary, &th).clicked() {
                            clear_close = true;
                        }
                    });
                });
                });
            },
        );

        if minimize != self.minimize_to_tray {
            self.minimize_to_tray = minimize;
            self.save_settings();
        }
        if ai_key.trim() != self.ai_key.trim()
            || ai_model.trim() != self.ai_model.trim()
            || ai_url.trim() != self.ai_url.trim()
            || sgdb_key.trim() != self.steamgriddb_key.trim()
        {
            self.ai_key = ai_key.trim().to_string();
            self.ai_model = ai_model.trim().to_string();
            self.ai_url = ai_url.trim().to_string();
            self.steamgriddb_key = sgdb_key.trim().to_string();
            self.save_settings();
        }
        self.set_theme(ctx, pending_theme);
        self.set_language(pending_lang);
        if do_check_update {
            self.check_for_update(ctx);
        }
        if do_install_update {
            self.start_update_install(ctx);
        }
        if window_closed || clear_close {
            self.settings_open = false;
        }
    }
}
