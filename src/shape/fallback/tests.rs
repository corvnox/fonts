// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Unit tests for cluster input bounds.

use super::bounds::{MAX_CLUSTER_CHARS, bounded_cluster};

#[test]
fn cluster_is_bounded_by_chars_and_bytes() {
    let long = "a".repeat(100);
    assert_eq!(bounded_cluster(&long).chars().count(), MAX_CLUSTER_CHARS);
    let wide = "中".repeat(100);
    assert_eq!(bounded_cluster(&wide).chars().count(), MAX_CLUSTER_CHARS);
    assert_eq!(bounded_cluster(&wide).len(), MAX_CLUSTER_CHARS * 3);
    assert_eq!(bounded_cluster(""), "");
    assert_eq!(bounded_cluster("é"), "é");
}
