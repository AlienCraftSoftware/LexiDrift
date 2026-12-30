//! Writing pictures to disk.

use crate::Result;
use image::codecs::ico::{IcoEncoder, IcoFrame};
use image::codecs::png::{CompressionType, FilterType as PngFilter, PngEncoder};
use image::imageops::{FilterType, resize};
use image::{ExtendedColorType, ImageEncoder, RgbaImage};
use std::fs;
use std::path::Path;

pub fn shrink(picture: &RgbaImage, size: u32) -> RgbaImage {
    if picture.width() == size { picture.clone() } else { resize(picture, size, size, FilterType::Lanczos3) }
}

pub fn save(path: &Path, picture: &RgbaImage) -> Result<()> {
    let file = std::io::BufWriter::new(fs::File::create(path)?);
    PngEncoder::new_with_quality(file, CompressionType::Best, PngFilter::Adaptive).write_image(
        picture,
        picture.width(),
        picture.height(),
        ExtendedColorType::Rgba8,
    )?;
    Ok(())
}

pub fn ico(path: &Path, picture: &RgbaImage, sizes: &[u32]) -> Result<()> {
    let frames = sizes
        .iter()
        .map(|&size| IcoFrame::as_png(&shrink(picture, size), size, size, ExtendedColorType::Rgba8))
        .collect::<image::ImageResult<Vec<_>>>()?;
    IcoEncoder::new(fs::File::create(path)?).encode_images(&frames)?;
    Ok(())
}
