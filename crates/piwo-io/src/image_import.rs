//! Decoding PNG/JPEG files into raw RGB8 buffers (`PIWO01`).
//!
//! The `image` crate only decodes the file; all image processing lives in `piwo-analysis`.

use std::path::Path;

use piwo_analysis::{AnalysisError, RgbImage};
use thiserror::Error;

/// Errors returned when reading or decoding an image file.
#[derive(Debug, Error)]
pub enum ImageImportError {
    /// The file could not be read.
    #[error("failed to read image file: {0}")]
    Io(#[from] std::io::Error),

    /// The bytes are not a valid PNG or JPEG image.
    #[error("file is not a valid PNG or JPEG image: {0}")]
    Decode(String),

    /// The decoded image has invalid dimensions.
    #[error("decoded image is invalid: {0}")]
    InvalidImage(#[from] AnalysisError),
}

/// Decodes file bytes (format detected from the header) into RGB8. The alpha channel is
/// dropped and pixels keep the original resolution.
pub fn decode_image(bytes: &[u8]) -> Result<RgbImage, ImageImportError> {
    let decoded =
        image::load_from_memory(bytes).map_err(|err| ImageImportError::Decode(err.to_string()))?;
    let rgb = decoded.into_rgb8();
    let (width, height) = rgb.dimensions();
    Ok(RgbImage::new(width, height, rgb.into_raw())?)
}

/// Reads and decodes an image file.
pub fn read_image(path: &Path) -> Result<RgbImage, ImageImportError> {
    let bytes = std::fs::read(path)?;
    decode_image(&bytes)
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    fn png_bytes(width: u32, height: u32, pixels: Vec<u8>) -> Vec<u8> {
        let img = image::RgbImage::from_raw(width, height, pixels).expect("buffer size");
        let mut out = Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png)
            .expect("PNG encoding");
        out.into_inner()
    }

    #[test]
    fn decodes_png_to_raw_rgb_at_original_resolution() {
        let pixels = vec![
            255, 0, 0, 0, 255, 0, 0, 0, 255, //
            10, 20, 30, 40, 50, 60, 70, 80, 90,
        ];
        let img = decode_image(&png_bytes(3, 2, pixels.clone())).unwrap();
        assert_eq!((img.width(), img.height()), (3, 2));
        assert_eq!(img.data(), pixels.as_slice());
    }

    #[test]
    fn garbage_and_empty_bytes_give_decode_error() {
        assert!(matches!(
            decode_image(b"not an image"),
            Err(ImageImportError::Decode(_))
        ));
        assert!(matches!(
            decode_image(&[]),
            Err(ImageImportError::Decode(_))
        ));
    }

    #[test]
    fn truncated_png_gives_decode_error() {
        let mut bytes = png_bytes(4, 4, vec![7; 48]);
        bytes.truncate(bytes.len() / 2);
        assert!(matches!(
            decode_image(&bytes),
            Err(ImageImportError::Decode(_))
        ));
    }

    #[test]
    fn read_image_reads_file_and_reports_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sketch.png");
        std::fs::write(&path, png_bytes(1, 1, vec![1, 2, 3])).unwrap();
        assert_eq!(read_image(&path).unwrap().pixel(0, 0), Some([1, 2, 3]));

        let missing = dir.path().join("missing.png");
        assert!(matches!(read_image(&missing), Err(ImageImportError::Io(_))));
    }
}
