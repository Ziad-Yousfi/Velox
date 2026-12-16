use chrono::{Datelike, Local, NaiveDate};
use egui::{Align, Align2, Color32, Context, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, Vec2};

use crate::app::StatsState;
use crate::i18n::{ft, t};
use crate::models::*;
use crate::theme::*;
use crate::ui::widgets::*;

impl crate::app::VeloxApp {
    pub fn show_stats_dialog(&mut self, ctx: &Context) {
        let Some(mut st) = self.stats_dialog.take() else { return; };
        let th = self.theme.clone();
        let db = &self.db;

        let close = modal_shell(
            ctx,
            "stats-dialog",
            &ft("STATISTICS — {}", &[st.game_name.clone()]),
            self.bust_tex.as_ref(),
            Vec2::new(900.0, 620.0),
            &th,
            |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                draw_summary(ui, &st, &th);
                tab_bar(ui, &[t("Daily playtime"), t("Calendar")], &mut st.tab, &th);

                if st.tab == 0 {
                    section_title(ui, t("Playtime per day — last 30 days"), &th);
                    let data = crate::db::fill_days(&st.daily_map, 30);
                    draw_bar_chart(ui, &data, &th, 420.0);
                    ui.label(
                        egui::RichText::new(t("Hover a bar to show a day's details."))
                            .font(f_reg(13.5))
                            .color(th.text_dim),
                    );
                } else {
                    let (ty, tm, _) = crate::app::now_date_parts();
                    ui.horizontal(|ui| {
                        if icon_button(ui, 32.0, Icon::ChevronLeft, &th, t("Previous month"), false).clicked() {
                            st.change_month(db, -1);
                        }
                        ui.label(
                            egui::RichText::new(format!("{} {}", month_name(st.month), st.year))
                                .font(f_bold(21.0))
                                .color(th.text),
                        );
                        if icon_button(ui, 32.0, Icon::ChevronRight, &th, t("Next month"), false).clicked() {
                            st.change_month(db, 1);
                        }
                        if st.year != ty || st.month as i32 != tm as i32 {
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if button(ui, 112.0, 30.0, t("Today"), Btn::Outline, &th).clicked() {
                                    st.year = ty;
                                    st.month = tm;
                                    st.reload_month(db);
                                }
                            });
                        }
                    });

                    let hovered = draw_calendar(ui, &mut st, db, &th);

                    let info = if let Some((day, secs)) = hovered {
                        format!(
                            "{} {} — {}",
                            day,
                            month_name(st.month),
                            fmt_playtime_short(secs)
                        )
                    } else if let Some(day) = st.selected_day {
                        format!(
                            "{} {} — {}",
                            day,
                            month_name(st.month),
                            fmt_playtime_short(*st.calendar.get(&day).unwrap_or(&0))
                        )
                    } else {
                        t("Click a day to show the session details.").to_string()
                    };
                    ui.label(egui::RichText::new(info).font(f_semi(14.5)).color(th.accent));

                    if let Some(day) = st.selected_day {
                        let date = format!("{:04}-{:02}-{:02}", st.year, st.month, day);
                        if st.day_sessions.is_empty() {
                            ui.label(
                                egui::RichText::new(ft(
                                    "No session recorded on {}.",
                                    &[fmt_day_label(&date)],
                                ))
                                .font(f_reg(14.0))
                                .color(th.text_dim),
                            );
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("day-sessions")
                                .max_height(74.0)
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    for s in &st.day_sessions {
                                        let start = parse_dt(&s.start_time).map(|d| fmt_time_hm(&d)).unwrap_or_default();
                                        let end = s
                                            .end_time
                                            .as_deref()
                                            .and_then(parse_dt)
                                            .map(|d| fmt_time_hm(&d))
                                            .unwrap_or_else(|| "…".to_string());
                                        let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 26.0), Sense::hover());
                                        let p = ui.painter();
                                        glass_panel(p, r, 8, th.surface_strong, th.border, None, None);
                                        p.text(
                                            Pos2::new(r.left() + 10.0, r.center().y),
                                            Align2::LEFT_CENTER,
                                            format!("{}  -  {}", start, end),
                                            f_semi(14.0),
                                            th.text,
                                        );
                                        p.text(
                                            Pos2::new(r.right() - 10.0, r.center().y),
                                            Align2::RIGHT_CENTER,
                                            fmt_duration(s.duration_seconds.unwrap_or(0)),
                                            f_bold(14.0),
                                            th.accent,
                                        );
                                    }
                                });
                        }
                    }
                }
            },
        );

        if !close {
            self.stats_dialog = Some(st);
        }
    }
}

fn draw_summary(ui: &mut Ui, st: &StatsState, th: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 46.0), Sense::hover());
    let p = ui.painter();
    glass_panel(p, rect, 12, th.surface_strong, th.border, Some(th.highlight), Some(th.shadow));
    let avg = if st.session_count > 0 { st.total_playtime / st.session_count } else { 0 };
    let month_total: i64 = st.calendar.values().sum();
    let items = [
        (t("TOTAL TIME"), fmt_playtime(st.total_playtime)),
        (t("SESSIONS"), st.session_count.to_string()),
        (t("AVERAGE / SESSION"), fmt_playtime_short(avg)),
        (t("THIS MONTH"), fmt_playtime_short(month_total)),
    ];
    for (i, (label, value)) in items.iter().enumerate() {
        let x = rect.left() + 18.0 + i as f32 * 210.0;
        p.text(Pos2::new(x, rect.top() + 8.0), Align2::LEFT_TOP, *label, f_semi(11.5), th.text_dim);
        p.text(Pos2::new(x, rect.top() + 22.0), Align2::LEFT_TOP, value.as_str(), f_bold(18.0), th.text);
    }
}

fn intensity(secs: i64) -> u8 {
    if secs <= 0 {
        0
    } else if secs < 900 {
        1
    } else if secs < 3600 {
        2
    } else if secs < 10800 {
        3
    } else {
        4
    }
}

/// Draws the month calendar heatmap. Returns the hovered (day, seconds).
fn draw_calendar(ui: &mut Ui, st: &mut StatsState, db: &crate::db::Database, th: &Theme) -> Option<(u32, i64)> {
    let width = ui.available_width();
    let pad = 4.0;
    let col_gap = 5.0;
    let hdr_h = 26.0;
    let cell_h = 42.0;
    let row_gap = 4.0;
    let cell_w = (width - pad * 2.0 - col_gap * 6.0) / 7.0;
    let total_h = hdr_h + 6.0 * cell_h + 5.0 * row_gap;
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, total_h), Sense::click());
    let painter = ui.painter();
    glass_panel(painter, rect, 14, th.bg, th.border_hl, Some(th.highlight), None);

    let day_names = [
        t("Wd Sun"), t("Wd Mon"), t("Wd Tue"), t("Wd Wed"), t("Wd Thu"), t("Wd Fri"), t("Wd Sat"),
    ];
    for (i, name) in day_names.iter().enumerate() {
        let x = rect.left() + pad + i as f32 * (cell_w + col_gap) + cell_w / 2.0;
        let col = if i == 0 || i == 6 { th.accent2 } else { th.text_dim };
        painter.text(Pos2::new(x, rect.top() + hdr_h / 2.0), Align2::CENTER_CENTER, *name, f_semi(13.0), col);
    }

    let first = NaiveDate::from_ymd_opt(st.year, st.month, 1)
        .map(|d| d.weekday().num_days_from_sunday() as usize)
        .unwrap_or(0);
    let dim = crate::db::days_in_month(st.year, st.month);
    let today = Local::now().naive_local().date();
    let hover_pos = resp.hover_pos();
    let clicked = resp.clicked();
    let mut hovered: Option<(u32, i64)> = None;
    let mut clicked_day: Option<u32> = None;

    for day in 1..=dim {
        let idx = first + (day as usize - 1);
        let col = (idx % 7) as f32;
        let row = (idx / 7) as f32;
        let cell = Rect::from_min_size(
            Pos2::new(
                rect.left() + pad + col * (cell_w + col_gap),
                rect.top() + hdr_h + row * (cell_h + row_gap),
            ),
            Vec2::new(cell_w, cell_h),
        );
        let secs = *st.calendar.get(&day).unwrap_or(&0);
        let level = intensity(secs);
        let selected = st.selected_day == Some(day);
        let is_today = today.year() == st.year && today.month() == st.month && today.day() == day;
        let hovered_cell = hover_pos.map(|p| cell.contains(p)).unwrap_or(false);
        if hovered_cell {
            hovered = Some((day, secs));
        }
        if clicked && hovered_cell {
            clicked_day = Some(day);
        }
        let fill = if selected {
            th.accent
        } else {
            match level {
                1 => mix(th.track, th.accent, 0.22),
                2 => mix(th.track, th.accent, 0.42),
                3 => mix(th.track, th.accent, 0.65),
                4 => mix(th.track, th.accent, 0.90),
                _ => th.track,
            }
        };
        painter.rect_filled(cell, cr(8), fill);
        if selected {
            painter.rect_stroke(cell, cr(8), Stroke::new(1.5, th.accent), StrokeKind::Inside);
        } else if hovered_cell {
            painter.rect_stroke(cell, cr(8), Stroke::new(1.5, th.accent), StrokeKind::Inside);
        } else if is_today {
            painter.rect_stroke(cell, cr(8), Stroke::new(1.6, th.accent2), StrokeKind::Inside);
        }
        let strong = selected || level >= 3;
        let num_col = if strong { th.on_accent } else { th.text_dim };
        painter.text(
            Pos2::new(cell.left() + 7.0, cell.top() + 5.0),
            Align2::LEFT_TOP,
            day.to_string(),
            f_bold(12.0),
            num_col,
        );
        if secs > 0 {
            let txt = if secs >= 3600 {
                format!("{}h{:02}", secs / 3600, (secs % 3600) / 60)
            } else if secs >= 60 {
                format!("{}m", secs / 60)
            } else {
                "<1m".to_string()
            };
            let tcol = if strong {
                th.on_accent
            } else if level >= 2 {
                th.text
            } else {
                th.accent
            };
            painter.text(
                Pos2::new(cell.left() + 7.0, cell.bottom() - 6.0),
                Align2::LEFT_BOTTOM,
                txt,
                f_bold(14.5),
                tcol,
            );
        }
    }

    if let Some(d) = clicked_day {
        st.select_day(db, d);
    }
    hovered
}

/// Vertical bar chart with hovered value tooltip (drawn as an in-chart label).
pub fn draw_bar_chart(ui: &mut Ui, data: &[(String, i64)], th: &Theme, height: f32) {
    let width = ui.available_width();
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    glass_panel(painter, rect, 14, th.bg, th.border_hl, Some(th.highlight), None);
    if data.is_empty() {
        return;
    }
    let has_data = data.iter().any(|(_, v)| *v > 0);
    if !has_data {
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            t("No session recorded in the last 30 days"),
            f_semi(16.0),
            th.text_dim,
        );
        return;
    }
    let left = rect.left() + 54.0;
    let right = rect.right() - 14.0;
    let top = rect.top() + 16.0;
    let bottom = rect.bottom() - 28.0;
    let cw = (right - left).max(10.0);
    let ch = (bottom - top).max(10.0);
    let max_val = data.iter().map(|(_, v)| *v).max().unwrap_or(0).max(60);

    for i in 1..=4 {
        let frac = i as f32 / 4.0;
        let y = top + ch * (1.0 - frac);
        painter.line_segment([Pos2::new(left, y), Pos2::new(right, y)], Stroke::new(1.0, alpha(th.border, 150)));
        let secs = max_val as f32 * frac;
        let label = if secs >= 3600.0 {
            format!("{:.1}h", secs / 3600.0)
        } else if secs >= 60.0 {
            format!("{}m", (secs / 60.0).round() as i64)
        } else {
            format!("{}s", secs.round() as i64)
        };
        painter.text(Pos2::new(left - 8.0, y), Align2::RIGHT_CENTER, label, f_reg(12.0), th.text_dim);
    }
    painter.line_segment([Pos2::new(left, top), Pos2::new(left, bottom)], Stroke::new(1.0, th.border_hl));
    painter.line_segment([Pos2::new(left, bottom), Pos2::new(right, bottom)], Stroke::new(1.0, th.border_hl));

    let n = data.len() as f32;
    let slot = cw / n;
    let bar_w = (slot * 0.56).max(2.0);
    let hover_idx: Option<usize> = resp
        .hover_pos()
        .filter(|p| p.x >= left && p.x <= right && p.y >= top && p.y <= bottom)
        .map(|p| (((p.x - left) / slot).floor() as isize).clamp(0, data.len() as isize - 1) as usize);

    for (i, (date, val)) in data.iter().enumerate() {
        let x = left + i as f32 * slot + (slot - bar_w) / 2.0;
        if *val > 0 {
            let h = ((*val as f32 / max_val as f32) * ch).max(2.0);
            let bar = Rect::from_min_max(Pos2::new(x, bottom - h), Pos2::new(x + bar_w, bottom));
            if hover_idx == Some(i) {
                gradient_rect(painter, bar, mix(th.accent, Color32::WHITE, 0.35), th.accent2);
            } else {
                gradient_rect(painter, bar, th.accent, mix(th.accent, th.accent2, 0.85));
            }
        }
        let step = (data.len() / 8).max(1);
        if (i % step == 0 || i == data.len() - 1) && date.len() >= 10 {
            let label = format!("{}/{}", &date[8..10], &date[5..7]);
            painter.text(Pos2::new(x + bar_w / 2.0, bottom + 14.0), Align2::CENTER_CENTER, label, f_reg(11.5), th.text_dim);
        }
    }

    if let Some(i) = hover_idx {
        let (date, val) = &data[i];
        let label = format!(
            "{} : {}",
            fmt_day_label(date),
            if *val > 0 { fmt_playtime(*val) } else { "0m".to_string() }
        );
        let g = painter.layout_no_wrap(label, f_semi(13.5), th.accent);
        let box_rect = Rect::from_min_size(Pos2::new(left + 6.0, top + 4.0), g.size() + Vec2::new(16.0, 8.0));
        painter.rect_filled(box_rect, cr(6), alpha(th.bg, 230));
        painter.rect_stroke(box_rect, cr(6), Stroke::new(1.0, th.border_hl), StrokeKind::Inside);
        painter.galley(box_rect.min + Vec2::new(8.0, 4.0), g, th.accent);
    }
}
