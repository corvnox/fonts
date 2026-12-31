// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Regional indicator detection for flag clusters.

pub(super) fn is_regional_indicator(slice: &str) -> bool {
    let mut chars = slice.chars();
    matches!(
        (chars.next(), chars.next()),
        (Some(ch), None) if ('\u{1F1E6}'..='\u{1F1FF}').contains(&ch)
    )
}
