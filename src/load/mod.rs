// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Pixel-size validation and bounded font-file loading into owned font bytes.

mod file;
mod limits;
mod loaded;
mod validate;

#[cfg(test)]
mod tests;

pub(crate) use file::load_font;
pub use limits::{MAX_FONT_BYTES, MAX_PX_SIZE};
pub(crate) use loaded::LoadedFont;
pub(crate) use validate::validate_size;
