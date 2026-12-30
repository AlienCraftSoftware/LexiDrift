//! Makes every logo file in `docs/brand/logo` from `source.jpeg`:
//! `cargo run --release -p lexidrift-logo`

mod files;
mod mark;
mod vector;

use files::{ico, save, shrink};
use std::error::Error;
use std::fs;
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn main() -> Result<()> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/brand/logo");
    let (full, face) = mark::load(&dir.join("source.jpeg"))?;
    for folder in ["svg", "png", "icons"] {
        fs::create_dir_all(dir.join(folder))?;
    }
    let (full_round, face_round) = (full.rounded(), face.rounded());
    for size in [64, 96, 128, 192, 256, 512, 1024] {
        save(&dir.join(format!("png/logo-{size}.png")), &shrink(&full_round, size))?;
    }
    for size in [16, 24, 32, 48, 64, 128, 256, 512] {
        save(&dir.join(format!("png/logo-face-{size}.png")), &shrink(&face_round, size))?;
    }
    for (name, mark) in [("logo", &full), ("logo-face", &face)] {
        let svg = vector::trace(mark)?;
        fs::write(dir.join(format!("svg/{name}.svg")), &svg)?;
        // Larger than the source, so it is drawn from the vector instead of stretching pixels.
        vector::draw(&svg, 2048)?.save_png(dir.join(format!("png/{name}-2048.png")))?;
    }

    // Phones cut their own shape, so these have no clear corners.
    save(&dir.join("icons/apple-touch-icon.png"), &shrink(&face.square, 180))?;
    for size in [192, 512] {
        save(&dir.join(format!("icons/maskable-{size}.png")), &shrink(&full.filled(), size))?;
    }
    ico(&dir.join("icons/favicon.ico"), &face_round, &[16, 32, 48])?;
    ico(&dir.join("icons/app.ico"), &face_round, &[16, 24, 32, 48, 64, 128, 256])?;
    Ok(())
}
