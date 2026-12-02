//! The opening picture and `ScreenTransition` (0AB6:0097, `re/decomp/dc8.pas`): the picture comes in over the screen in one
//! of ten patterns, one step at a time; the terminal shows each step 50 ms apart (`spec/intro-credits.md` rule 2).
use crate::screen::{Cell, Screen, COLS, ROWS};

/// The 80 × 25 picture at 0AB6:205B, a CP866 character and an attribute per cell, as `catalogue generate` writes it.
const PICTURE: &[u8] = include_bytes!("../../../spec/catalogue/img_0ab6_205b.bin");

const W: usize = COLS as usize;
const CELLS: usize = W * ROWS as usize;

/// The picture's cells, row 1's characters taken from `row1`, the catalogue's text of that row, where it has one.
/// They keep the original's colours, exempt from R33 (R50).
pub fn picture(row1: &str) -> Vec<Cell> {
    // the file is the catalogue's own copy of the image, so it always decodes
    let d = ::screen::decode(PICTURE).expect("img_0ab6_205b.bin holds 4000 bytes");
    let mut cells: Vec<Cell> = (0..ROWS as usize)
        .flat_map(|r| d.text[r].chars().zip(d.attrs[r]).map(|(ch, a)| Cell { ch, fg: a & 15, bg: (a >> 4) & 7, original_colour: true }).collect::<Vec<_>>())
        .collect();
    for (cell, ch) in cells.iter_mut().zip(printable::glyphs(row1).chars()) {
        cell.ch = ch;
    }
    cells
}

/// The number of steps of `mode`: 80 (1, 2, 5, 6, 9), 25 (3, 4, 7, 8), 40 (10); 0 for any other mode, which draws nothing
/// (0AB6:0736).
fn steps(mode: u8) -> usize {
    match mode {
        1 | 2 | 5 | 6 | 9 => 80,
        3 | 4 | 7 | 8 => 25,
        10 => 40,
        _ => 0,
    }
}

/// Each step's screen, from `old` towards `new`, as the listing moves the cells of its work copy W (`dc8.pas` 47-127).
pub fn frames(old: &Screen, new: &[Cell], mode: u8) -> Vec<Screen> {
    let mut w: Vec<Cell> = (1..=ROWS).flat_map(|r| (1..=COLS).map(move |c| old.cell(c, r))).collect();
    (1..=steps(mode))
        .map(|a| {
            step(&mut w, new, mode, a);
            let mut s = old.clone();
            s.set_cells(&w);
            s
        })
        .collect()
}

/// Step `a` of `mode` on W; `n` is the new picture. Row `b` starts at `(b - 1) * 80`.
fn step(w: &mut [Cell], n: &[Cell], mode: u8, a: usize) {
    let rows = 0..CELLS;
    match mode {
        3 => w[..W * a].copy_from_slice(&n[W * (25 - a)..]), // rows 1..b := N rows 26-b..25
        4 => w[W * (25 - a)..].copy_from_slice(&n[..W * a]), // rows 26-b..25 := N rows 1..b
        7 => {
            w.copy_within(..CELLS - W, W); // orig: 0AB6:04D0-0581, Move of 0F00h bytes
            w[..W].copy_from_slice(&n[W * (25 - a)..W * (26 - a)]);
        }
        8 => {
            w.copy_within(W.., 0);
            w[CELLS - W..].copy_from_slice(&n[W * (a - 1)..W * a]);
        }
        _ => {
            for (i, r) in rows.step_by(W).enumerate() {
                let odd = i % 2 == 0; // row b = i + 1
                match mode {
                    1 => w[r..r + a].copy_from_slice(&n[r + W - a..r + W]),
                    2 => w[r + W - a..r + W].copy_from_slice(&n[r..r + a]),
                    9 if odd => w[r..r + a].copy_from_slice(&n[r + W - a..r + W]),
                    9 => w[r + W - a..r + W].copy_from_slice(&n[r..r + a]),
                    5 => {
                        w.copy_within(r..r + W - 1, r + 1); // System.Move copies backwards when it overlaps (1462:1C39)
                        w[r] = n[r + W - a];
                    }
                    6 => {
                        w.copy_within(r + 1..r + W, r);
                        w[r + W - 1] = n[r + a - 1];
                    }
                    10 => {
                        w[r..r + a].copy_from_slice(&n[r + 40 - a..r + 40]);
                        w[r + W - a..r + W].copy_from_slice(&n[r + 40..r + 40 + a]);
                    }
                    _ => {}
                }
            }
        }
    }
}
