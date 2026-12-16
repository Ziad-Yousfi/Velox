use egui::{Align, Align2, Color32, Context, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::{GlobalState, VeloxApp};
use crate::i18n::{ft, t};
use crate::models::*;
use crate::theme::*;
use crate::ui::stats_dialog::draw_bar_chart;
use crate::ui::widgets::*;

impl VeloxApp {
    pub fn show_global_dialog(&mut self, ctx: &Context) {
        let Some(mut st) = self.global_dialog.take() else { return; };
        let th = self.theme.clone();
        let close = modal_shell(
            ctx,
            "global-dialog",
            t("GLOBAL LIBRARY STATISTICS"),
            self.bust_tex.as_ref(),
            Vec2::new(960.0, 640.0),
            &th,
            |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                tab_bar(ui, &[t("Comparison by game"), t("Combined statistics")], &mut st.tab, &th);

                if st.tab == 0 {
                    section_title(ui, t("Orthogonal chart: playtime (hours) per game"), &th);
                    let hovered = draw_orthogonal(ui, &st.games, &th, 500.0);
                    if let Some(i) = hovered {
                        let g = &st.games[i];
                        let pct = if st.stats.total_playtime_seconds > 0 {
                            g.total_playtime_seconds as f64 / st.stats.total_playtime_seconds as f64 * 100.0
                        } else {
                            0.0
                        };
                        ui.label(
                            egui::RichText::new(ft(
                                "{}  —  {}  ({:.1}% of total time)",
                                &[g.name.clone(), fmt_playtime(g.total_playtime_seconds), format!("{:.1}", pct)],
                            ))
                            .font(f_semi(14.5))
                            .color(th.accent),
                        );
                    } else {
                        ui.label(
                            egui::RichText::new(t("Hover a bar to show a game's details."))
                                .font(f_reg(13.5))
                                .color(th.text_dim),
                        );
                    }
                } else {
                    egui::ScrollArea::vertical()
                        .id_salt("global-combined")
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 8.0;
                            let full = (ui.available_width() - 8.0).max(200.0);
                            let w3 = (full - 24.0) / 3.0;
                            let w2 = (full - 12.0) / 2.0;

                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                kpi_card(
                                    ui,
                                    w3,
                                    88.0,
                                    t("TOTAL TIME"),
                                    &fmt_playtime(st.stats.total_playtime_seconds),
                                    &ft("{} seconds in total", &[st.stats.total_playtime_seconds.to_string()]),
                                    &th,
                                );
                                kpi_card(
                                    ui,
                                    w3,
                                    88.0,
                                    t("LIBRARY"),
                                    &if st.stats.total_games > 1 {
                                        ft("{} games", &[st.stats.total_games.to_string()])
                                    } else {
                                        ft("{} game", &[st.stats.total_games.to_string()])
                                    },
                                    t("registered in Velox"),
                                    &th,
                                );
                                kpi_card(
                                    ui,
                                    w3,
                                    88.0,
                                    t("SESSIONS PLAYED"),
                                    &format!("{}", st.stats.total_sessions),
                                    t("recorded sessions"),
                                    &th,
                                );
                            });
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 12.0;
                                kpi_card(
                                    ui,
                                    w2,
                                    88.0,
                                    t("AVERAGE / SESSION"),
                                    &fmt_playtime_short(st.stats.avg_session_seconds),
                                    t("average length per session"),
                                    &th,
                                );
                                let top_name = st.stats.top_game.as_ref().map(|g| g.name.clone()).unwrap_or_else(|| t("None").to_string());
                                let top_sub = st
                                    .stats
                                    .top_game
                                    .as_ref()
                                    .map(|g| ft("{:.1}% of total time", &[format!("{:.1}", g.percentage)]))
                                    .unwrap_or_else(|| "-".to_string());
                                kpi_card(
                                    ui,
                                    full - w2 - 12.0,
                                    88.0,
                                    t("FAVOURITE GAME"),
                                    &truncate_chars(&top_name, 34),
                                    &top_sub,
                                    &th,
                                );
                            });

                            ui.add_space(4.0);
                            section_title(ui, t("Combined daily activity — last 30 days"), &th);
                            let daily = crate::db::fill_days(&st.daily_map, 30);
                            draw_bar_chart(ui, &daily, &th, 190.0);

                            ui.add_space(4.0);
                            section_title(ui, t("Breakdown of total playtime"), &th);
                            draw_breakdown(ui, &st, &th, full);
                            ui.add_space(6.0);
                        });
                }
            },
        );

        if !close {
            self.global_dialog = Some(st);
        }
    }
}

fn draw_breakdown(ui: &mut Ui, st: &GlobalState, th: &Theme, width: f32) {
    let total = st.stats.total_playtime_seconds;
    let rows = st.games.len().max(1);
    let height = 24.0 + rows as f32 * 28.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    glass_panel(p, rect, 14, th.surface_strong, th.border, Some(th.highlight), Some(th.shadow));

    if st.games.is_empty() {
        p.text(rect.center(), Align2::CENTER_CENTER, t("No game in the library"), f_reg(14.0), th.text_dim);
        return;
    }
    for (row, g) in st.games.iter().enumerate() {
        let y = rect.top() + 14.0 + row as f32 * 28.0;
        let secs = g.total_playtime_seconds;
        let frac = if total > 0 { secs as f32 / total as f32 } else { 0.0 };
        let pct = (frac * 100.0).round() as i64;
        let name_w = 190.0_f32.min(width * 0.3);
        p.text(
            Pos2::new(rect.left() + 14.0, y + 10.0),
            Align2::LEFT_CENTER,
            truncate_chars(&g.name, 24),
            f_bold(14.5),
            th.text,
        );
        // progress track
        let track_x = rect.left() + 22.0 + name_w;
        let track_w = (rect.right() - 130.0 - track_x).max(40.0);
        let track = Rect::from_min_size(Pos2::new(track_x, y + 6.0), Vec2::new(track_w, 8.0));
        p.rect_filled(track, cr(4), th.track);
        if frac > 0.0 {
            let fill = Rect::from_min_size(track.min, Vec2::new((track_w * frac.clamp(0.0, 1.0)).max(4.0), 8.0));
            p.rect_filled(fill, cr(4), th.accent);
        }
        p.text(
            Pos2::new(rect.right() - 14.0, y + 10.0),
            Align2::RIGHT_CENTER,
            format!("{}  ({}%)", fmt_playtime_short(secs), pct),
            f_semi(14.0),
            th.accent,
        );
    }
}

fn draw_orthogonal(ui: &mut Ui, games: &[Game], th: &Theme, height: f32) -> Option<usize> {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let p = ui.painter();
    glass_panel(p, rect, 14, th.bg, th.border_hl, Some(th.highlight), None);
    if games.is_empty() {
        p.text(rect.center(), Align2::CENTER_CENTER, t("No game in the library"), f_bold(18.0), th.text_dim);
        return None;
    }
    let ml = 66.0;
    let mr = 34.0;
    let mt = 42.0;
    let mb = 56.0;
    let left = rect.left() + ml;
    let right = rect.right() - mr;
    let top = rect.top() + mt;
    let bottom = rect.bottom() - mb;
    let cw = (right - left).max(10.0);
    let ch = (bottom - top).max(10.0);

    let max_h = games
        .iter()
        .map(|g| g.total_playtime_seconds as f64 / 3600.0)
        .fold(0.0_f64, f64::max);
    let (scale_max, step) = if max_h <= 1.0 {
        (1.0, 0.25)
    } else if max_h <= 5.0 {
        (5.0, 1.0)
    } else if max_h <= 10.0 {
        (10.0, 2.0)
    } else if max_h <= 25.0 {
        (25.0, 5.0)
    } else if max_h <= 50.0 {
        (50.0, 10.0)
    } else {
        let sm = ((max_h / 20.0).floor() + 1.0) * 20.0;
        (sm, sm / 5.0)
    };

    let ticks = (scale_max / step).round() as i32;
    for i in 0..=ticks {
        let val = i as f64 * step;
        let y = bottom - (val / scale_max) as f32 * ch;
        p.line_segment([Pos2::new(left, y), Pos2::new(right, y)], Stroke::new(1.0, alpha(th.border, 170)));
        let label = if step < 1.0 {
            format!("{:.2} h", val)
        } else if (step - step.round()).abs() < 0.001 {
            format!("{:.0} h", val)
        } else {
            format!("{:.1} h", val)
        };
        p.text(Pos2::new(left - 10.0, y), Align2::RIGHT_CENTER, label, f_reg(12.0), th.text_dim);
    }

    // Orthogonal axes
    let axis = Stroke::new(2.0, th.accent);
    p.line_segment([Pos2::new(left, top - 8.0), Pos2::new(left, bottom)], axis);
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(left, top - 20.0),
            Pos2::new(left - 5.0, top - 8.0),
            Pos2::new(left + 5.0, top - 8.0),
        ],
        th.accent,
        Stroke::NONE,
    ));
    p.text(Pos2::new(left + 10.0, top - 24.0), Align2::LEFT_CENTER, t("HOURS (h)"), f_bold(13.5), th.accent);
    p.line_segment([Pos2::new(left, bottom), Pos2::new(right + 10.0, bottom)], axis);
    p.add(egui::Shape::convex_polygon(
        vec![
            Pos2::new(right + 20.0, bottom),
            Pos2::new(right + 10.0, bottom - 5.0),
            Pos2::new(right + 10.0, bottom + 5.0),
        ],
        th.accent,
        Stroke::NONE,
    ));
    p.text(Pos2::new(right, bottom + 36.0), Align2::RIGHT_CENTER, t("GAMES"), f_bold(13.5), th.accent);

    let n = games.len() as f32;
    let slot = cw / n;
    let bar_w = (slot * 0.55).clamp(14.0, 64.0);
    let hover_idx: Option<usize> = resp
        .hover_pos()
        .filter(|pos| pos.x >= left && pos.x <= right && pos.y >= top - 8.0 && pos.y <= bottom + 24.0)
        .map(|pos| (((pos.x - left) / slot).floor() as isize).clamp(0, games.len() as isize - 1) as usize);

    for (i, g) in games.iter().enumerate() {
        let secs = g.total_playtime_seconds;
        let hours = secs as f64 / 3600.0;
        let cx = left + (i as f32 + 0.5) * slot;
        let h = ((hours / scale_max) * ch as f64) as f32;
        let hovered = hover_idx == Some(i);
        let bx = cx - bar_w / 2.0;
        if h > 3.0 {
            let by = bottom - h;
            let bar = Rect::from_min_max(Pos2::new(bx, by), Pos2::new(bx + bar_w, bottom));
            if hovered {
                gradient_rect(p, bar, mix(th.accent, Color32::WHITE, 0.3), th.accent2);
            } else {
                gradient_rect(p, bar, th.accent, th.accent2);
            }
        } else {
            p.rect_filled(
                Rect::from_min_max(Pos2::new(bx, bottom - 3.0), Pos2::new(bx + bar_w, bottom)),
                cr(1),
                th.border_hl,
            );
        }
        let value_label = if secs == 0 {
            "0h".to_string()
        } else {
            fmt_playtime_short(secs)
        };
        let vy = (bottom - h - 10.0).max(top + 6.0);
        p.text(
            Pos2::new(cx, vy),
            Align2::CENTER_CENTER,
            value_label,
            f_bold(13.0),
            if hovered { th.text } else { th.accent },
        );
        let max_chars = ((slot / 7.2) as usize).clamp(4, 18);
        p.text(
            Pos2::new(cx, bottom + 16.0),
            Align2::CENTER_CENTER,
            truncate_chars(&g.name, max_chars),
            f_semi(13.0),
            if hovered { th.text } else { th.text_dim },
        );
    }
    hover_idx
}
