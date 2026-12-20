use std::collections::HashMap;

use egui::{
    Align, Align2, Color32, Context, Layout, Pos2, Rect, Sense, Stroke, StrokeKind, TextureHandle, Ui, UiBuilder,
    Vec2, ViewportCommand,
};

use crate::app::{VeloxApp, CARD_H, CARD_W};
use crate::emblems::EmblemTex;
use crate::i18n::{ft, t};
use crate::models::*;
use crate::theme::*;
use crate::ui::widgets::*;

const COVER: f32 = 184.0;

#[derive(Clone, Copy, PartialEq)]
enum CardAction {
    None,
    Play,
    Stats,
    Edit,
}

pub fn draw_title_bar(app: &mut VeloxApp, ui: &mut Ui, ctx: &Context) {
    let th = app.theme.clone();
    let avail_w = ui.available_width();
    let (bar, bg_resp) = ui.allocate_exact_size(Vec2::new(avail_w, 54.0), Sense::click_and_drag());
    let painter = ui.painter().clone();

    // Clean marble title bar with an ink rule at the bottom.
    painter.rect_filled(bar, 0.0, th.surface);
    painter.rect_filled(
        Rect::from_min_size(Pos2::new(bar.left(), bar.bottom() - 2.0), Vec2::new(bar.width(), 2.0)),
        0.0,
        th.border,
    );

    let title_g = painter.layout_no_wrap("VELOX".to_string(), f_bold(25.0), th.text);
    let tx = bar.left() + 18.0;
    let ty = bar.center().y - title_g.size().y / 2.0 - 3.0;
    painter.galley(Pos2::new(tx, ty), title_g.clone(), th.text);
    painter.text(
        Pos2::new(tx + title_g.size().x + 10.0, bar.center().y + 6.0),
        Align2::LEFT_CENTER,
        t("GAME CHRONICLE"),
        f_semi(10.5),
        th.accent,
    );
    // Red rule under the wordmark.
    painter.line_segment(
        [Pos2::new(tx + 1.0, ty + title_g.size().y + 1.0), Pos2::new(tx + title_g.size().x - 2.0, ty + title_g.size().y + 1.0)],
        Stroke::new(2.0, th.accent),
    );

    let area_w = 160.0;
    let buttons_rect = Rect::from_min_size(
        Pos2::new(bar.right() - area_w - 10.0, bar.center().y - 16.0),
        Vec2::new(area_w, 32.0),
    );
    let mut b_ui = ui.new_child(UiBuilder::new().max_rect(buttons_rect).layout(Layout::left_to_right(Align::Center)));
    b_ui.spacing_mut().item_spacing.x = 6.0;

    let mut shutdown = false;
    let mut minimize = false;
    let mut maximize = false;
    let mut close = false;
    let maxed = ctx.input(|i| i.viewport().maximized.unwrap_or(false));

    if icon_button(&mut b_ui, 32.0, Icon::Power, &th, t("Quit Velox"), true).clicked() {
        shutdown = true;
    }
    b_ui.add_space(4.0);
    if icon_button(&mut b_ui, 32.0, Icon::Minimize, &th, t("Reduce"), false).clicked() {
        minimize = true;
    }
    if icon_button(
        &mut b_ui,
        32.0,
        if maxed { Icon::Restore } else { Icon::Maximize },
        &th,
        t("Maximize / Restore"),
        false,
    )
    .clicked()
    {
        maximize = true;
    }
    if icon_button(&mut b_ui, 32.0, Icon::Close, &th, t("Close to system tray"), false).clicked() {
        close = true;
    }

    if bg_resp.drag_started() {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
    if bg_resp.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maxed));
    }

    if shutdown {
        app.shutdown(ctx);
    }
    if minimize {
        ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
    }
    if maximize {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maxed));
    }
    if close {
        if app.minimize_to_tray && app.has_tray() {
            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
        } else {
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

pub fn draw_library(app: &mut VeloxApp, ui: &mut Ui, ctx: &Context) {
    // Load cover textures for the visible games (cached, 300x300 max).
    let mut textures: HashMap<i64, Option<TextureHandle>> = HashMap::new();
    for g in &app.games {
        let tex = app.cover_cache.texture(ctx, g.id, g.cover_image_path.as_deref());
        textures.insert(g.id, tex);
    }

    let theme = app.theme.clone();
    let mut play: Option<i64> = None;
    let mut stats: Option<i64> = None;
    let mut edit: Option<i64> = None;

    let dialog_open = app.add_dialog.is_some()
        || app.edit_dialog.is_some()
        || app.stats_dialog.is_some()
        || app.global_dialog.is_some()
        || app.settings_open;
    let mut content = |ui: &mut Ui| {
            let full_w = ui.available_width();
            let inner_w = (full_w - 48.0).max(120.0);
            let cols = (((inner_w + 16.0) / (CARD_W + 16.0)).floor() as usize).clamp(3, 8);

            if app.games.is_empty() {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(full_w, 400.0), Sense::hover());
                let painter = ui.painter().clone();
                let c = rect.center();
                painter.text(
                    Pos2::new(c.x, c.y + 112.0),
                    Align2::CENTER_CENTER,
                    t("No games added"),
                    f_bold(26.0),
                    theme.text,
                );
                painter.text(
                    Pos2::new(c.x, c.y + 148.0),
                    Align2::CENTER_CENTER,
                    t("Click “+ ADD” to start!"),
                    f_reg(17.0),
                    theme.text_dim,
                );
                return;
            }

            ui.add_space(18.0);
            let games = &app.games;
            for chunk in games.chunks(cols) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 16.0;
                    let total_w = chunk.len() as f32 * CARD_W + (chunk.len().saturating_sub(1)) as f32 * 16.0;
                    let pad = ((full_w - total_w) / 2.0).max(24.0);
                    ui.add_space(pad);
                    for game in chunk {
                        let tex = textures.get(&game.id).and_then(|t| t.as_ref());
                        let emblem_tex = if tex.is_none() {
                            app.emblem_cache.texture(ctx, game.emblem)
                        } else {
                            None
                        };
                        match draw_card(ui, game, tex, &theme, app.running.contains(&game.id), emblem_tex.as_ref()) {
                            CardAction::Play => play = Some(game.id),
                            CardAction::Stats => stats = Some(game.id),
                            CardAction::Edit => edit = Some(game.id),
                            CardAction::None => {}
                        }
                    }
                });
                ui.add_space(16.0);
            }
    };

    if dialog_open {
        content(ui);
    } else {
        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, content);
    }

    if let Some(id) = play {
        app.launch_game(ctx, id);
    }
    if let Some(id) = stats {
        app.open_stats(id);
    }
    if let Some(id) = edit {
        app.open_edit(id);
    }
}

fn draw_card(ui: &mut Ui, game: &Game, tex: Option<&TextureHandle>, th: &Theme, running: bool, emblem_tex: Option<&EmblemTex>) -> CardAction {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(CARD_W, CARD_H), Sense::hover());
    let hovered = ui.rect_contains_pointer(rect);
    let painter = ui.painter().clone();
    let fill = if hovered { th.surface_strong } else { th.surface };
    glass_panel(
        &painter,
        rect,
        4,
        fill,
        if hovered { th.accent } else { th.border },
        None,
        Some(th.shadow),
    );
    if hovered {
        painter.rect_stroke(rect, cr(4), Stroke::new(2.0, th.accent), StrokeKind::Inside);
    }

    let inner = rect.shrink2(Vec2::new(12.0, 10.0));
    let mut child = ui.new_child(UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Center)));
    child.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);

    // Game name
    let (name_rect, _) = child.allocate_exact_size(Vec2::new(inner.width(), 26.0), Sense::hover());
    child.painter().text(
        name_rect.center(),
        Align2::CENTER_CENTER,
        truncate_chars(&game.name, 22),
        f_bold(17.0),
        th.text,
    );

    // Cover
    let (cover_rect, _) = child.allocate_exact_size(Vec2::splat(COVER), Sense::hover());
    let cp = child.painter().clone();
    match tex {
        Some(t) => {
            cp.image(
                t.id(),
                cover_rect,
                Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            cp.rect_stroke(cover_rect, cr(2), Stroke::new(1.5, th.border), StrokeKind::Inside);
        }
        None => {
            crate::emblems::draw_emblem_cover(&cp, cover_rect, game.emblem, &initials(&game.name), th, emblem_tex);
        }
    }

    // Info row
    let (info_rect, _) = child.allocate_exact_size(Vec2::new(inner.width(), 20.0), Sense::hover());
    let ip = child.painter();
    ip.text(
        Pos2::new(info_rect.left() + 2.0, info_rect.center().y),
        Align2::LEFT_CENTER,
        ft("Playtime: {}", &[fmt_playtime(game.total_playtime_seconds)]),
        f_semi(13.0),
        th.text_dim,
    );
    ip.text(
        Pos2::new(info_rect.right() - 2.0, info_rect.center().y),
        Align2::RIGHT_CENTER,
        fmt_card_date(&game.last_played),
        f_reg(13.5),
        th.text_dim,
    );

    // Buttons row
    let (row_rect, _) = child.allocate_exact_size(Vec2::new(inner.width(), 32.0), Sense::hover());
    let mut row_ui = child.new_child(UiBuilder::new().max_rect(row_rect).layout(Layout::left_to_right(Align::Center)));
    row_ui.spacing_mut().item_spacing.x = 8.0;

    let mut action = CardAction::None;
    let play_w = inner.width() - 32.0 * 2.0 - 16.0;
    if play_button(&mut row_ui, play_w, 32.0, if running { t("RUNNING") } else { t("PLAY") }, running, th).clicked() {
        action = CardAction::Play;
    }
    if icon_button(&mut row_ui, 32.0, Icon::Stats, th, t("Statistics"), false).clicked() {
        action = CardAction::Stats;
    }
    if icon_button(&mut row_ui, 32.0, Icon::Settings, th, t("Settings / Edit"), false).clicked() {
        action = CardAction::Edit;
    }
    action
}

fn play_button(ui: &mut Ui, w: f32, h: f32, label: &str, running: bool, th: &Theme) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let base = if running {
        if th.is_light() { th.accent2 } else { th.accent }
    } else {
        th.accent
    };
    let fill = if pressed {
        mix(base, th.shadow, 0.2)
    } else if hovered {
        mix(base, Color32::WHITE, 0.16)
    } else {
        base
    };
    let text_col = if running {
        if th.is_light() { th.text } else { th.on_accent }
    } else {
        th.on_accent
    };
    let painter = ui.painter().clone();
    let shift = if pressed { 1.5 } else { 0.0 };
    let r = rect.translate(Vec2::new(shift, shift));
    let shadow_off = if hovered { 3.0 } else { 2.0 };
    painter.rect_filled(rect.translate(Vec2::new(shadow_off, shadow_off)), cr(4), glass(th.shadow, 55));
    painter.rect_filled(r, cr(4), fill);
    painter.rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
    let tri_center = Pos2::new(r.left() + 24.0, r.center().y);
    draw_icon(&painter, tri_center, 13.0, if running { Icon::Stats } else { Icon::Play }, text_col, 1.8);
    let galley = painter.layout_no_wrap(label.to_string(), f_bold(14.5), text_col);
    let tx = tri_center.x + 12.0 + (r.right() - tri_center.x - 14.0 - galley.size().x) / 2.0;
    let ty = r.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(tx.min(r.right() - galley.size().x - 6.0), ty), galley, text_col);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}
