//! Wersjonowany format pliku Level Map, indeks Map Library, eksport Analysis Result,
//! dekodowanie obrazów do surowego bufora RGB8.

#![forbid(unsafe_code)]

mod image_import;

pub use image_import::{ImageImportError, decode_image, read_image};
