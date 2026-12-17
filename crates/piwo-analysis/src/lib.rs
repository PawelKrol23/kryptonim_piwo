//! Algorytmy biometryczne na własnych typach wejściowych: Binary Mask, Preprocessing,
//! Segmentation, Component, Thinning, Crossing Number, Feature Point, Descriptor,
//! Map Similarity, Route, IoU.
//!
//! Nie zna `LevelMap` i nie zależy od innych crate'ów workspace. Wszystkie algorytmy są
//! napisane ręcznie, bez bibliotek do przetwarzania obrazu.

#![forbid(unsafe_code)]

mod component;
mod error;
mod image;
mod mask;
mod preprocessing;
mod segmentation;
pub mod testing;

pub use component::{Component, Connectivity, label_components};
pub use error::AnalysisError;
pub use image::{GrayImage, RgbImage};
pub use mask::{BinaryMask, MaskTransform};
pub use preprocessing::{PreprocessingSettings, median_filter_3x3, preprocess, to_grayscale};
pub use segmentation::{Foreground, SegmentationSettings, Threshold, otsu_threshold, segment};
