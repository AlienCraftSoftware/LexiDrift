//! The two pictures behind the installer's pages. Windows Installer takes them only as BMP, in these sizes.

use crate::{Done, Job};
use image::imageops::{self, FilterType};
use image::{DynamicImage, Rgb, RgbImage, Rgba, RgbaImage};
use std::path::Path;

/// `bg` and `surface` of `docs/brand/style.md`, light.
const PAGE: Rgba<u8> = Rgba([0xF7, 0xF3, 0xEC, 255]);
const SIDE: Rgba<u8> = Rgba([0xEF, 0xE9, 0xDF, 255]);

pub fn write(job: &Job) -> Done {
    let logo = image::open(job.logo("logo-512.png"))?;

    let mut first = RgbaImage::from_pixel(493, 312, PAGE);
    imageops::overlay(&mut first, &RgbaImage::from_pixel(164, 312, SIDE), 0, 0);
    put(&mut first, &logo, 116, 24, 24);
    save(first, &job.work.join("first.bmp"))?;

    let mut top = RgbaImage::from_pixel(493, 58, PAGE);
    put(&mut top, &logo, 44, 440, 7);
    save(top, &job.work.join("top.bmp"))
}

fn put(page: &mut RgbaImage, logo: &DynamicImage, size: u32, x: i64, y: i64) {
    imageops::overlay(page, &logo.resize(size, size, FilterType::Lanczos3).to_rgba8(), x, y);
}

fn save(page: RgbaImage, file: &Path) -> Done {
    let mut solid = RgbImage::new(page.width(), page.height());
    for (to, from) in solid.pixels_mut().zip(page.pixels()) {
        *to = Rgb([from[0], from[1], from[2]]);
    }
    Ok(solid.save(file)?)
}
