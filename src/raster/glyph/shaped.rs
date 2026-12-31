// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Positioned shaped glyph record.

/// One positioned glyph produced by shaping a cluster.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShapedGlyph {
    /// Swash glyph identifier.
    pub(crate) glyph_id: u16,
    /// Horizontal offset relative to the current pen position.
    pub(crate) x: f32,
    /// Vertical offset in swash's y-up baseline coordinates.
    pub(crate) y: f32,
    /// Pen advance after this glyph.
    pub(crate) advance: f32,
    /// Whether shaping attached this glyph as a combining mark.
    pub(crate) is_mark: bool,
}
