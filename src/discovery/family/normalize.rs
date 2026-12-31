// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Case- and separator-insensitive family name normalization.

/// Lowercases alphanumerics and drops separators, bounded to `max_chars` input.
pub(in crate::discovery) fn normalize_name(value: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for ch in value.chars().take(max_chars) {
        if ch.is_alphanumeric() {
            for lower in ch.to_lowercase() {
                out.push(lower);
            }
        }
    }
    out
}
