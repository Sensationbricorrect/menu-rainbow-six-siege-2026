//! menu-rainbow-six-siege-2026 weights table (build nuxy-bb063f).

pub const BUILD: &str = "nuxy-bb063f";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 5),
    ("utils", 3),
    ("misc", 3),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// 84hf-7668
