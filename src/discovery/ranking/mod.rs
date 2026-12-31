// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Deterministic ranking of discovered font files.

mod preferred;
mod ranked;
mod tokens;

pub(super) use preferred::{PREFERRED, PREFERRED_FALLBACK, PREFERRED_UI};
pub(super) use ranked::Ranked;
pub(super) use tokens::NON_REGULAR;
