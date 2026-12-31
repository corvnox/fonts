// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Integer terminal cell metrics derived from scaled font metrics.

mod compute;
mod geometry;
mod ppem;
mod rounding;
mod width;

#[cfg(test)]
mod tests;

pub(crate) use compute::compute_metrics;
pub use geometry::FontMetrics;
pub(crate) use ppem::effective_ppem;
