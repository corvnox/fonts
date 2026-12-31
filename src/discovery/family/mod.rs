// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded family filtering by filename and embedded font family name.

mod candidates;
mod embedded;
mod filename;
mod limits;
mod normalize;

pub use candidates::family_candidates;
#[cfg(test)]
pub(super) use candidates::family_candidates_from_roots;
#[cfg(test)]
pub(super) use filename::path_matches_family;
#[cfg(test)]
pub(super) use normalize::normalize_name;
