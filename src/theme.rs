use std::sync::Arc;

use egui::{Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Painter, Pos2, Rect, Stroke, StrokeKind, Vec2};

pub fn cr(radius: u8) -> CornerRadius {
    CornerRadius::same(radius)
}

pub fn color(hex: &str) -> Color32 {
    let h = hex.trim_start_matches('#');
    let r = u8::from_str_radix(&h[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&h[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&h[4..6], 16).unwrap_or(0);
    Color32::from_rgb(r, g, b)
}

pub fn alpha(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

/// Translucent color from an opaque base color.
pub fn glass(c: Color32, a: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a)
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_unmultiplied(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()), l(a.a(), b.a()))
}

/// Roman / neoclassical palette. Marble white, ink black outlines, Pompeian red & antique gold.
#[derive(Clone)]
pub struct Theme {
    pub name: &'static str,
    pub dark: bool,
    pub bg_top: Color32,
    pub bg_bottom: Color32,
    // Decorative tone used by theme previews.
    pub glow1: Color32,
    pub glow2: Color32,
    pub glow3: Color32,
    pub bg: Color32,
    pub surface: Color32,
    pub surface_strong: Color32,
    pub raised: Color32,
    pub modal: Color32,
    pub accent: Color32,
    pub accent2: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub border: Color32,
    pub border_hl: Color32,
    pub highlight: Color32,
    pub shadow: Color32,
    pub success: Color32,
    pub danger: Color32,
    pub input_bg: Color32,
    pub track: Color32,
    pub on_accent: Color32,
}

impl Theme {
    /// Default: white marble background, black ink contours, Pompeian red accent.
    pub fn marble() -> Self {
        Self {
            name: "Marbre Blanc",
            dark: false,
            bg_top: color("#FFFFFF"),
            bg_bottom: color("#F4EFE6"),
            glow1: color("#E8DCC6"),
            glow2: color("#D9C7A6"),
            glow3: color("#C9B48F"),
            bg: color("#FFFFFF"),
            surface: color("#FFFFFF"),
            surface_strong: color("#FFFDF9"),
            raised: color("#F3EEE4"),
            modal: color("#FCFAF6"),
            accent: color("#A12B1E"),
            accent2: color("#B08D4F"),
            text: color("#16130F"),
            text_dim: color("#6E6455"),
            border: color("#1C1915"),
            border_hl: color("#1C1915"),
            highlight: color("#E5DCCB"),
            shadow: color("#1C1915"),
            success: color("#3F7A46"),
            danger: color("#B3261E"),
            input_bg: color("#FFFFFF"),
            track: color("#E8DFCF"),
            on_accent: color("#FFFDF8"),
        }
    }

    /// Warm parchment variant.
    pub fn parchment() -> Self {
        Self {
            name: "Parchemin",
            dark: false,
            bg_top: color("#F7EEDB"),
            bg_bottom: color("#EADCC0"),
            glow1: color("#E4D3B2"),
            glow2: color("#D2BE97"),
            glow3: color("#C0A87C"),
            bg: color("#FBF3E3"),
            surface: color("#FBF3E3"),
            surface_strong: color("#FFF8EA"),
            raised: color("#EFE3CD"),
            modal: color("#FBF3E3"),
            accent: color("#8C2F1E"),
            accent2: color("#9C7A3C"),
            text: color("#2A2118"),
            text_dim: color("#7A6A55"),
            border: color("#2A2118"),
            border_hl: color("#2A2118"),
            highlight: color("#E2D3B6"),
            shadow: color("#2A2118"),
            success: color("#3F7A46"),
            danger: color("#8C2F1E"),
            input_bg: color("#FFF8EA"),
            track: color("#E2D3B6"),
            on_accent: color("#FFF8EA"),
        }
    }

    /// Dark variant: black stone with antique gold and red.
    pub fn nocturne() -> Self {
        Self {
            name: "Nuit & Or",
            dark: true,
            bg_top: color("#12100E"),
            bg_bottom: color("#1B1713"),
            glow1: color("#2A241C"),
            glow2: color("#33291F"),
            glow3: color("#261E15"),
            bg: color("#171410"),
            surface: color("#1E1A15"),
            surface_strong: color("#26211B"),
            raised: color("#2A241D"),
            modal: color("#201C17"),
            accent: color("#C9A45C"),
            accent2: color("#A12B1E"),
            text: color("#F0E7D6"),
            text_dim: color("#B3A68F"),
            border: color("#C9A45C"),
            border_hl: color("#E0BC74"),
            highlight: color("#3A3126"),
            shadow: color("#000000"),
            success: color("#6FA876"),
            danger: color("#E06C5E"),
            input_bg: color("#14110E"),
            track: color("#2E2820"),
            on_accent: color("#1B1509"),
        }
    }

    pub fn all() -> Vec<Self> {
        vec![Self::marble(), Self::parchment(), Self::nocturne()]
    }

    pub fn dim_color(&self) -> Color32 {
        if self.dark {
            Color32::from_rgba_unmultiplied(0, 0, 0, 165)
        } else {
            Color32::from_rgba_unmultiplied(24, 20, 15, 115)
        }
    }

    pub fn placeholder_color(&self, _seed: i64) -> Color32 {
        self.raised
    }

    /// Primary button / highlight base color.
    pub fn accent_gradient(&self) -> Color32 {
        self.accent
    }

    pub fn is_light(&self) -> bool {
        !self.dark
    }
}

// ───────────────────────────── Fonts ─────────────────────────────
// Titles & labels: Marcellus (Roman inscriptional capitals).
// Body text: EB Garamond (classical serif).

pub fn family_bold() -> FontFamily {
    FontFamily::Name(Arc::from("Roman"))
}

pub fn family_semi() -> FontFamily {
    FontFamily::Name(Arc::from("Roman"))
}

pub fn f_reg(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn f_semi(size: f32) -> FontId {
    FontId::new(size, family_semi())
}

pub fn f_bold(size: f32) -> FontId {
    FontId::new(size, family_bold())
}

pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    fonts.font_data.insert(
        "EBGaramond".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/EBGaramond.ttf"
        ))),
    );
    fonts.font_data.insert(
        "Marcellus".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/Marcellus-Regular.ttf"
        ))),
    );

    fonts.font_data.insert(
        "NotoNaskhArabic".into(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/NotoNaskhArabic-Regular.ttf"
        ))),
    );

    if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
        prop.clear();
        prop.push("EBGaramond".into());
        prop.push("Marcellus".into());
        prop.push("NotoNaskhArabic".into());
        prop.push("NotoEmoji-Regular".into());
        prop.push("emoji-icon-font".into());
    }
    if let Some(mono) = fonts.families.get_mut(&FontFamily::Monospace) {
        mono.insert(0, "EBGaramond".into());
    }
    let mut roman = vec!["Marcellus".to_string(), "EBGaramond".to_string(), "NotoNaskhArabic".to_string()];
    roman.push("NotoEmoji-Regular".into());
    roman.push("emoji-icon-font".into());
    fonts.families.insert(family_bold(), roman.clone());
    fonts.families.insert(family_semi(), roman);

    ctx.set_fonts(fonts);
}

pub fn apply_style(ctx: &Context, th: &Theme) {
    let mut style = (*ctx.style()).clone();
    style.visuals = if th.dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    style.visuals.panel_fill = th.bg;
    style.visuals.window_fill = th.modal;
    style.visuals.extreme_bg_color = th.input_bg;
    style.visuals.faint_bg_color = th.raised;
    style.visuals.override_text_color = Some(th.text);
    style.visuals.window_stroke = Stroke::new(1.5, th.border);
    style.visuals.selection.bg_fill = th.accent;
    style.visuals.selection.stroke = Stroke::new(1.0, th.on_accent);
    style.visuals.widgets.inactive.bg_fill = th.surface;
    style.visuals.widgets.hovered.bg_fill = th.raised;
    style.visuals.widgets.active.bg_fill = th.raised;
    style.visuals.widgets.inactive.fg_stroke = Stroke::new(1.0, th.text);
    style.visuals.widgets.hovered.fg_stroke = Stroke::new(1.0, th.text);
    style.visuals.widgets.active.fg_stroke = Stroke::new(1.0, th.text);
    style.visuals.widgets.inactive.weak_bg_fill = th.surface;
    style.visuals.widgets.hovered.weak_bg_fill = th.raised;
    style.visuals.widgets.active.weak_bg_fill = th.raised;
    style.spacing.item_spacing = Vec2::new(8.0, 8.0);
    style.spacing.button_padding = Vec2::new(10.0, 6.0);
    style.spacing.scroll.bar_width = 6.0;
    style.spacing.scroll.floating = true;
    ctx.set_style(style);
}

// ───────────────────────────── Painting helpers ─────────────────────────────

pub fn gradient_rect(painter: &Painter, rect: Rect, top: Color32, bottom: Color32) {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex { pos: rect.left_top(), uv: WHITE_UV, color: top });
    mesh.vertices.push(Vertex { pos: rect.right_top(), uv: WHITE_UV, color: top });
    mesh.vertices.push(Vertex { pos: rect.right_bottom(), uv: WHITE_UV, color: bottom });
    mesh.vertices.push(Vertex { pos: rect.left_bottom(), uv: WHITE_UV, color: bottom });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(egui::Shape::mesh(mesh));
}

/// Smooth radial glow rendered as a single triangle fan.
pub fn radial_glow(painter: &Painter, center: Pos2, radius: f32, col: Color32, center_alpha: u8) {
    use egui::epaint::{Mesh, Vertex, WHITE_UV};
    if radius <= 0.0 || center_alpha == 0 {
        return;
    }
    let mut mesh = Mesh::default();
    mesh.vertices.push(Vertex {
        pos: center,
        uv: WHITE_UV,
        color: glass(col, center_alpha),
    });
    let n = 36u32;
    for i in 0..=n {
        let a = i as f32 / n as f32 * std::f32::consts::TAU;
        mesh.vertices.push(Vertex {
            pos: Pos2::new(center.x + radius * a.cos(), center.y + radius * a.sin()),
            uv: WHITE_UV,
            color: glass(col, 0),
        });
    }
    for i in 0..n {
        mesh.indices.extend_from_slice(&[0, i + 1, i + 2]);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Roman backdrop: clean marble white with a subtle warm gradient and soft vignette.
pub fn paint_glass_background(painter: &Painter, rect: Rect, th: &Theme) {
    gradient_rect(painter, rect, th.bg_top, th.bg_bottom);
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let v = if th.dark { 40 } else { 55 };
    radial_glow(painter, Pos2::new(rect.left() + w * 0.04, rect.top() + h * 0.08), w.max(h) * 0.55, th.glow1, v);
    radial_glow(painter, Pos2::new(rect.left() + w * 0.96, rect.top() + h * 0.94), w.max(h) * 0.55, th.glow3, v);
}

/// A rectangular "parchment" panel: hard offset shadow, solid fill, ink outline.
pub fn glass_panel(
    painter: &Painter,
    rect: Rect,
    radius: u8,
    fill: Color32,
    border: Color32,
    _highlight: Option<Color32>,
    shadow: Option<Color32>,
) {
    let r = cr(radius.min(4));
    if let Some(sh) = shadow {
        let lum = (sh.r() as u32 + sh.g() as u32 + sh.b() as u32) / 3;
        let a = if lum < 40 { 62 } else { 48 };
        painter.rect_filled(rect.translate(Vec2::new(4.0, 4.0)), r, glass(sh, a));
    }
    painter.rect_filled(rect, r, fill);
    if border.a() > 0 {
        painter.rect_stroke(rect, r, Stroke::new(1.5, border), StrokeKind::Inside);
    }
}

/// Kept for API compatibility. Roman style has no neon glow.
pub fn glass_glow(_painter: &Painter, _rect: Rect, _radius: u8, _col: Color32, _strength: f32) {}

/// Classical repeating Greek key (meander) frieze in a thin horizontal strip.
pub fn draw_meander(painter: &Painter, rect: Rect, col: Color32) {
    let h = rect.height();
    let u = h * 2.2;
    if u <= 0.0 || rect.width() < u {
        return;
    }
    let stroke = Stroke::new(1.2, col);
    let top = rect.top();
    let mut x = rect.left();
    while x + u <= rect.right() + 0.01 {
        let pts = vec![
            Pos2::new(x, top + h),
            Pos2::new(x, top),
            Pos2::new(x + u * 0.9, top),
            Pos2::new(x + u * 0.9, top + h * 0.66),
            Pos2::new(x + u * 0.36, top + h * 0.66),
            Pos2::new(x + u * 0.36, top + h * 0.34),
            Pos2::new(x + u * 0.62, top + h * 0.34),
        ];
        painter.add(egui::Shape::line(pts, stroke));
        // link to the next key along the baseline
        painter.line_segment(
            [Pos2::new(x + u * 0.9, top + h), Pos2::new(x + u, top + h)],
            stroke,
        );
        x += u * 1.08;
    }
}

/// Rounded rectangle with a 1px outline drawn inside the bounds.
pub fn stroke_round(painter: &Painter, rect: Rect, radius: u8, fill: Color32, stroke: Option<Color32>, width: f32) {
    painter.rect_filled(rect, cr(radius.min(4)), fill);
    if let Some(sc) = stroke {
        painter.rect_stroke(rect, cr(radius.min(4)), Stroke::new(width, sc), StrokeKind::Inside);
    }
}
