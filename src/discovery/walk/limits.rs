// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Walk and ranking budgets.

/// Maximum directory recursion depth below each root.
pub(super) const MAX_DEPTH: usize = 8;
/// Maximum directory entries inspected across all roots.
pub(super) const MAX_VISITED: usize = 16_384;
/// Maximum font files collected before ranking.
pub(super) const MAX_COLLECTED: usize = 4_096;
/// Maximum ranked candidates returned to the engine.
pub(in crate::discovery) const MAX_CANDIDATES: usize = 512;
