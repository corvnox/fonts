// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Bounded discovery of fallback fonts for glyphs missing from the primary.

use std::path::{Path, PathBuf};

use super::ranking::{NON_REGULAR, PREFERRED_FALLBACK, Ranked};
use super::walk::{collect_font_paths, standard_font_dirs};

/// Maximum fallback font candidates returned after ranking.
pub(super) const MAX_FALLBACK_CANDIDATES: usize = 32;

/// Filename tokens skipped when selecting fallback fonts.
const EXCLUDED: [&str; 1] = ["color"];

/// Filename tokens identifying CJK-capable fallback families.
pub(crate) const CJK_FALLBACK_TOKENS: [&str; 12] = [
    "cjk",
    "sourcehan",
    "wenquanyi",
    "wqy",
    "ipaexgothic",
    "ipagothic",
    "ipamona",
    "takao",
    "vlgothic",
    "droidfallback",
    "droidsansfallback",
    "unifont",
];

/// Returns `true` when `name` belongs to a CJK fallback family.
pub(crate) fn is_cjk_font_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    CJK_FALLBACK_TOKENS.iter().any(|token| name.contains(token))
}

/// Returns ranked system fallback candidates (symbols, CJK, emoji, Nerd Fonts, ...).
pub(crate) fn system_fallback_candidates() -> Vec<PathBuf> {
    fallback_candidates_from_roots(&standard_font_dirs())
}

pub(super) fn fallback_candidates_from_roots(roots: &[PathBuf]) -> Vec<PathBuf> {
    let collected = collect_font_paths(roots);
    let mut ranked: Vec<Ranked> = collected
        .into_iter()
        .filter(|path| is_fallback_candidate(path))
        .map(|path| Ranked::with_preferred(path, &PREFERRED_FALLBACK))
        .collect();
    ranked.sort_by(|a, b| a.sort_key().cmp(&b.sort_key()));
    ranked.truncate(MAX_FALLBACK_CANDIDATES);
    ranked.into_iter().map(|candidate| candidate.path).collect()
}

fn is_fallback_candidate(path: &Path) -> bool {
    let Some(name) = path.file_name().and_then(|value| value.to_str()) else {
        return false;
    };
    let name = name.to_ascii_lowercase();
    if EXCLUDED.iter().any(|token| name.contains(token))
        || NON_REGULAR.iter().any(|token| name.contains(token))
    {
        return false;
    }
    PREFERRED_FALLBACK.iter().any(|token| name.contains(token))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_filter_drops_color_and_unrelated_fonts() {
        assert!(is_fallback_candidate(Path::new("HackNerdFont-Regular.ttf")));
        assert!(is_fallback_candidate(Path::new(
            "NotoSansSymbols-Regular.ttf"
        )));
        assert!(is_fallback_candidate(Path::new("DejaVuSans.ttf")));
        assert!(is_fallback_candidate(Path::new("NotoSansCJK-Regular.ttc")));
        assert!(is_fallback_candidate(Path::new("NotoSerifCJK-Regular.ttc")));
        assert!(is_fallback_candidate(Path::new(
            "SourceHanSans-Regular.otf"
        )));
        assert!(is_cjk_font_name("NotoSansCJK-Regular.ttc"));
        assert!(is_cjk_font_name("ipaexgothic-regular.ttf"));
        assert!(!is_cjk_font_name("DejaVuSans.ttf"));
        assert!(!is_fallback_candidate(Path::new("NotoSansCJK-Bold.ttc")));
        assert!(!is_fallback_candidate(Path::new("NotoColorEmoji.ttf")));
        assert!(!is_fallback_candidate(Path::new("DejaVuSansMono.ttf")));
        assert!(!is_fallback_candidate(Path::new("Unknown.ttf")));
    }
}
