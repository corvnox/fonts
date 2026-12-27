// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Public font engine facade.

mod accessors;
mod construct;
mod glyph;
mod lifecycle;
mod state;

pub use state::FontEngine;
