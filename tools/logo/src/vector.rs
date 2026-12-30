//! The drawing as vector shapes, and vector shapes as pixels.

use crate::Result;
use crate::mark::{Mark, ORANGE, Tile};
use image::imageops::{FilterType, resize};
use resvg::{tiny_skia, usvg};
use vtracer::{Color, ColorImage, Config};

const CREAM: [u8; 3] = [254, 250, 240];
const INK: [u8; 3] = [12, 10, 10];

/// Real vector shapes in three flat colours.
pub fn trace(mark: &Mark) -> Result<String> {
    const ZOOM: u32 = 3;
    let size = mark.square.width();
    let big = resize(&mark.square, size * ZOOM, size * ZOOM, FilterType::CatmullRom);
    let flat = big.pixels().flat_map(|p| {
        let [r, g, b] = nearest(p.0);
        [r, g, b, 255]
    });
    let picture =
        ColorImage { pixels: flat.collect(), width: big.width() as usize, height: big.height() as usize };
    let config = Config {
        filter_speckle: 4,
        palette: [ORANGE, CREAM, INK].map(|[r, g, b]| Color::new(r, g, b)).to_vec(),
        path_precision: Some(0),
        ..Config::default()
    };
    let traced = config.build()?.to_svg(&picture)?;
    let start = traced.find("<svg").ok_or("no svg")?;
    let body = start + traced[start..].find('>').ok_or("no svg body")? + 1;
    let end = traced.rfind("</svg>").ok_or("no svg end")?;
    let (Tile { x, y, width, height, radius }, scale) = (mark.tile, 1.0 / ZOOM as f32);
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {size} {size}\" role=\"img\" \
         aria-label=\"LexiDrift\">\n<clipPath id=\"tile\"><rect x=\"{x}\" y=\"{y}\" width=\"{width}\" \
         height=\"{height}\" rx=\"{radius}\"/></clipPath>\n<g clip-path=\"url(#tile)\">\
         <g transform=\"scale({scale})\">{}</g></g>\n</svg>\n",
        &traced[body..end]
    ))
}
/// The flat colour closest to a pixel. Grey shading may only become ink or cream: orange lies between
/// them, so plain distance would put orange specks in the fur.
fn nearest([r, g, b, _]: [u8; 4]) -> [u8; 3] {
    const LEAST_COLOUR: u8 = 60;
    let colourful = r.saturating_sub(b) >= LEAST_COLOUR;
    let distance = |c: &[u8; 3]| -> i32 {
        [r, g, b].iter().zip(c).map(|(&a, &b)| (i32::from(a) - i32::from(b)).pow(2)).sum()
    };
    let flat = if colourful { &[INK, CREAM, ORANGE][..] } else { &[INK, CREAM] };
    *flat.iter().min_by_key(|c| distance(c)).expect("there are always two colours")
}

/// For sizes larger than the source, where stretching pixels would blur.
pub fn draw(svg: &str, size: u32) -> Result<tiny_skia::Pixmap> {
    let tree = usvg::Tree::from_str(svg, &usvg::Options::default(), &usvg::Resolvers::default())?;
    let mut picture = tiny_skia::Pixmap::new(size, size).ok_or("size is zero")?;
    let scale = size as f32 / tree.size().width();
    resvg::render(&tree, tiny_skia::Transform::from_scale(scale, scale), &mut picture.as_mut());
    Ok(picture)
}
