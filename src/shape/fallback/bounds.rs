// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Scalar and byte bounds for cluster input.

/// Maximum scalar count accepted from one cluster string.
pub(crate) const MAX_CLUSTER_CHARS: usize = 32;
/// Maximum UTF-8 byte length accepted from one cluster string.
pub(crate) const MAX_CLUSTER_BYTES: usize = 128;

/// Truncates `cluster` to at most [`MAX_CLUSTER_CHARS`] scalars and
/// [`MAX_CLUSTER_BYTES`] bytes on a character boundary.
pub(crate) fn bounded_cluster(cluster: &str) -> &str {
    let mut end = 0;
    for (count, (offset, ch)) in cluster.char_indices().enumerate() {
        let next = offset + ch.len_utf8();
        if count >= MAX_CLUSTER_CHARS || next > MAX_CLUSTER_BYTES {
            break;
        }
        end = next;
    }
    &cluster[..end]
}
