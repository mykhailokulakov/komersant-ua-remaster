//! Generated from Unicode 17.0.0 PropList.txt (sha256 130dcddcaadaf071008bdfce1e7743e04fdfbc910886f017d9f9ac931d8c64dd): every `Bidi_Control` code point, and the invisible ones
//! KOM-115 F5 names (U+200B-200D, U+2028-2029, U+2060, U+FEFF). Do not edit; regenerate (tracker/prs/PR-110a.md).
pub const INVISIBLE: [(u32, u32); 8] = [
    (0x061C, 0x061C), // Bidi_Control
    (0x200B, 0x200D), // ZWSP, ZWNJ, ZWJ
    (0x200E, 0x200F), // Bidi_Control
    (0x2028, 0x2029), // line and paragraph separators
    (0x202A, 0x202E), // Bidi_Control
    (0x2060, 0x2060), // word joiner
    (0x2066, 0x2069), // Bidi_Control
    (0xFEFF, 0xFEFF), // BOM
];
