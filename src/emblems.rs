use std::collections::HashMap;

use egui::{Align2, ColorImage, Color32, Context, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, TextureHandle, TextureOptions, Vec2};

use crate::emblem_bytes::EMBLEM_PNGS;

use crate::theme::*;

#[derive(Clone)]
pub struct EmblemTex {
    pub handle: TextureHandle,
    pub size: [usize; 2],
}

pub fn load_emblem_texture(ctx: &Context, bytes: &[u8]) -> Option<EmblemTex> {
    let img = image::load_from_memory(bytes).ok()?;
    let (w, h) = (img.width(), img.height());
    let rgba = img.to_rgba8();
    let color_image = ColorImage::from_rgba_unmultiplied([w as usize, h as usize], rgba.as_raw());
    Some(EmblemTex {
        handle: ctx.load_texture("velox-emblem", color_image, TextureOptions::LINEAR),
        size: [w as usize, h as usize],
    })
}

pub const EMBLEM_COUNT: usize = 60;

pub const EMBLEM_NAMES: [&str; 60] = [
    "Gladius",
    "Scutum Bouclier",
    "Casque Centurion",
    "Armure Lorica",
    "Amphore",
    "Colonne",
    "Couronne Laurier",
    "Aigle Aquila",
    "Caligae Sandale",
    "Piece Aureus",
    "Tablette Cire",
    "Lampe Huile",
    "Mosaique",
    "Colisee",
    "Aqueduc",
    "Char Romain",
    "Pilum Lance",
    "Toge",
    "Fibule",
    "Gobelet",
    "Buste Cesar",
    "Rouleau Papyrus",
    "Cle Romaine",
    "Balance",
    "Torche",
    "Raisin Olive",
    "Temple Romain",
    "Trident",
    "Baliste",
    "Banniere Spqr",
    "Cruche Amphore",
    "Casque Romain",
    "Cape Rouge",
    "Arc Triomphe",
    "Branche Olivier",
    "Navire Galere",
    "Fontaine",
    "Lion Statue",
    "Encensoir",
    "Mosaique Dauphin",
    "Tambours",
    "Bourse Pieces",
    "Masque Theatre",
    "Scene Theatre",
    "Brasero",
    "Sarcophage",
    "Plume Encrier",
    "Coupe Cratere",
    "Filet Peche",
    "Ancre",
    "Balance Pesee",
    "Vase Raisin",
    "Poignard Pugio",
    "Corne Abondance",
    "Etendard Romain",
    "Stele Relief",
    "Bouclier Scutum2",
    "Casque Gladiateur",
    "Echelle",
    "Amphore Peinte",
];


pub fn emblem_name(emblem: i64) -> &'static str {
    crate::i18n::t(EMBLEM_NAMES[emblem.rem_euclid(EMBLEM_COUNT as i64) as usize])
}

/// Pick a pseudo-random emblem number (no extra dependency).
pub fn random_emblem() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0) as u64;
    let seed = nanos ^ ((std::process::id() as u64) << 32);
    let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z % EMBLEM_COUNT as u64) as i64
}

fn rect_pts(x: f32, y: f32, w: f32, h: f32) -> [(f32, f32); 4] {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

struct G<'a> {
    p: &'a Painter,
    c: Pos2,
    r: f32,
    ink: Color32,
    acc: Color32,
    gold: Color32,
    bg: Color32,
    w: f32,
}

impl<'a> G<'a> {
    fn pt(&self, x: f32, y: f32) -> Pos2 {
        Pos2::new(self.c.x + x * self.r, self.c.y + y * self.r)
    }
    fn line(&self, a: (f32, f32), b: (f32, f32)) {
        self.p.line_segment([self.pt(a.0, a.1), self.pt(b.0, b.1)], Stroke::new(self.w, self.ink));
    }
    fn thin(&self, a: (f32, f32), b: (f32, f32), col: Color32, k: f32) {
        self.p.line_segment([self.pt(a.0, a.1), self.pt(b.0, b.1)], Stroke::new((self.w * k).max(1.0), col));
    }
    fn pline(&self, pts: &[(f32, f32)]) {
        self.p.add(Shape::line(pts.iter().map(|&(x, y)| self.pt(x, y)).collect(), Stroke::new(self.w, self.ink)));
    }
    fn shape(&self, pts: &[(f32, f32)], fill: Option<Color32>) {
        let v: Vec<Pos2> = pts.iter().map(|&(x, y)| self.pt(x, y)).collect();
        match fill {
            Some(f) => {
                self.p.add(Shape::convex_polygon(v, f, Stroke::new(self.w, self.ink)));
            }
            None => {
                self.p.add(Shape::closed_line(v, Stroke::new(self.w, self.ink)));
            }
        }
    }
    fn rect(&self, x: f32, y: f32, w: f32, h: f32, fill: Option<Color32>) {
        self.shape(&rect_pts(x, y, w, h), fill);
    }
    fn circle(&self, x: f32, y: f32, rad: f32, fill: Option<Color32>) {
        let pos = self.pt(x, y);
        let rr = rad * self.r;
        if let Some(f) = fill {
            self.p.circle_filled(pos, rr, f);
        }
        self.p.circle_stroke(pos, rr, Stroke::new(self.w, self.ink));
    }
    fn dot(&self, x: f32, y: f32, rad: f32, col: Color32) {
        self.p.circle_filled(self.pt(x, y), rad * self.r, col);
    }
}

fn draw_emblem(painter: &Painter, c: Pos2, r: f32, idx: usize, th: &Theme, bg: Color32) {
    let g = G {
        p: painter,
        c,
        r,
        ink: th.border,
        acc: th.accent,
        gold: th.accent2,
        bg,
        w: (r * 0.095).clamp(1.5, 3.2),
    };
    match idx {
        0 => {
            // Aigle
            g.shape(&[(0.0, -0.45), (0.16, -0.08), (0.1, 0.48), (0.0, 0.68), (-0.1, 0.48), (-0.16, -0.08)], Some(g.gold));
            for sx in [-1.0f32, 1.0] {
                g.pline(&[(sx * 0.12, -0.3), (sx * 0.55, -0.5), (sx * 0.88, -0.62)]);
                g.pline(&[(sx * 0.14, -0.12), (sx * 0.6, -0.22), (sx * 0.86, -0.28)]);
                g.pline(&[(sx * 0.14, 0.08), (sx * 0.5, 0.1), (sx * 0.72, 0.0)]);
            }
            g.circle(0.0, -0.56, 0.15, Some(g.acc));
            g.shape(&[(0.12, -0.6), (0.34, -0.52), (0.12, -0.46)], Some(g.gold));
        }
        1 => {
            // Casque
            g.shape(&[(-0.58, 0.08), (-0.52, -0.3), (-0.25, -0.6), (0.25, -0.6), (0.52, -0.3), (0.58, 0.08), (0.3, 0.16), (-0.3, 0.16)], Some(g.gold));
            g.shape(&[(-0.2, -0.66), (0.05, -0.92), (0.45, -0.78), (0.62, -0.42), (0.4, -0.56), (0.1, -0.68)], Some(g.acc));
            g.shape(&[(-0.56, 0.16), (-0.46, 0.58), (-0.2, 0.68), (-0.1, 0.32), (-0.12, 0.14)], Some(g.gold));
            g.shape(&[(0.56, 0.16), (0.46, 0.58), (0.2, 0.68), (0.1, 0.32), (0.12, 0.14)], Some(g.gold));
            g.line((0.0, 0.08), (0.0, 0.62));
            g.line((-0.32, -0.1), (-0.14, -0.1));
            g.line((0.14, -0.1), (0.32, -0.1));
        }
        2 => {
            // Glaive
            g.shape(&[(0.0, -0.9), (0.15, -0.72), (0.15, 0.24), (-0.15, 0.24), (-0.15, -0.72)], Some(g.gold));
            g.thin((0.0, -0.66), (0.0, 0.16), g.bg, 0.7);
            g.rect(-0.44, 0.26, 0.88, 0.14, Some(g.acc));
            g.rect(-0.09, 0.4, 0.18, 0.32, Some(g.gold));
            g.circle(0.0, 0.82, 0.14, Some(g.acc));
        }
        3 => {
            // Bouclier
            g.shape(&[(-0.56, -0.76), (0.56, -0.76), (0.62, 0.08), (0.36, 0.58), (0.0, 0.86), (-0.36, 0.58), (-0.62, 0.08)], Some(g.gold));
            g.thin((0.0, -0.6), (0.0, 0.7), g.ink, 1.0);
            g.line((-0.42, -0.3), (0.42, -0.3));
            g.circle(0.0, 0.02, 0.22, Some(g.acc));
        }
        4 => {
            // Laurier
            for i in 0..18 {
                let a = i as f32 / 18.0 * std::f32::consts::TAU - 1.4;
                let (s, c) = (a.sin(), a.cos());
                let p0 = (c * 0.46, s * 0.46);
                let p1 = (c * 0.92, s * 0.92);
                g.thin(p0, p1, g.ink, 1.8);
                let mid = ((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5);
                g.dot(mid.0, mid.1, 0.07, g.gold);
            }
            g.circle(0.0, 0.0, 0.2, Some(g.acc));
            let pts: Vec<(f32, f32)> = (0..=24)
                .map(|i| {
                    let a = i as f32 / 24.0 * std::f32::consts::TAU;
                    (a.cos() * 0.68, a.sin() * 0.68)
                })
                .collect();
            g.pline(&pts);
        }
        5 => {
            // Colonne
            g.rect(-0.58, -0.88, 1.16, 0.16, Some(g.gold));
            g.rect(-0.44, -0.64, 0.88, 0.12, Some(g.gold));
            g.rect(-0.3, -0.46, 0.6, 0.96, Some(g.bg));
            for x in [-0.15f32, 0.0, 0.15] {
                g.thin((x, -0.4), (x, 0.44), g.ink, 0.7);
            }
            g.rect(-0.42, 0.56, 0.84, 0.12, Some(g.gold));
            g.rect(-0.58, 0.74, 1.16, 0.14, Some(g.gold));
        }
        6 => {
            // Temple
            g.shape(&[(-0.86, -0.12), (0.0, -0.8), (0.86, -0.12)], Some(g.gold));
            g.rect(-0.78, 0.0, 1.56, 0.14, Some(g.acc));
            for x in [-0.5f32, 0.0, 0.5] {
                g.rect(x - 0.1, 0.2, 0.2, 0.46, Some(g.gold));
            }
            g.rect(-0.86, 0.72, 1.72, 0.16, Some(g.gold));
        }
        7 => {
            // Amphore
            g.shape(&[(-0.2, -0.56), (0.2, -0.56), (0.46, -0.16), (0.4, 0.34), (0.2, 0.62), (-0.2, 0.62), (-0.4, 0.34), (-0.46, -0.16)], Some(g.gold));
            g.rect(-0.32, -0.76, 0.64, 0.16, Some(g.acc));
            g.pline(&[(-0.26, -0.52), (-0.58, -0.36), (-0.62, -0.06), (-0.44, 0.06)]);
            g.pline(&[(0.26, -0.52), (0.58, -0.36), (0.62, -0.06), (0.44, 0.06)]);
            g.line((-0.42, 0.1), (0.42, 0.1));
            g.rect(-0.26, 0.72, 0.52, 0.12, Some(g.acc));
        }
        8 => {
            // Lyre
            g.pline(&[(-0.34, 0.62), (-0.62, 0.2), (-0.56, -0.4), (-0.32, -0.74)]);
            g.pline(&[(0.34, 0.62), (0.62, 0.2), (0.56, -0.4), (0.32, -0.74)]);
            g.rect(-0.44, -0.28, 0.88, 0.12, Some(g.gold));
            for x in [-0.21f32, -0.07, 0.07, 0.21] {
                g.thin((x, -0.16), (x, 0.56), g.ink, 0.65);
            }
            g.rect(-0.4, 0.56, 0.8, 0.16, Some(g.gold));
            g.dot(0.0, -0.76, 0.09, g.acc);
        }
        9 => {
            // Couronne
            g.shape(&[(-0.62, 0.12), (-0.62, -0.46), (-0.32, -0.06), (0.0, -0.6), (0.32, -0.06), (0.62, -0.46), (0.62, 0.12)], Some(g.gold));
            g.rect(-0.64, 0.12, 1.28, 0.22, Some(g.acc));
            for x in [-0.38f32, 0.0, 0.38] {
                g.dot(x, 0.23, 0.06, g.bg);
            }
            g.shape(&[(-0.64, 0.46), (0.64, 0.46), (0.5, 0.68), (-0.5, 0.68)], Some(g.gold));
        }
        10 => {
            // Loup
            g.shape(&[(-0.52, -0.28), (-0.58, -0.82), (-0.2, -0.5), (0.0, -0.56), (0.2, -0.5), (0.58, -0.82), (0.52, -0.28), (0.42, 0.32), (0.0, 0.78), (-0.42, 0.32)], Some(g.gold));
            g.dot(-0.22, -0.16, 0.07, g.acc);
            g.dot(0.22, -0.16, 0.07, g.acc);
            g.shape(&[(-0.14, 0.18), (0.14, 0.18), (0.0, 0.42)], Some(g.acc));
            g.line((-0.14, 0.52), (0.14, 0.52));
        }
        11 => {
            // Lion
            for i in 0..14 {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                let (s, c) = (a.sin(), a.cos());
                g.thin((c * 0.5, s * 0.5), (c * 0.86, s * 0.86), g.gold, 2.0);
            }
            g.circle(0.0, 0.0, 0.54, Some(g.gold));
            g.circle(0.0, 0.04, 0.34, Some(g.bg));
            g.dot(-0.14, -0.04, 0.05, g.ink);
            g.dot(0.14, -0.04, 0.05, g.ink);
            g.shape(&[(-0.1, 0.12), (0.1, 0.12), (0.0, 0.26)], Some(g.acc));
            g.pline(&[(-0.12, 0.36), (0.0, 0.3), (0.12, 0.36)]);
        }
        12 => {
            // Cheval
            g.shape(&[(-0.3, 0.82), (-0.42, 0.3), (-0.34, -0.1), (-0.5, -0.5), (-0.34, -0.68), (-0.14, -0.46), (0.18, -0.52), (0.46, -0.34), (0.56, -0.1), (0.36, 0.04), (0.16, 0.0), (0.1, 0.36), (0.24, 0.82)], Some(g.gold));
            g.shape(&[(-0.1, -0.44), (-0.2, -0.8), (-0.34, -0.62)], Some(g.acc));
            g.shape(&[(-0.5, -0.5), (-0.66, -0.74), (-0.34, -0.68)], Some(g.acc));
            g.dot(0.2, -0.28, 0.06, g.ink);
            g.pline(&[(-0.34, -0.12), (-0.14, -0.28), (0.02, -0.2), (-0.2, 0.02)]);
        }
        13 => {
            // Galère
            g.shape(&[(-0.88, 0.3), (-0.6, 0.62), (0.56, 0.62), (0.86, 0.24), (0.6, 0.36), (-0.5, 0.36)], Some(g.gold));
            g.line((0.0, 0.36), (0.0, -0.72));
            g.shape(&[(-0.48, -0.64), (0.48, -0.54), (0.48, 0.14), (-0.48, 0.04)], Some(g.bg));
            for x in [-0.5f32, 0.0, 0.5] {
                g.thin((x, 0.42), (x - 0.24, 0.84), g.acc, 1.0);
            }
            g.pline(&[(-0.84, 0.8), (-0.6, 0.9), (-0.36, 0.8), (-0.12, 0.9), (0.12, 0.8), (0.36, 0.9), (0.6, 0.8), (0.84, 0.9)]);
        }
        14 => {
            // Foudre
            g.shape(&[(0.18, -0.9), (-0.46, 0.06), (-0.06, 0.06), (-0.22, 0.9), (0.46, -0.12), (0.06, -0.12), (0.28, -0.9)], Some(g.gold));
            g.thin((0.06, -0.6), (-0.1, -0.14), g.acc, 1.2);
            g.thin((0.02, 0.14), (0.14, 0.44), g.acc, 1.2);
        }
        15 => {
            // Trident
            g.line((0.0, 0.88), (0.0, -0.36));
            g.shape(&[(0.0, -0.86), (0.14, -0.52), (0.0, -0.32), (-0.14, -0.52)], Some(g.gold));
            g.pline(&[(-0.5, 0.26), (-0.5, -0.28), (-0.34, -0.62), (-0.26, -0.42)]);
            g.pline(&[(0.5, 0.26), (0.5, -0.28), (0.34, -0.62), (0.26, -0.42)]);
            g.pline(&[(-0.5, 0.26), (-0.24, 0.06), (0.24, 0.06), (0.5, 0.26)]);
            g.shape(&[(-0.16, 0.62), (0.16, 0.62), (0.1, 0.84), (-0.1, 0.84)], Some(g.acc));
        }
        16 => {
            // Croissant
            g.circle(-0.04, 0.0, 0.66, Some(g.gold));
            g.dot(0.3, -0.1, 0.56, g.bg);
            g.dot(-0.4, -0.2, 0.08, g.acc);
            g.dot(-0.46, 0.22, 0.05, g.acc);
            g.dot(-0.22, 0.44, 0.06, g.acc);
        }
        17 => {
            // Soleil
            g.circle(0.0, 0.0, 0.34, Some(g.gold));
            for i in 0..12 {
                let a = i as f32 / 12.0 * std::f32::consts::TAU;
                let (s, c) = (a.sin(), a.cos());
                let col = if i % 2 == 0 { g.acc } else { g.ink };
                g.thin((c * 0.48, s * 0.48), (c * 0.86, s * 0.86), col, 1.4);
            }
            g.circle(0.0, 0.0, 0.14, Some(g.acc));
        }
        18 => {
            // Étoile
            let mut pts = Vec::new();
            for i in 0..16 {
                let a = i as f32 / 16.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
                let rad = if i % 2 == 0 { 0.86 } else { 0.36 };
                pts.push((a.cos() * rad, a.sin() * rad));
            }
            g.shape(&pts, Some(g.gold));
            g.circle(0.0, 0.0, 0.12, Some(g.acc));
        }
        19 => {
            // Masque
            g.shape(&[(0.0, -0.8), (0.42, -0.56), (0.56, -0.04), (0.36, 0.52), (0.0, 0.78), (-0.36, 0.52), (-0.56, -0.04), (-0.42, -0.56)], Some(g.bg));
            g.shape(&[(-0.34, -0.22), (-0.12, -0.26), (-0.14, -0.06), (-0.32, -0.04)], Some(g.acc));
            g.shape(&[(0.34, -0.22), (0.12, -0.26), (0.14, -0.06), (0.32, -0.04)], Some(g.acc));
            g.pline(&[(-0.28, 0.34), (-0.1, 0.48), (0.0, 0.5), (0.1, 0.48), (0.28, 0.34)]);
            g.line((0.0, -0.02), (0.0, 0.22));
        }
        20 => {
            // Dés
            g.shape(&rect_pts(-0.72, -0.42, 0.58, 0.58), Some(g.bg));
            g.dot(-0.56, -0.26, 0.06, g.acc);
            g.dot(-0.3, -0.26, 0.06, g.ink);
            g.dot(-0.43, -0.0, 0.06, g.acc);
            g.shape(&rect_pts(0.02, -0.02, 0.58, 0.58), Some(g.gold));
            g.dot(0.2, 0.14, 0.06, g.ink);
            g.dot(0.42, 0.38, 0.06, g.ink);
            g.rect(-0.5, 0.34, 0.42, 0.16, Some(g.acc));
            g.rect(0.22, 0.74, 0.42, 0.12, Some(g.gold));
        }
        21 => {
            // Parchemin
            g.rect(-0.58, -0.46, 1.16, 0.92, Some(g.bg));
            g.circle(-0.6, -0.46, 0.13, Some(g.gold));
            g.circle(0.6, -0.46, 0.13, Some(g.gold));
            g.circle(-0.6, 0.46, 0.13, Some(g.gold));
            g.circle(0.6, 0.46, 0.13, Some(g.gold));
            for y in [-0.2f32, 0.02, 0.24] {
                g.thin((-0.36, y), (0.36, y), g.ink, 0.7);
            }
            g.thin((-0.36, -0.2), (0.1, -0.2), g.acc, 1.1);
        }
        22 => {
            // Clé
            g.circle(-0.5, 0.0, 0.3, Some(g.bg));
            g.circle(-0.5, 0.0, 0.1, Some(g.acc));
            g.line((-0.2, 0.0), (0.86, 0.0));
            g.line((0.46, 0.0), (0.46, 0.28));
            g.line((0.68, 0.0), (0.68, 0.22));
            g.line((0.86, 0.0), (0.86, 0.32));
        }
        23 => {
            // Denier
            g.circle(0.0, 0.0, 0.76, Some(g.gold));
            g.circle(0.0, 0.0, 0.56, None);
            g.shape(&[(0.0, -0.34), (0.34, 0.0), (0.0, 0.34), (-0.34, 0.0)], Some(g.acc));
            for a in [0.0f32, 1.5708, 3.1416, 4.7124] {
                g.dot(a.cos() * 0.46, a.sin() * 0.46, 0.055, g.ink);
            }
        }
        24 => {
            // Sablier
            g.rect(-0.58, -0.88, 1.16, 0.16, Some(g.gold));
            g.rect(-0.58, 0.72, 1.16, 0.16, Some(g.gold));
            g.line((-0.44, -0.72), (-0.44, -0.5));
            g.line((0.44, -0.72), (0.44, -0.5));
            g.shape(&[(-0.48, -0.5), (0.48, -0.5), (0.06, 0.0), (-0.06, 0.0)], Some(g.gold));
            g.shape(&[(-0.48, 0.52), (0.48, 0.52), (0.06, 0.02), (-0.06, 0.02)], Some(g.acc));
            g.line((-0.44, 0.52), (-0.44, 0.72));
            g.line((0.44, 0.52), (0.44, 0.72));
        }
        25 => {
            // Torche
            g.rect(-0.1, 0.12, 0.2, 0.64, Some(g.gold));
            g.shape(&[(-0.4, 0.06), (0.4, 0.06), (0.24, 0.28), (-0.24, 0.28)], Some(g.gold));
            g.shape(&[(0.0, -0.88), (0.26, -0.44), (0.16, -0.2), (0.3, 0.02), (-0.3, 0.02), (-0.16, -0.3), (-0.24, -0.54)], Some(g.acc));
            g.thin((0.0, -0.56), (0.0, -0.2), g.gold, 1.0);
        }
        26 => {
            // Chouette
            g.shape(&[(-0.5, -0.3), (-0.58, -0.76), (-0.24, -0.54), (0.0, -0.62), (0.24, -0.54), (0.58, -0.76), (0.5, -0.3), (0.46, 0.3), (0.24, 0.62), (-0.24, 0.62), (-0.46, 0.3)], Some(g.gold));
            g.circle(-0.22, -0.22, 0.17, Some(g.bg));
            g.circle(0.22, -0.22, 0.17, Some(g.bg));
            g.dot(-0.22, -0.22, 0.07, g.ink);
            g.dot(0.22, -0.22, 0.07, g.ink);
            g.shape(&[(-0.1, -0.02), (0.1, -0.02), (0.0, 0.16)], Some(g.acc));
            g.pline(&[(-0.34, 0.22), (-0.16, 0.34), (0.0, 0.26), (0.16, 0.34), (0.34, 0.22)]);
            g.line((-0.2, 0.62), (-0.24, 0.78));
            g.line((0.2, 0.62), (0.24, 0.78));
        }
        27 => {
            // Serpent
            let pts = [(-0.56, 0.72), (-0.72, 0.34), (-0.34, 0.04), (0.22, -0.06), (0.56, -0.36), (0.34, -0.68), (-0.02, -0.6)];
            g.p.add(Shape::line(pts.iter().map(|&(x, y)| g.pt(x, y)).collect(), Stroke::new(g.w * 2.0, g.ink)));
            g.p.add(Shape::line(pts.iter().map(|&(x, y)| g.pt(x, y)).collect(), Stroke::new(g.w * 0.75, g.gold)));
            g.circle(0.14, -0.62, 0.16, Some(g.gold));
            g.dot(0.2, -0.66, 0.05, g.acc);
        }
        28 => {
            // Sanglier
            g.shape(&[(-0.54, -0.08), (-0.42, -0.58), (-0.1, -0.4), (0.1, -0.4), (0.42, -0.58), (0.54, -0.08), (0.46, 0.36), (0.2, 0.62), (-0.2, 0.62), (-0.46, 0.36)], Some(g.gold));
            g.shape(&[(-0.2, 0.36), (0.2, 0.36), (0.16, 0.6), (-0.16, 0.6)], Some(g.bg));
            g.dot(-0.16, 0.46, 0.05, g.ink);
            g.dot(0.16, 0.46, 0.05, g.ink);
            g.pline(&[(-0.36, 0.3), (-0.56, 0.12), (-0.58, -0.22)]);
            g.pline(&[(0.36, 0.3), (0.56, 0.12), (0.58, -0.22)]);
            g.dot(-0.22, -0.08, 0.06, g.acc);
            g.dot(0.22, -0.08, 0.06, g.acc);
        }
        _ => {
            // Colisée
            g.shape(&[(-0.82, 0.72), (-0.82, -0.06), (-0.62, -0.34), (-0.32, -0.54), (0.0, -0.62), (0.32, -0.54), (0.62, -0.34), (0.82, -0.06), (0.82, 0.72)], Some(g.gold));
            for y in [-0.36f32, 0.04, 0.44] {
                for x in [-0.56f32, -0.2, 0.2, 0.56] {
                    let h = if y < -0.1 { 0.2 } else { 0.24 };
                    let arch: Vec<Pos2> = vec![
                        g.pt(x - 0.11, y + h),
                        g.pt(x - 0.11, y + 0.06),
                        g.pt(x - 0.04, y),
                        g.pt(x + 0.04, y),
                        g.pt(x + 0.11, y + 0.06),
                        g.pt(x + 0.11, y + h),
                    ];
                    g.p.add(Shape::line(arch, Stroke::new((g.w * 0.75).max(1.2), g.ink)));
                }
            }
            g.line((-0.82, 0.3), (0.82, 0.3));
            g.line((-0.82, 0.72), (0.82, 0.72));
        }
    }
}

/// Placeholder cover: Roman plaque with a medallion emblem and the game initials.
pub fn draw_emblem_cover(painter: &Painter, rect: Rect, emblem: i64, initials: &str, th: &Theme, emblem_tex: Option<&EmblemTex>) {
    let idx = emblem.rem_euclid(EMBLEM_COUNT as i64) as usize;
    if let Some(tex) = emblem_tex {
        let bg = th.raised;
        painter.rect_filled(rect, cr(4), bg);
        painter.rect_stroke(rect.shrink(1.5), cr(3), Stroke::new(1.6, th.border), StrokeKind::Inside);
        painter.rect_stroke(rect.shrink(7.0), cr(2), Stroke::new(1.0, glass(th.border, 110)), StrokeKind::Inside);

        let max_side = rect.width().min(rect.height()) * 0.72;
        let (iw, ih) = (tex.size[0].max(1) as f32, tex.size[1].max(1) as f32);
        let scale = max_side / iw.max(ih);
        let w = (iw * scale).max(1.0);
        let h = (ih * scale).max(1.0);
        let img_rect = Rect::from_center_size(rect.center(), Vec2::new(w, h));
        painter.image(
            tex.handle.id(),
            img_rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );

        // Initials plaque
        if !initials.is_empty() {
            let fs = (rect.width().min(rect.height()) * 0.10).clamp(11.0, 18.0);
            let g = painter.layout_no_wrap(initials.to_string(), f_bold(fs), th.text_dim);
            let iy = rect.bottom() - 25.0;
            let half = g.size().x / 2.0 + 12.0;
            painter.line_segment(
                [Pos2::new(rect.center().x - half, iy), Pos2::new(rect.center().x - g.size().x / 2.0 - 4.0, iy)],
                Stroke::new(1.2, glass(th.border, 130)),
            );
            painter.line_segment(
                [Pos2::new(rect.center().x + g.size().x / 2.0 + 4.0, iy), Pos2::new(rect.center().x + half, iy)],
                Stroke::new(1.2, glass(th.border, 130)),
            );
            painter.galley(Pos2::new(rect.center().x - g.size().x / 2.0, iy - g.size().y / 2.0), g, th.text_dim);
        }
        return;
    }

    let bg = th.raised;
    painter.rect_filled(rect, cr(4), bg);

    // Museum frame (double ink rule)
    painter.rect_stroke(rect.shrink(1.5), cr(3), Stroke::new(1.6, th.border), StrokeKind::Inside);
    painter.rect_stroke(rect.shrink(7.0), cr(2), Stroke::new(1.0, glass(th.border, 110)), StrokeKind::Inside);

    let min_side = rect.width().min(rect.height());
    let center = Pos2::new(rect.center().x, rect.center().y - min_side * 0.045);
    let rad = min_side * 0.34;

    // Medallion with hard shadow
    let sh_alpha = if th.dark { 120 } else { 58 };
    painter.circle_filled(center + Vec2::new(3.0, 3.0), rad, glass(th.shadow, sh_alpha));
    painter.circle_filled(center, rad, th.surface);
    painter.circle_stroke(center, rad, Stroke::new(2.2, th.border));
    painter.circle_stroke(center, rad * 0.87, Stroke::new(1.2, th.accent));
    for i in 0..24 {
        let a = i as f32 / 24.0 * std::f32::consts::TAU;
        let p = Pos2::new(center.x + a.cos() * rad * 0.935, center.y + a.sin() * rad * 0.935);
        painter.circle_filled(p, 1.6, th.border);
    }

    // Vector emblem fallback (used only if the image could not be loaded).
    draw_emblem(painter, center, rad * 0.60, idx, th, th.surface);

    // Initials plaque
    if !initials.is_empty() {
        let fs = (min_side * 0.10).clamp(11.0, 18.0);
        let g = painter.layout_no_wrap(initials.to_string(), f_bold(fs), th.text_dim);
        let iy = rect.bottom() - 25.0;
        let half = g.size().x / 2.0 + 12.0;
        painter.line_segment(
            [Pos2::new(rect.center().x - half, iy), Pos2::new(rect.center().x - g.size().x / 2.0 - 4.0, iy)],
            Stroke::new(1.2, glass(th.border, 130)),
        );
        painter.line_segment(
            [Pos2::new(rect.center().x + g.size().x / 2.0 + 4.0, iy), Pos2::new(rect.center().x + half, iy)],
            Stroke::new(1.2, glass(th.border, 130)),
        );
        painter.galley(Pos2::new(rect.center().x - g.size().x / 2.0, iy - g.size().y / 2.0), g, th.text_dim);
    }
}

/// Small square grid-picker cell used in dialogs.
/// Small square grid-picker cell used in dialogs.
pub fn draw_emblem_thumb(painter: &Painter, rect: Rect, idx: usize, th: &Theme, selected: bool, emblem_tex: Option<&EmblemTex>) {
    let bg = if selected { th.surface_strong } else { th.raised };
    painter.rect_filled(rect, cr(4), bg);
    let border = if selected { th.accent } else { th.border };
    painter.rect_stroke(rect, cr(4), Stroke::new(if selected { 2.0 } else { 1.2 }, border), StrokeKind::Inside);
    if let Some(tex) = emblem_tex {
        let max_side = rect.width().min(rect.height()) * 0.78;
        let (iw, ih) = (tex.size[0].max(1) as f32, tex.size[1].max(1) as f32);
        let scale = max_side / iw.max(ih);
        let w = (iw * scale).max(1.0);
        let h = (ih * scale).max(1.0);
        let img_rect = Rect::from_center_size(rect.center(), Vec2::new(w, h));
        painter.image(
            tex.handle.id(),
            img_rect,
            Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
        return;
    }
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.33;
    draw_emblem(painter, c, r, idx, th, bg);
}

pub struct EmblemCache {
    textures: HashMap<usize, Option<EmblemTex>>,
}

impl EmblemCache {
    pub fn new() -> Self {
        Self { textures: HashMap::new() }
    }

    pub fn texture(&mut self, ctx: &Context, emblem: i64) -> Option<EmblemTex> {
        let idx = emblem.rem_euclid(EMBLEM_COUNT as i64) as usize;
        if let Some(v) = self.textures.get(&idx) {
            return v.clone();
        }
        let bytes = EMBLEM_PNGS.get(idx).copied().unwrap_or(&[] as &[u8]);
        let tex = if bytes.is_empty() {
            None
        } else {
            load_emblem_texture(ctx, bytes)
        };
        self.textures.insert(idx, tex.clone());
        tex
    }
}
