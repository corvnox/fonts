// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Script and direction detection for cluster shaping.

use swash::shape::Direction;
use swash::text::{BidiClass, Codepoint, Script};

/// Picks the script used to shape `cluster`.
pub(in crate::shape) fn cluster_script(cluster: &str) -> Script {
    cluster
        .chars()
        .map(|ch| ch.properties().script())
        .find(|script| !matches!(script, Script::Common | Script::Inherited | Script::Unknown))
        .unwrap_or(Script::Latin)
}

/// Picks left-to-right or right-to-left shaping from the first scalar.
pub(in crate::shape) fn cluster_direction(cluster: &str) -> Direction {
    let first = cluster.chars().next();
    match first.map(|ch| ch.properties().bidi_class()) {
        Some(BidiClass::R | BidiClass::AL) => Direction::RightToLeft,
        _ => Direction::LeftToRight,
    }
}
