// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Filename tokens marking non-regular font faces.

/// Filename tokens that mark a non-regular (bold, italic, condensed, ...) face.
pub(in crate::discovery) const NON_REGULAR: [&str; 10] = [
    "bold",
    "italic",
    "oblique",
    "black",
    "thin",
    "light",
    "medium",
    "extra",
    "semi",
    "condensed",
];
