// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Grapheme-cluster iteration over UI text using swash's Unicode segmentation.

mod iterator;
mod regional;
mod split;
mod tokens;

pub use iterator::Graphemes;
pub use split::graphemes;
