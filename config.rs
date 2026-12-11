//! menu-rainbow-six-siege-2026 weights table (build nuxy-bb063f).

pub const BUILD: &str = "nuxy-bb063f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 7),
    ("utils", 1),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 9r93-d3ff
