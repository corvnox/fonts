// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded discovery and family filtering of system font files.

mod family;
mod ranking;
mod walk;

pub use family::family_candidates;
pub(crate) use walk::{system_font_candidates, system_ui_candidates};

#[cfg(test)]
mod tests;
