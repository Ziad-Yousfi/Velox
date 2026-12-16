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
    let side = w.min(h);
    let x = (w - side) / 2;
    let y = (h - side) / 2;
    let rgba = img
        .crop_imm(x, y, side, side)
        .resize_exact(THUMB, THUMB, FilterType::Triangle)
        .to_rgba8();
    let image = ColorImage::from_rgba_unmultiplied([THUMB as usize, THUMB as usize], rgba.as_raw());
    Some(ctx.load_texture(format!("velox-cover-{game_id}"), image, TextureOptions::LINEAR))
}
