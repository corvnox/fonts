// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 corvnox

//! Preference lists for monospace, UI, and fallback font ranking.

/// Preferred monospace filename stems, best first (matched case-insensitively).
pub(in crate::discovery) const PREFERRED: [&str; 11] = [
    "dejavusansmono",
    "liberationmono",
    "notosansmono",
    "jetbrainsmono",
    "firacode",
    "hack",
    "ubuntumono",
    "sourcecodepro",
    "inconsolata",
    "cascadiamono",
    "courier",
];

/// Preferred proportional UI sans-serif filename stems, best first.
pub(in crate::discovery) const PREFERRED_UI: [&str; 17] = [
    "inter-",
    "inter.",
    "sfpro",
    "sf-pro",
    "robotosans",
    "notosans-regular",
    "notosans-variable",
    "cantarell",
    "adwaitasans",
    "liberationsans",
    "dejavusans.ttf",
    "dejavusans-",
    "ubuntusans",
    "source-sans",
    "sourcesans",
    "segoeui",
    "helvetica",
];

/// Preferred fallback filename stems for missing glyphs, best first.
///
/// CJK families are loaded before generic symbol fonts so Japanese and Chinese
/// text resolves without waiting behind unrelated fallbacks. Sans faces are
/// preferred over serif; non-regular faces are filtered by the fallback pass.
pub(in crate::discovery) const PREFERRED_FALLBACK: [&str; 31] = [
    "nerdfont",
    "nerd-font",
    "powerline",
    "fontawesome",
    "awesome",
    "notosanscjk",
    "notosansmonocjk",
    "sourcehansans",
    "sourcehansanscn",
    "wenquanyimicrohei",
    "wqy",
    "droidfallback",
    "droidsansfallback",
    "ipaexgothic",
    "ipagothic",
    "ipamona",
    "takao",
    "vlgothic",
    "cjk",
    "sourcehanserif",
    "notoserifcjk",
    "emoji",
    "symbols",
    "symbola",
    "dejavusans.ttf",
    "dejavusans-",
    "notosans-regular",
    "notosans-variable",
    "liberationsans",
    "freeserif",
    "freesans",
];
