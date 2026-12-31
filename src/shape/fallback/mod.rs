// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Cluster bounds, script detection, and bounded font-chain selection.

mod bounds;
mod script;
mod select;
mod tokens;

#[cfg(test)]
mod tests;

pub(crate) use bounds::bounded_cluster;
pub(super) use script::{cluster_direction, cluster_script};
pub(crate) use select::select_font;
