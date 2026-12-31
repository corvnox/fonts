// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Metric assembly from scaled font measurements.

use swash::FontRef;

use super::geometry::FontMetrics;
use super::rounding::round_non_negative;
use super::width::cell_width_px;

/// Computes deterministic integer metrics for `primary` at `px_size`.
pub(crate) fn compute_metrics(primary: &FontRef<'_>, px_size: f32, ppem: f32) -> FontMetrics {
    let raw = primary.metrics(&[]);
    let scaled = raw.scale(ppem);
    let ascent = round_non_negative(scaled.ascent);
    let descent = round_non_negative(scaled.descent);
    let line_gap = round_non_negative(scaled.leading);
    let cell_height = ascent
        .saturating_add(descent)
        .saturating_add(line_gap)
        .max(1);
    FontMetrics {
        cell_width: cell_width_px(primary, &scaled, px_size, ppem, raw.is_monospace),
        cell_height,
        ascent,
        descent,
        line_gap,
        px_size,
    }
}
