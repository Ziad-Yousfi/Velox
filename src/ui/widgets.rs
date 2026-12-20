use std::f32::consts::PI;

use egui::{
    Align, Align2, Color32, Context, CursorIcon, Id, Layout, Margin, Pos2, Rect, Response, RichText,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2,
};

use crate::emblems::EmblemTex;
use crate::theme::*;

#[derive(Clone, Copy)]
pub enum Icon {
    Play,
    Stats,
    Settings,
    Minimize,
    Maximize,
    Restore,
    Close,
    Power,
    Plus,
    Trash,
    ChevronLeft,
    ChevronRight,
    Check,
    Refresh,
    Folder,
}

pub fn draw_icon(painter: &egui::Painter, center: Pos2, size: f32, icon: Icon, color: Color32, sw: f32) {
    let s = size;
    let stroke = Stroke::new(sw, color);
    match icon {
        Icon::Play => {
            let pts = vec![
                Pos2::new(center.x - s * 0.30, center.y - s * 0.42),
                Pos2::new(center.x + s * 0.44, center.y),
                Pos2::new(center.x - s * 0.30, center.y + s * 0.42),
            ];
            painter.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
        }
        Icon::Stats => {
            let bw = s * 0.20;
            let gap = s * 0.12;
            let total = bw * 3.0 + gap * 2.0;
            let x0 = center.x - total / 2.0;
            let base = center.y + s * 0.42;
            let heights = [s * 0.42, s * 0.64, s * 0.86];
            for (i, h) in heights.iter().enumerate() {
                let x = x0 + i as f32 * (bw + gap);
                painter.rect_filled(
                    Rect::from_min_max(Pos2::new(x, base - h), Pos2::new(x + bw, base)),
                    cr(2),
                    color,
                );
            }
        }
        Icon::Settings => {
            painter.circle_stroke(center, s * 0.27, Stroke::new(sw, color));
            painter.circle_stroke(center, s * 0.10, Stroke::new(sw, color));
            for i in 0..8 {
                let a = i as f32 * PI / 4.0;
                let d = Vec2::new(a.cos(), a.sin());
                painter.line_segment([center + d * s * 0.30, center + d * s * 0.45], Stroke::new(sw + 0.4, color));
            }
        }
        Icon::Minimize => {
            painter.line_segment(
                [Pos2::new(center.x - s * 0.4, center.y), Pos2::new(center.x + s * 0.4, center.y)],
                stroke,
            );
        }
        Icon::Maximize => {
            let r = Rect::from_center_size(center, Vec2::new(s * 0.66, s * 0.66));
            draw_rect_outline(painter, r, color, sw);
        }
        Icon::Restore => {
            let front = Rect::from_min_max(
                Pos2::new(center.x - s * 0.38, center.y - s * 0.16),
                Pos2::new(center.x + s * 0.22, center.y + s * 0.42),
            );
            draw_rect_outline(painter, front, color, sw);
            let back = Rect::from_min_max(
                Pos2::new(center.x - s * 0.14, center.y - s * 0.42),
                Pos2::new(center.x + s * 0.42, center.y + s * 0.16),
            );
            painter.line_segment([back.left_top(), back.right_top()], stroke);
            painter.line_segment([back.right_top(), back.right_bottom()], stroke);
            painter.line_segment([back.left_bottom(), back.right_bottom()], stroke);
        }
        Icon::Close => {
            let d = s * 0.34;
            painter.line_segment([center + Vec2::new(-d, -d), center + Vec2::new(d, d)], stroke);
            painter.line_segment([center + Vec2::new(d, -d), center + Vec2::new(-d, d)], stroke);
        }
        Icon::Power => {
            let c = Pos2::new(center.x, center.y + s * 0.07);
            let r = s * 0.36;
            let start = -PI / 2.0 + 0.65;
            let end = 3.0 * PI / 2.0 - 0.65;
            let mut pts = Vec::new();
            let n = 24;
            for i in 0..=n {
                let a = start + (end - start) * i as f32 / n as f32;
                pts.push(Pos2::new(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            painter.add(egui::Shape::line(pts, Stroke::new(sw, color)));
            painter.line_segment(
                [
                    Pos2::new(center.x, center.y - s * 0.44),
                    Pos2::new(center.x, center.y - s * 0.02),
                ],
                Stroke::new(sw, color),
            );
        }
        Icon::Plus => {
            let d = s * 0.32;
            painter.line_segment([center + Vec2::new(-d, 0.0), center + Vec2::new(d, 0.0)], Stroke::new(sw, color));
            painter.line_segment([center + Vec2::new(0.0, -d), center + Vec2::new(0.0, d)], Stroke::new(sw, color));
        }
        Icon::Trash => {
            let top = center.y - s * 0.32;
            painter.line_segment(
                [Pos2::new(center.x - s * 0.42, top), Pos2::new(center.x + s * 0.42, top)],
                stroke,
            );
            painter.line_segment(
                [
                    Pos2::new(center.x - s * 0.14, top - s * 0.12),
                    Pos2::new(center.x + s * 0.14, top - s * 0.12),
                ],
                stroke,
            );
            let body = Rect::from_min_max(
                Pos2::new(center.x - s * 0.30, top + s * 0.08),
                Pos2::new(center.x + s * 0.30, center.y + s * 0.44),
            );
            draw_rect_outline(painter, body, color, sw);
            painter.line_segment(
                [Pos2::new(center.x - s * 0.10, top + s * 0.22), Pos2::new(center.x - s * 0.10, center.y + s * 0.30)],
                Stroke::new(sw * 0.8, color),
            );
            painter.line_segment(
                [Pos2::new(center.x + s * 0.10, top + s * 0.22), Pos2::new(center.x + s * 0.10, center.y + s * 0.30)],
                Stroke::new(sw * 0.8, color),
            );
        }
        Icon::ChevronLeft => {
            painter.line_segment([center + Vec2::new(s * 0.12, -s * 0.32), center + Vec2::new(-s * 0.18, 0.0)], stroke);
            painter.line_segment([center + Vec2::new(-s * 0.18, 0.0), center + Vec2::new(s * 0.12, s * 0.32)], stroke);
        }
        Icon::ChevronRight => {
            painter.line_segment([center + Vec2::new(-s * 0.12, -s * 0.32), center + Vec2::new(s * 0.18, 0.0)], stroke);
            painter.line_segment([center + Vec2::new(s * 0.18, 0.0), center + Vec2::new(-s * 0.12, s * 0.32)], stroke);
        }
        Icon::Check => {
            painter.line_segment([center + Vec2::new(-s * 0.34, 0.0), center + Vec2::new(-s * 0.08, s * 0.28)], Stroke::new(sw, color));
            painter.line_segment([center + Vec2::new(-s * 0.08, s * 0.28), center + Vec2::new(s * 0.38, -s * 0.30)], Stroke::new(sw, color));
        }
        Icon::Refresh => {
            let r = s * 0.34;
            let start = -PI / 2.0 + 0.5;
            let end = 3.0 * PI / 2.0 - 0.9;
            let mut pts = Vec::new();
            let n = 20;
            for i in 0..=n {
                let a = start + (end - start) * i as f32 / n as f32;
                pts.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
            }
            painter.add(egui::Shape::line(pts, stroke));
            let tip = Pos2::new(center.x + r * end.cos(), center.y + r * end.sin());
            painter.add(egui::Shape::convex_polygon(
                vec![
                    tip + Vec2::new(s * 0.2, -s * 0.02),
                    tip + Vec2::new(-s * 0.02, -s * 0.2),
                    tip + Vec2::new(-s * 0.02, s * 0.14),
                ],
                color,
                Stroke::NONE,
            ));
        }
        Icon::Folder => {
            let r = Rect::from_center_size(center, Vec2::new(s * 0.86, s * 0.62));
            let pts = vec![
                r.left_top(),
                Pos2::new(r.left() + s * 0.30, r.top()),
                Pos2::new(r.left() + s * 0.38, r.top() + s * 0.10),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
            ];
            painter.add(egui::Shape::closed_line(pts, Stroke::new(sw, color)));
        }
    }
}

fn draw_rect_outline(painter: &egui::Painter, r: Rect, color: Color32, sw: f32) {
    let st = Stroke::new(sw, color);
    painter.line_segment([r.left_top(), r.right_top()], st);
    painter.line_segment([r.right_top(), r.right_bottom()], st);
    painter.line_segment([r.right_bottom(), r.left_bottom()], st);
    painter.line_segment([r.left_bottom(), r.left_top()], st);
}

// ───────────────────────────── Buttons ─────────────────────────────

#[derive(Clone, Copy, PartialEq)]
pub enum Btn {
    Primary,
    Outline,
    Ghost,
    Danger,
    DangerSolid,
}

pub fn button(ui: &mut Ui, w: f32, h: f32, label: &str, kind: Btn, th: &Theme) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, h), Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let painter = ui.painter().clone();
    let shift = if pressed { 1.5 } else { 0.0 };
    let r = rect.translate(Vec2::new(shift, shift));

    match kind {
        Btn::Primary => {
            let base = th.accent_gradient();
            let fill = if pressed {
                mix(base, th.shadow, 0.16)
            } else if hovered {
                mix(base, Color32::WHITE, 0.14)
            } else {
                base
            };
            let shadow_off = if hovered { 4.0 } else { 3.0 };
            painter.rect_filled(rect.translate(Vec2::new(shadow_off, shadow_off)), cr(4), glass(th.shadow, 55));
            painter.rect_filled(r, cr(4), fill);
            painter.rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
            painter.text(r.center(), Align2::CENTER_CENTER, label, f_bold(15.0), th.on_accent);
        }
        Btn::Outline => {
            painter.rect_filled(rect.translate(Vec2::new(2.0, 2.0)), cr(4), glass(th.shadow, if hovered { 70 } else { 42 }));
            let (fill, fg) = if hovered { (th.text, th.surface) } else { (th.surface, th.text) };
            painter.rect_filled(r, cr(4), fill);
            painter.rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
            painter.text(r.center(), Align2::CENTER_CENTER, label, f_semi(15.0), fg);
        }
        Btn::Ghost => {
            if hovered {
                painter.rect_filled(rect, cr(4), glass(th.border, 16));
                painter.rect_stroke(rect, cr(4), Stroke::new(1.0, th.border), StrokeKind::Inside);
            }
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                label,
                f_semi(15.0),
                if hovered { th.text } else { th.text_dim },
            );
        }
        Btn::Danger => {
            painter.rect_filled(rect.translate(Vec2::new(2.0, 2.0)), cr(4), glass(th.danger, if hovered { 80 } else { 42 }));
            let (fill, fg) = if hovered { (th.danger, th.on_accent) } else { (th.surface, th.danger) };
            painter.rect_filled(r, cr(4), fill);
            painter.rect_stroke(r, cr(4), Stroke::new(1.5, th.danger), StrokeKind::Inside);
            painter.text(r.center(), Align2::CENTER_CENTER, label, f_semi(15.0), fg);
        }
        Btn::DangerSolid => {
            painter.rect_filled(rect.translate(Vec2::new(3.0, 3.0)), cr(4), glass(th.shadow, 55));
            let fill = if hovered { mix(th.danger, Color32::WHITE, 0.14) } else { th.danger };
            painter.rect_filled(r, cr(4), fill);
            painter.rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
            painter.text(r.center(), Align2::CENTER_CENTER, label, f_bold(15.0), th.on_accent);
        }
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn primary_button(ui: &mut Ui, w: f32, h: f32, label: &str, th: &Theme) -> Response {
    button(ui, w, h, label, Btn::Primary, th)
}

pub fn outline_button(ui: &mut Ui, w: f32, h: f32, label: &str, th: &Theme) -> Response {
    button(ui, w, h, label, Btn::Outline, th)
}

pub fn icon_button(ui: &mut Ui, size: f32, icon: Icon, th: &Theme, tooltip: &str, danger: bool) -> Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(size), Sense::click());
    let hovered = resp.hovered();
    let pressed = resp.is_pointer_button_down_on();
    let painter = ui.painter().clone();
    let r = if pressed { rect.translate(Vec2::new(1.0, 1.0)) } else { rect };
    let icon_size = match icon {
        Icon::Stats => size * 0.62,
        Icon::Play => size * 0.6,
        _ => size * 0.55,
    };
    if danger {
        let (fill, border, col) = if hovered || pressed {
            (th.danger, th.border, th.on_accent)
        } else {
            (th.surface, th.danger, th.danger)
        };
        painter.rect_filled(r, cr(4), fill);
        painter.rect_stroke(r, cr(4), Stroke::new(1.5, border), StrokeKind::Inside);
        draw_icon(&painter, r.center(), icon_size, icon, col, 1.9);
    } else {
        let (fill, col) = if hovered {
            (th.text, th.surface)
        } else {
            (th.surface, th.text)
        };
        painter.rect_filled(r, cr(4), fill);
        painter.rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
        draw_icon(&painter, r.center(), icon_size, icon, col, 1.9);
    }
    resp.on_hover_text(tooltip).on_hover_cursor(CursorIcon::PointingHand)
}

// ───────────────────────────── Inputs ─────────────────────────────

pub fn text_input(
    ui: &mut Ui,
    id: Id,
    value: &mut String,
    hint: &str,
    th: &Theme,
    width: f32,
    error: bool,
) -> Response {
    let focused = ui.memory(|m| m.has_focus(id));
    let border = if error {
        th.danger
    } else if focused {
        th.accent
    } else {
        th.border_hl
    };
    let frame = egui::Frame::new()
        .fill(th.input_bg)
        .stroke(Stroke::new(if focused { 2.0 } else { 1.5 }, border))
        .corner_radius(cr(4))
        .inner_margin(Margin::symmetric(11, 8));
    let inner_w = (width - 24.0).max(40.0);
    frame
        .show(ui, |ui| {
            ui.add_sized(
                [inner_w, 22.0],
                egui::TextEdit::singleline(value)
                    .id(id)
                    .hint_text(RichText::new(hint).color(th.text_dim).font(f_reg(15.0)))
                    .frame(false)
                    .text_color(th.text)
                    .font(f_semi(15.0)),
            )
        })
        .inner
}

pub fn checkbox(ui: &mut Ui, checked: &mut bool, th: &Theme) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    if resp.clicked() {
        *checked = !*checked;
        resp.mark_changed();
    }
    let hovered = resp.hovered();
    let painter = ui.painter();
    let bg = if *checked { th.accent } else { th.surface };
    painter.rect_filled(rect, cr(3), bg);
    let border = if *checked || hovered { th.accent } else { th.border };
    painter.rect_stroke(rect, cr(3), Stroke::new(1.6, border), StrokeKind::Inside);
    if *checked {
        draw_icon(painter, rect.center(), 13.0, Icon::Check, th.on_accent, 2.2);
    }
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn toggle(ui: &mut Ui, on: &mut bool, th: &Theme) -> Response {
    let (rect, mut resp) = ui.allocate_exact_size(Vec2::new(44.0, 24.0), Sense::click());
    if resp.clicked() {
        *on = !*on;
        resp.mark_changed();
    }
    let painter = ui.painter();
    let bg = if *on { th.accent } else { th.track };
    painter.rect_filled(rect, cr(12), bg);
    painter.rect_stroke(rect, cr(12), Stroke::new(1.4, th.border), StrokeKind::Inside);
    let cx = if *on { rect.right() - 12.0 } else { rect.left() + 12.0 };
    let knob = if th.dark { th.text } else { Color32::WHITE };
    painter.circle_filled(Pos2::new(cx, rect.center().y), 8.0, knob);
    painter.circle_stroke(Pos2::new(cx, rect.center().y), 8.0, Stroke::new(1.4, th.border));
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

pub fn tab_bar(ui: &mut Ui, tabs: &[&str], current: &mut usize, th: &Theme) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (i, label) in tabs.iter().enumerate() {
            let active = *current == i;
            let w = label.chars().count() as f32 * 8.2 + 36.0;
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, 34.0), Sense::click());
            let hovered = resp.hovered();
            let r = rect.shrink(1.0);
            if active {
                ui.painter().rect_filled(rect.translate(Vec2::new(2.0, 2.0)), cr(4), glass(th.shadow, 50));
                ui.painter().rect_filled(r, cr(4), th.accent);
                ui.painter().rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
            } else if hovered {
                ui.painter().rect_filled(r, cr(4), th.raised);
                ui.painter().rect_stroke(r, cr(4), Stroke::new(1.5, th.border), StrokeKind::Inside);
            }
            let col = if active { th.on_accent } else if hovered { th.text } else { th.text_dim };
            ui.painter().text(
                r.center(),
                Align2::CENTER_CENTER,
                *label,
                if active { f_bold(14.0) } else { f_semi(14.0) },
                col,
            );
            if resp.clicked() {
                *current = i;
            }
        }
    });
}

// ───────────────────────────── Misc components ─────────────────────────────

pub fn section_title(ui: &mut Ui, text: &str, th: &Theme) {
    ui.label(RichText::new(text).font(f_semi(15.0)).color(th.text_dim));
}

pub fn progress_bar(ui: &mut Ui, width: f32, fraction: f32, th: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 8.0), Sense::hover());
    ui.painter().rect_filled(rect, cr(4), th.track);
    let f = fraction.clamp(0.0, 1.0);
    if f > 0.0 {
        let w = (width * f).max(4.0);
        let fill = Rect::from_min_size(rect.min, Vec2::new(w, 8.0));
        ui.painter().rect_filled(fill, cr(4), th.accent);
    }
}

pub fn pill(ui: &mut Ui, text: &str, th: &Theme) {
    let galley = ui.painter().layout_no_wrap(text.to_string(), f_semi(13.0), th.text_dim);
    let w = galley.size().x + 22.0;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, 24.0), Sense::hover());
    ui.painter().rect_filled(rect, cr(3), th.surface);
    ui.painter().rect_stroke(rect, cr(3), Stroke::new(1.4, th.border), StrokeKind::Inside);
    ui.painter().galley(rect.center() - galley.size() / 2.0, galley, th.text_dim);
}

pub fn kpi_card(ui: &mut Ui, width: f32, height: f32, title: &str, value: &str, sub: &str, th: &Theme) {
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());
    let painter = ui.painter();
    glass_panel(
        painter,
        rect,
        14,
        th.surface_strong,
        th.border,
        Some(th.highlight),
        Some(th.shadow),
    );
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.top() + 12.0),
        Align2::LEFT_TOP,
        title,
        f_semi(13.0),
        th.text_dim,
    );
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.top() + 32.0),
        Align2::LEFT_TOP,
        value,
        f_bold(24.0),
        th.text,
    );
    painter.text(
        Pos2::new(rect.left() + 16.0, rect.bottom() - 22.0),
        Align2::LEFT_TOP,
        sub,
        f_reg(13.0),
        th.accent,
    );
}

pub fn dim_background(ctx: &Context, th: &Theme) {
    let rect = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, Id::new("velox-dim")))
        .rect_filled(rect, 0.0, th.dim_color());
}

/// Draws a centered modal window with a custom title bar and fixed size.
/// Draws a centered modal inside the main window, with a dimmed backdrop.
/// Returns true when the close button was clicked.
pub fn modal_shell(
    ctx: &Context,
    id: &str,
    title: &str,
    title_tex: Option<&egui::TextureHandle>,
    size: Vec2,
    th: &Theme,
    add: impl FnOnce(&mut Ui),
) -> bool {
    let screen = ctx.screen_rect();
    ctx.layer_painter(egui::LayerId::new(egui::Order::Middle, Id::new("velox-dim")))
        .rect_filled(screen, 0.0, th.dim_color());

    let size = Vec2::new(
        size.x.min((screen.width() - 16.0).max(320.0)),
        size.y.min((screen.height() - 16.0).max(240.0)),
    );
    let modal = Rect::from_center_size(screen.center(), size);
    let bar = Rect::from_min_size(modal.min, Vec2::new(modal.width(), 46.0));
    let body_rect = Rect::from_min_max(
        Pos2::new(modal.left() + 20.0, bar.bottom() + 14.0),
        Pos2::new(modal.right() - 20.0, modal.bottom() - 16.0),
    );
    let mut close_clicked = false;

    egui::Area::new(Id::new("velox-modal"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            // Block clicks on the main window behind the modal, but leave the modal
            // area free so its scroll area can receive the mouse wheel.
            let blockers = [
                Rect::from_min_max(screen.min, Pos2::new(screen.max.x, modal.min.y)),
                Rect::from_min_max(Pos2::new(screen.min.x, modal.max.y), screen.max),
                Rect::from_min_max(Pos2::new(screen.min.x, modal.min.y), Pos2::new(modal.min.x, modal.max.y)),
                Rect::from_min_max(Pos2::new(modal.max.x, modal.min.y), Pos2::new(screen.max.x, modal.max.y)),
            ];
            for (i, r) in blockers.iter().enumerate() {
                ui.interact(*r, Id::new(("velox-modal-block", id, i)), Sense::click());
            }

            let painter = ui.painter().clone();
            glass_panel(&painter, modal, 6, th.modal, th.border, None, Some(th.shadow));
            let _header = Rect::from_min_size(modal.min, Vec2::new(modal.width(), 46.0));
            painter.line_segment([bar.left_bottom(), bar.right_bottom()], Stroke::new(1.5, th.border));
            draw_meander(
                &painter,
                Rect::from_min_size(
                    Pos2::new(bar.left() + 18.0, bar.bottom() - 13.0),
                    Vec2::new((bar.width() - 90.0).max(0.0), 5.0),
                ),
                glass(th.border, 150),
            );
            let mut tx = bar.left() + 20.0;
            if let Some(tex) = title_tex {
                let icon_size = Vec2::new(32.0, 34.0);
                let icon_rect = Rect::from_min_size(
                    Pos2::new(bar.left() + 14.0, bar.center().y - icon_size.y / 2.0 - 2.0),
                    icon_size,
                );
                painter.image(
                    tex.id(),
                    icon_rect,
                    Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
                    Color32::WHITE,
                );
                tx = icon_rect.right() + 10.0;
            }
            painter.text(
                Pos2::new(tx, bar.center().y),
                Align2::LEFT_CENTER,
                title,
                f_bold(18.0),
                th.accent,
            );

            let close_rect = Rect::from_min_size(Pos2::new(bar.right() - 40.0, bar.top() + 7.0), Vec2::splat(32.0));
            let mut close_ui = ui.new_child(UiBuilder::new().max_rect(close_rect));
            if icon_button(&mut close_ui, 32.0, Icon::Close, th, crate::i18n::t("Close"), false).clicked() {
                close_clicked = true;
            }

            let mut body = ui.new_child(
                UiBuilder::new()
                    .max_rect(body_rect)
                    .layout(Layout::top_down(Align::LEFT)),
            );
            body.set_clip_rect(body_rect.intersect(screen));
            add(&mut body);
        });
    close_clicked
}

pub fn label_wrapped(ui: &mut Ui, text: &str, font: egui::FontId, color: Color32) {
    ui.add(egui::Label::new(RichText::new(text).font(font).color(color)).wrap());
}

/// Emblem grid picker (10 columns x 6 rows).
pub fn emblem_picker(ui: &mut Ui, selected: &mut i64, th: &Theme, thumbs: &[Option<EmblemTex>]) {
    const COLS: usize = 10;
    let rows = (crate::emblems::EMBLEM_COUNT + COLS - 1) / COLS;
    let cell = 28.0;
    let gap = 4.0;
    let total_w = COLS as f32 * cell + (COLS - 1) as f32 * gap;
    let total_h = rows as f32 * cell + (rows - 1) as f32 * gap;
    let full_w = ui.available_width();
    let (full, _) = ui.allocate_exact_size(Vec2::new(full_w, total_h), Sense::hover());
    let x0 = full.left() + (full_w - total_w) / 2.0;
    let painter = ui.painter().clone();
    for idx in 0..crate::emblems::EMBLEM_COUNT {
        let col = idx % COLS;
        let row = idx / COLS;
        let rect = Rect::from_min_size(
            Pos2::new(x0 + col as f32 * (cell + gap), full.top() + row as f32 * (cell + gap)),
            Vec2::splat(cell),
        );
        let resp = ui.interact(rect, ui.make_persistent_id(("emblem-cell", idx)), Sense::click());
        let sel = selected.rem_euclid(crate::emblems::EMBLEM_COUNT as i64) as usize == idx;
        let tex = thumbs.get(idx).and_then(|t| t.as_ref());
        crate::emblems::draw_emblem_thumb(&painter, rect, idx, th, sel, tex);
        if resp.hovered() && !sel {
            painter.rect_stroke(rect, cr(4), Stroke::new(1.4, th.accent), StrokeKind::Inside);
        }
        if resp.clicked() {
            *selected = idx as i64;
        }
        let resp = resp.on_hover_text(crate::emblems::emblem_name(idx as i64));
        let _ = resp;
    }
}
