// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded filesystem walk over standard font directories.

mod collect;
mod dirs;
mod filter;
mod limits;
mod roots;

pub(super) use collect::collect_font_paths;
pub(super) use dirs::standard_font_dirs;
pub(super) use filter::is_font_file;
pub(super) use limits::MAX_CANDIDATES;
pub(super) use roots::candidates_from_roots;
pub(crate) use roots::{system_font_candidates, system_ui_candidates};
