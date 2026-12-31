// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Combining-mark bounds validation and re-centering over base ink.

mod adjust;
mod bbox;
mod placed;

pub(super) use adjust::adjust_mark_if_needed;
pub(super) use bbox::Bbox;
pub(super) use placed::Placed;
