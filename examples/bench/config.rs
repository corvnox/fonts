// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Benchmark sample sets.

use std::ops::RangeInclusive;

pub(super) const ASCII: RangeInclusive<u8> = 0x20..=0x7e;
pub(super) const MIXED: &[char] = &['A', 'g', '0', ' ', 'é', 'Ω', '─', '中', '\u{10FFFD}'];
pub(super) const CLUSTERS: &[&str] = &["A", "e\u{0301}", "a\u{0308}\u{0301}", "Ω", "中", "─"];
