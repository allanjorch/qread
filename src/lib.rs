//! Decode one or more QR codes from an image.

use image::{DynamicImage, ImageError};
use serde::Serialize;
use std::path::Path;
use thiserror::Error;

/// A single decoded QR code found in an image.
#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct QrHit {
    /// Decoded payload (UTF-8 when possible; otherwise lossy).
    pub data: String,
    /// QR version number (1–40), when available.
    pub version: Option<u32>,
    /// ECC level: 0=L, 1=M, 2=Q, 3=H, when available.
    pub ecc_level: Option<u16>,
    /// Bounding quadrilateral corners: top-left, top-right, bottom-right, bottom-left.
    pub bounds: Option<[[i32; 2]; 4]>,
}

#[derive(Debug, Error)]
pub enum QreadError {
    #[error("failed to open image {path}: {source}")]
    OpenImage {
        path: String,
        #[source]
        source: ImageError,
    },
    #[error("failed to read image: {0}")]
    Image(#[from] ImageError),
}

/// Load an image from disk and decode all QR codes found in it.
pub fn decode_path(path: &Path) -> Result<Vec<QrHit>, QreadError> {
    let img = image::open(path).map_err(|source| QreadError::OpenImage {
        path: path.display().to_string(),
        source,
    })?;
    Ok(decode_image(&img))
}

/// Decode all QR codes found in an in-memory image.
pub fn decode_image(img: &DynamicImage) -> Vec<QrHit> {
    let luma = img.to_luma8();
    let mut prepared = rqrr::PreparedImage::prepare(luma);
    let grids = prepared.detect_grids();

    let mut hits = Vec::with_capacity(grids.len());
    for grid in grids {
        let bounds = Some([
            [grid.bounds[0].x, grid.bounds[0].y],
            [grid.bounds[1].x, grid.bounds[1].y],
            [grid.bounds[2].x, grid.bounds[2].y],
            [grid.bounds[3].x, grid.bounds[3].y],
        ]);

        match grid.decode() {
            Ok((meta, content)) => {
                hits.push(QrHit {
                    data: content,
                    version: Some(meta.version.0 as u32),
                    ecc_level: Some(meta.ecc_level),
                    bounds,
                });
            }
            Err(_) => {
                // Detected a grid but could not decode payload; still report location.
                hits.push(QrHit {
                    data: String::new(),
                    version: None,
                    ecc_level: None,
                    bounds,
                });
            }
        }
    }
    hits
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Luma, Rgb};
    use qrcode::QrCode;

    fn qr_image(payload: &str) -> DynamicImage {
        let code = QrCode::new(payload.as_bytes()).expect("encode QR");
        let img = code
            .render::<Luma<u8>>()
            .quiet_zone(true)
            .module_dimensions(8, 8)
            .build();
        DynamicImage::ImageLuma8(img)
    }

    #[test]
    fn decodes_single_qr() {
        let img = qr_image("https://example.com/qread");
        let hits = decode_image(&img);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].data, "https://example.com/qread");
        assert!(hits[0].version.is_some());
        assert!(hits[0].bounds.is_some());
    }

    #[test]
    fn decodes_two_side_by_side_qrs() {
        let left = qr_image("LEFT-PAYLOAD");
        let right = qr_image("RIGHT-PAYLOAD");
        let left_rgb = left.to_rgb8();
        let right_rgb = right.to_rgb8();
        assert_eq!(left_rgb.height(), right_rgb.height());

        let gap = 40u32;
        let w = left_rgb.width() + gap + right_rgb.width();
        let h = left_rgb.height();
        let mut canvas = image::RgbImage::from_pixel(w, h, Rgb([255, 255, 255]));

        for y in 0..h {
            for x in 0..left_rgb.width() {
                canvas.put_pixel(x, y, *left_rgb.get_pixel(x, y));
            }
            for x in 0..right_rgb.width() {
                canvas.put_pixel(left_rgb.width() + gap + x, y, *right_rgb.get_pixel(x, y));
            }
        }

        let hits = decode_image(&DynamicImage::ImageRgb8(canvas));
        let mut payloads: Vec<_> = hits.iter().map(|h| h.data.as_str()).collect();
        payloads.sort_unstable();
        assert_eq!(payloads, vec!["LEFT-PAYLOAD", "RIGHT-PAYLOAD"]);
    }

    #[test]
    fn empty_on_blank_image() {
        let blank = DynamicImage::ImageLuma8(image::GrayImage::from_pixel(64, 64, Luma([255])));
        assert!(decode_image(&blank).is_empty());
    }
}
