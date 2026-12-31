// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Name matching budgets for family filtering.

/// Maximum characters normalized from a query or font name.
pub(super) const MAX_NAME_CHARS: usize = 256;
/// Maximum files opened for embedded family-name matching.
pub(super) const MAX_NAME_FILES: usize = 64;
/// Maximum bytes read for one embedded-name probe.
pub(super) const MAX_NAME_FILE_BYTES: u64 = 16 * 1024 * 1024;
