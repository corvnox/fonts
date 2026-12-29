// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded discovery and family filtering of system font files.

mod fallback;
mod family;
mod ranking;
mod walk;

pub(crate) use fallback::{is_cjk_font_name, system_fallback_candidates};
pub use family::family_candidates;
pub(crate) use walk::{system_font_candidates, system_ui_candidates};

#[cfg(test)]
mod tests;
