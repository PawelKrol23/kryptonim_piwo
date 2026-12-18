//! `BinaryMask`, `MaskPolarity`, `BoundaryConvention`, `CoordinateTransform`, and `mask_from_ascii`.

use serde::{Deserialize, Serialize};

use crate::error::AnalysisError;

/// Meaning assigned to foreground value `1` in a `BinaryMask`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum MaskPolarity {
    /// `1` represents occupied terrain, `0` represents `Background` (free space).
    Terrain,
    /// `1` represents free space, `0` represents `Background` (occupied terrain).
    FreeSpace,
}

/// Convention used for reading neighbors outside `BinaryMask` bounds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum BoundaryConvention {
    /// Pixels outside `0 <= x < width` and `0 <= y < height` are treated as `0`.
    #[default]
    ZeroPadding,
}

#[derive(Debug, Clone, Copy, Deserialize)]
struct RawCoordinateTransform {
    offset_x: u32,
    offset_y: u32,
    scale: u32,
}

/// Mapping from `BinaryMask` coordinates back to source document coordinates.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(try_from = "RawCoordinateTransform")]
pub struct CoordinateTransform {
    offset_x: u32,
    offset_y: u32,
    scale: u32,
}

impl CoordinateTransform {
    /// Identity transform (`offset = (0, 0)`, `scale = 1`).
    pub const IDENTITY: Self = Self {
        offset_x: 0,
        offset_y: 0,
        scale: 1,
    };

    /// Creates a validated `CoordinateTransform` (`scale >= 1`).
    pub const fn new(offset_x: u32, offset_y: u32, scale: u32) -> Result<Self, AnalysisError> {
        if scale == 0 {
            return Err(AnalysisError::InvalidScale { scale });
        }
        Ok(Self {
            offset_x,
            offset_y,
            scale,
        })
    }

    /// Horizontal offset in document coordinates.
    #[must_use]
    pub const fn offset_x(self) -> u32 {
        self.offset_x
    }

    /// Vertical offset in document coordinates.
    #[must_use]
    pub const fn offset_y(self) -> u32 {
        self.offset_y
    }

    /// Pixels per document cell (`>= 1`; `1` for direct grid conversion).
    #[must_use]
    pub const fn scale(self) -> u32 {
        self.scale
    }

    /// Maps mask coordinates `(x, y)` into source document coordinates.
    #[must_use]
    pub const fn to_document_coords(self, x: u32, y: u32) -> (u32, u32) {
        (
            self.offset_x.saturating_add(x / self.scale),
            self.offset_y.saturating_add(y / self.scale),
        )
    }
}

impl Default for CoordinateTransform {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl TryFrom<RawCoordinateTransform> for CoordinateTransform {
    type Error = AnalysisError;

    fn try_from(raw: RawCoordinateTransform) -> Result<Self, Self::Error> {
        Self::new(raw.offset_x, raw.offset_y, raw.scale)
    }
}

#[derive(Debug, Deserialize)]
struct RawBinaryMask {
    width: u32,
    height: u32,
    values: Vec<u8>,
    #[serde(default)]
    transform: CoordinateTransform,
}

/// Immutable-by-default `0`/`1` matrix stored in row-major order (`y * width + x`).
///
/// Value `1` denotes the analyzed foreground object and `0` denotes `Background`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "RawBinaryMask")]
pub struct BinaryMask {
    width: u32,
    height: u32,
    values: Vec<u8>,
    transform: CoordinateTransform,
}

impl BinaryMask {
    /// Creates a `BinaryMask` from a row-major `0`/`1` buffer.
    pub fn new(width: u32, height: u32, values: Vec<u8>) -> Result<Self, AnalysisError> {
        let expected = checked_cell_count(width, height)?;
        if values.len() != expected {
            return Err(AnalysisError::BufferLengthMismatch {
                expected,
                actual: values.len(),
            });
        }
        if let Some(&invalid) = values.iter().find(|&&v| v > 1) {
            return Err(AnalysisError::InvalidMaskValue { value: invalid });
        }

        Ok(Self {
            width,
            height,
            values,
            transform: CoordinateTransform::IDENTITY,
        })
    }

    /// Constructor for algorithms that guarantee a valid buffer length and `0`/`1` values.
    pub(crate) fn from_valid(width: u32, height: u32, values: Vec<u8>) -> Self {
        debug_assert_eq!(values.len(), width as usize * height as usize);
        debug_assert!(values.iter().all(|&v| v <= 1));
        Self {
            width,
            height,
            values,
            transform: CoordinateTransform::IDENTITY,
        }
    }

    /// Creates an all-background (`0`) mask of size `width x height`.
    pub fn zeros(width: u32, height: u32) -> Result<Self, AnalysisError> {
        let len = checked_cell_count(width, height)?;
        Ok(Self {
            width,
            height,
            values: vec![0; len],
            transform: CoordinateTransform::IDENTITY,
        })
    }

    /// Creates an all-foreground (`1`) mask of size `width x height`.
    pub fn ones(width: u32, height: u32) -> Result<Self, AnalysisError> {
        let len = checked_cell_count(width, height)?;
        Ok(Self {
            width,
            height,
            values: vec![1; len],
            transform: CoordinateTransform::IDENTITY,
        })
    }

    /// Attaches a `CoordinateTransform` relating mask cells to source document coordinates.
    #[must_use]
    pub const fn with_transform(mut self, transform: CoordinateTransform) -> Self {
        self.transform = transform;
        self
    }

    /// Mask width in pixels/cells (`> 0`).
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Mask height in pixels/cells (`> 0`).
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Coordinate transformation back to source document space.
    #[must_use]
    pub const fn transform(&self) -> CoordinateTransform {
        self.transform
    }

    /// Raw `0`/`1` slice in row-major order (`y * width + x`).
    #[must_use]
    pub fn values(&self) -> &[u8] {
        &self.values
    }

    /// Reads the `0`/`1` value at `(x, y)`, returning `AnalysisError::OutOfBounds` if outside.
    pub fn get(&self, x: u32, y: u32) -> Result<u8, AnalysisError> {
        let idx = self.index_of(x, y)?;
        Ok(self.values[idx])
    }

    /// Reads `(x, y)` using `ZeroPadding` outside `0 <= x < width` and `0 <= y < height`.
    #[must_use]
    pub fn get_zero_padded(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 {
            return 0;
        }
        let Ok(ux) = u32::try_from(x) else {
            return 0;
        };
        let Ok(uy) = u32::try_from(y) else {
            return 0;
        };
        if ux >= self.width || uy >= self.height {
            return 0;
        }
        let idx = (uy as usize) * (self.width as usize) + (ux as usize);
        self.values[idx]
    }

    /// Sets the value at `(x, y)` to `1` (`true`) or `0` (`false`).
    pub fn set(&mut self, x: u32, y: u32, foreground: bool) -> Result<(), AnalysisError> {
        let idx = self.index_of(x, y)?;
        self.values[idx] = u8::from(foreground);
        Ok(())
    }

    /// Number of foreground (`1`) entries in the mask.
    #[must_use]
    pub fn foreground_count(&self) -> usize {
        self.values.iter().filter(|&&v| v == 1).count()
    }

    /// Returns `true` if every entry is `0` (`Background`).
    #[must_use]
    pub fn is_empty_foreground(&self) -> bool {
        self.values.iter().all(|&v| v == 0)
    }

    /// Returns `true` if every entry is `1`.
    #[must_use]
    pub fn is_full_foreground(&self) -> bool {
        self.values.iter().all(|&v| v == 1)
    }

    /// Returns `true` if `(x, y)` lies on the outer border of the mask (`x == 0`, `y == 0`,
    /// `x == width - 1`, or `y == height - 1`).
    #[must_use]
    pub const fn is_at_boundary(&self, x: u32, y: u32) -> bool {
        x == 0 || y == 0 || x + 1 == self.width || y + 1 == self.height
    }

    /// Formats the mask as multiline ASCII (`#` = `1`, `.` = `0`).
    #[must_use]
    pub fn to_ascii(&self) -> String {
        let w = self.width as usize;
        let h = self.height as usize;
        let mut out = String::with_capacity((w + 1) * h);
        for row in 0..h {
            if row > 0 {
                out.push('\n');
            }
            let start = row * w;
            for &val in &self.values[start..start + w] {
                out.push(if val == 1 { '#' } else { '.' });
            }
        }
        out
    }

    const fn index_of(&self, x: u32, y: u32) -> Result<usize, AnalysisError> {
        if x >= self.width || y >= self.height {
            return Err(AnalysisError::OutOfBounds {
                x,
                y,
                width: self.width,
                height: self.height,
            });
        }
        Ok((y as usize) * (self.width as usize) + (x as usize))
    }
}

impl TryFrom<RawBinaryMask> for BinaryMask {
    type Error = AnalysisError;

    fn try_from(raw: RawBinaryMask) -> Result<Self, Self::Error> {
        Ok(Self::new(raw.width, raw.height, raw.values)?.with_transform(raw.transform))
    }
}

/// Parses a rectangular ASCII grid (`#` = `1`, `.` = `0`) into a `BinaryMask`.
///
/// Leading and trailing blank lines are ignored, and horizontal whitespace around each row
/// is trimmed so multi-line string literals in tests stay readable.
pub fn mask_from_ascii(ascii: &str) -> Result<BinaryMask, AnalysisError> {
    let rows: Vec<&str> = ascii
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();

    if rows.is_empty() {
        return Err(AnalysisError::InvalidAsciiMask(
            "mask contains no non-empty rows".to_owned(),
        ));
    }

    let width_usize = rows[0].chars().count();
    if width_usize == 0 {
        return Err(AnalysisError::InvalidAsciiMask(
            "first row is empty".to_owned(),
        ));
    }

    let width = u32::try_from(width_usize)
        .map_err(|_| AnalysisError::InvalidAsciiMask("row width overflows u32".to_owned()))?;
    let height = u32::try_from(rows.len())
        .map_err(|_| AnalysisError::InvalidAsciiMask("row count overflows u32".to_owned()))?;

    let total = checked_cell_count(width, height)?;
    let mut values = Vec::with_capacity(total);

    for (row_idx, row) in rows.iter().enumerate() {
        let mut col_count = 0usize;
        for ch in row.chars() {
            match ch {
                '#' => values.push(1),
                '.' => values.push(0),
                other => {
                    return Err(AnalysisError::InvalidAsciiMask(format!(
                        "unexpected character '{other}' at row {row_idx} (expected '#' or '.')"
                    )));
                }
            }
            col_count += 1;
        }
        if col_count != width_usize {
            return Err(AnalysisError::InvalidAsciiMask(format!(
                "row {row_idx} has width {col_count}, expected {width_usize}"
            )));
        }
    }

    BinaryMask::new(width, height, values)
}

fn checked_cell_count(width: u32, height: u32) -> Result<usize, AnalysisError> {
    if width == 0 || height == 0 {
        return Err(AnalysisError::InvalidDimensions { width, height });
    }
    let w =
        usize::try_from(width).map_err(|_| AnalysisError::InvalidDimensions { width, height })?;
    let h =
        usize::try_from(height).map_err(|_| AnalysisError::InvalidDimensions { width, height })?;
    w.checked_mul(h)
        .ok_or(AnalysisError::InvalidDimensions { width, height })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ascii_round_trip_and_zero_padding_work() {
        let raw = "
            #..
            .#.
            ..#
        ";
        let mask = mask_from_ascii(raw).unwrap();
        assert_eq!(mask.width(), 3);
        assert_eq!(mask.height(), 3);
        assert_eq!(mask.foreground_count(), 3);
        assert_eq!(mask.to_ascii(), "#..\n.#.\n..#");

        assert_eq!(mask.get_zero_padded(-1, 0), 0);
        assert_eq!(mask.get_zero_padded(0, -1), 0);
        assert_eq!(mask.get_zero_padded(3, 2), 0);
        assert_eq!(mask.get_zero_padded(1, 1), 1);

        assert!(mask.is_at_boundary(0, 0));
        assert!(mask.is_at_boundary(2, 1));
        assert!(!mask.is_at_boundary(1, 1));
    }

    #[test]
    fn rejects_invalid_ascii_and_invalid_dimensions() {
        assert!(mask_from_ascii("   \n  ").is_err());
        assert!(mask_from_ascii("#.\n#..").is_err());
        assert!(mask_from_ascii("#x\n..").is_err());
        assert_eq!(
            BinaryMask::zeros(0, 5),
            Err(AnalysisError::InvalidDimensions {
                width: 0,
                height: 5
            })
        );
        assert_eq!(
            BinaryMask::new(2, 2, vec![0, 2, 0, 1]),
            Err(AnalysisError::InvalidMaskValue { value: 2 })
        );
    }
}
