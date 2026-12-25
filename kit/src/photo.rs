//! Cuts the portrait to a square and saves it at the two sizes the page needs.

use crate::Result;
use image::{codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage};
use serde::Deserialize;
use std::{fs::File, io::BufWriter, path::Path};

#[derive(Deserialize, Clone, Copy)]
pub struct Crop {
    pub crop_x: u32,
    pub crop_y: u32,
    pub crop_size: u32,
}

impl Crop {
    /// Keeps the square inside the picture, however the numbers were typed.
    pub fn fit(self, width: u32, height: u32) -> Crop {
        let size = self.crop_size.clamp(1, width.min(height));
        Crop { crop_x: self.crop_x.min(width - size), crop_y: self.crop_y.min(height - size), crop_size: size }
    }
}

pub fn build(source: &Path, crop: &Crop) -> Result<()> {
    let photo = image::open(source).map_err(|e| format!("{}: {e}", source.display()))?;
    let c = crop.fit(photo.width(), photo.height());
    let square = photo.crop_imm(c.crop_x, c.crop_y, c.crop_size, c.crop_size);
    save(&square, c.crop_size.clamp(560, 920), 88, "static/img/portrait.jpg")?;
    save(&square, 96, 86, "static/img/portrait-small.jpg")
}

fn save(photo: &DynamicImage, size: u32, quality: u8, path: &str) -> Result<()> {
    let small = photo.resize_exact(size, size, FilterType::Lanczos3).to_rgb8();
    let out = BufWriter::new(File::create(path)?);
    JpegEncoder::new_with_quality(out, quality).encode_image(&small)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crop_never_leaves_the_picture() {
        let c = Crop { crop_x: 700, crop_y: 10, crop_size: 5000 }.fit(800, 600);
        assert_eq!((c.crop_x, c.crop_y, c.crop_size), (200, 0, 600));
    }
}
