//! The drawings, cut out of the source picture.

use crate::Result;
use image::imageops::crop_imm;
use image::{Rgba, RgbaImage};
use std::path::Path;

pub const ORANGE: [u8; 3] = [227, 88, 57];

/// The tile in the source picture. The source has black around it, softened by JPEG, so this is two
/// pixels inside the edge that was drawn.
const TILE: Tile = Tile { x: 2.0, y: 17.0, width: 1020.0, height: 988.0, radius: 188.0 };
/// The face alone, for small icons: at 48 pixels and below the whole picture turns to mush.
const FACE: (u32, u32, u32) = (195, 95, 640);

#[derive(Clone, Copy)]
pub struct Tile {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub radius: f32,
}

impl Tile {
    /// How much of a pixel lies inside, 0 to 1.
    fn covers(&self, x: u32, y: u32) -> f32 {
        let from_centre =
            |p: u32, start: f32, size: f32| (p as f32 + 0.5 - start - size / 2.0).abs() - size / 2.0;
        let dx = from_centre(x, self.x, self.width) + self.radius;
        let dy = from_centre(y, self.y, self.height) + self.radius;
        let distance = dx.max(0.0).hypot(dy.max(0.0)) + dx.max(dy).min(0.0) - self.radius;
        (0.5 - distance).clamp(0.0, 1.0)
    }
}

/// One drawing: the picture on orange to its square edges, and the rounded tile to cut from it.
pub struct Mark {
    pub square: RgbaImage,
    pub tile: Tile,
}

impl Mark {
    /// The largest square inside the tile, so the drawing reaches the bottom edge.
    pub fn filled(&self) -> RgbaImage {
        let Tile { x, y, width, height, .. } = self.tile;
        let edge = width.min(height);
        crop_imm(&self.square, (x + (width - edge) / 2.0) as u32, y as u32, edge as u32, edge as u32)
            .to_image()
    }

    pub fn rounded(&self) -> RgbaImage {
        let mut out = self.square.clone();
        for (x, y, pixel) in out.enumerate_pixels_mut() {
            // The colour under the clear part stays orange, so shrinking leaves no dark edge.
            pixel.0[3] = (self.tile.covers(x, y) * 255.0).round() as u8;
        }
        out
    }
}

/// The two drawings in the source picture: the whole of it, and the face.
pub fn load(source: &Path) -> Result<(Mark, Mark)> {
    let mut whole = image::open(source)?.to_rgba8();
    if whole.dimensions() != (1024, 1024) {
        return Err("the tile and face positions are for a 1024 x 1024 source".into());
    }
    for (x, y, pixel) in whole.enumerate_pixels_mut() {
        if TILE.covers(x, y) < 1.0 {
            *pixel = Rgba([ORANGE[0], ORANGE[1], ORANGE[2], 255]);
        }
    }
    let (x, y, size) = FACE;
    let edge = size as f32;
    let face = Mark {
        square: crop_imm(&whole, x, y, size, size).to_image(),
        tile: Tile { x: 0.0, y: 0.0, width: edge, height: edge, radius: edge * 0.185 },
    };
    Ok((Mark { square: whole, tile: TILE }, face))
}
