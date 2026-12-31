// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Storage tables and bounded slot operations for the glyph cache.

mod access;
mod insert;
mod limits;
mod table;

pub(super) use limits::{ASCII_SLOTS, MAX_GLYPHS};
pub(super) use table::CacheStorage;
