// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster-aware shaping, fallback selection, and grapheme iteration.

mod cluster;
mod fallback;
mod graphemes;

pub(crate) use cluster::shape_cluster;
pub(crate) use fallback::{bounded_cluster, select_font};
pub use graphemes::{Graphemes, graphemes};

#[cfg(test)]
mod tests;
