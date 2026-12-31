// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Composition of shaped cluster glyphs into one integer-bounded coverage bitmap.

mod blit;
mod cluster;
mod merge;

pub(crate) use cluster::compose_cluster;
