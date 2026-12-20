use std::collections::{HashMap, HashSet};
use std::path::Path;

use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use image::imageops::FilterType;

const THUMB: u32 = 300;

/// Small in-memory cache of cover textures (300x300 max), loaded on demand.
pub struct CoverCache {
    textures: HashMap<i64, (String, Option<TextureHandle>)>,
}

impl CoverCache {
    pub fn new() -> Self {
        Self {
            textures: HashMap::new(),
        }
    }

    pub fn texture(&mut self, ctx: &Context, game_id: i64, path: Option<&str>) -> Option<TextureHandle> {
        let key = path.unwrap_or("").to_string();
        if let Some((p, tex)) = self.textures.get(&game_id) {
            if *p == key {
                return tex.clone();
            }
        }
        let tex = load_cover(ctx, game_id, path);
        self.textures.insert(game_id, (key, tex.clone()));
        tex
    }

    pub fn retain(&mut self, ids: &HashSet<i64>) {
        self.textures.retain(|id, _| ids.contains(id));
    }

    /// Drop a cached cover so it is reloaded on next use.
    pub fn invalidate(&mut self, game_id: i64) {
        self.textures.remove(&game_id);
    }
}

fn load_cover(ctx: &Context, game_id: i64, path: Option<&str>) -> Option<TextureHandle> {
    let path = path?;
    if path.is_empty() || !Path::new(path).exists() {
        return None;
    }
    let img = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let (w, h) = (img.width(), img.height());
    if w == 0 || h == 0 {
        return None;
    }
    // Fit the image inside a square without cropping it.
    let scale = (THUMB as f32 / w.max(h) as f32).min(1.0);
    let nw = ((w as f32 * scale).round() as u32).max(1);
    let nh = ((h as f32 * scale).round() as u32).max(1);
    let resized = img.resize_exact(nw, nh, FilterType::Triangle).to_rgba8();
    let ox = (THUMB - nw) / 2;
    let oy = (THUMB - nh) / 2;
    let mut buf = vec![0u8; (THUMB * THUMB * 4) as usize];
    for y in 0..nh {
        for x in 0..nw {
            let src = ((y * nw + x) * 4) as usize;
            let dst = (((y + oy) * THUMB + (x + ox)) * 4) as usize;
            buf[dst..dst + 4].copy_from_slice(&resized.as_raw()[src..src + 4]);
        }
    }
    let image = ColorImage::from_rgba_unmultiplied([THUMB as usize, THUMB as usize], &buf);
    Some(ctx.load_texture(format!("velox-cover-{game_id}"), image, TextureOptions::LINEAR))
}
