use crate::screen::{Cell, Screen, COLS, ROWS};

const PICTURE: &[u8] = include_bytes!("../../../spec/catalogue/img_0ab6_205b.bin");

const W: usize = COLS as usize;
const CELLS: usize = W * ROWS as usize;

pub fn picture(row1: &str) -> Vec<Cell> {
    let d = ::screen::decode(PICTURE).expect("img_0ab6_205b.bin holds 4000 bytes");
    let mut cells: Vec<Cell> = (0..ROWS as usize)
        .flat_map(|r| d.text[r].chars().zip(d.attrs[r]).map(|(ch, a)| Cell { ch, fg: a & 15, bg: (a >> 4) & 7, original_colour: true }).collect::<Vec<_>>())
        .collect();
    for (cell, ch) in cells.iter_mut().zip(printable::glyphs(row1).chars()) {
        cell.ch = ch;
    }
    cells
}

fn steps(mode: u8) -> usize {
    match mode {
        1 | 2 | 5 | 6 | 9 => 80,
        3 | 4 | 7 | 8 => 25,
        10 => 40,
        _ => 0,
    }
}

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

fn step(w: &mut [Cell], n: &[Cell], mode: u8, a: usize) {
    let rows = 0..CELLS;
    match mode {
        3 => w[..W * a].copy_from_slice(&n[W * (25 - a)..]),
        4 => w[W * (25 - a)..].copy_from_slice(&n[..W * a]),
        7 => {
            w.copy_within(..CELLS - W, W);
            w[..W].copy_from_slice(&n[W * (25 - a)..W * (26 - a)]);
        }
        8 => {
            w.copy_within(W.., 0);
            w[CELLS - W..].copy_from_slice(&n[W * (a - 1)..W * a]);
        }
        _ => {
            for (i, r) in rows.step_by(W).enumerate() {
                let odd = i % 2 == 0;
                match mode {
                    1 => w[r..r + a].copy_from_slice(&n[r + W - a..r + W]),
                    2 => w[r + W - a..r + W].copy_from_slice(&n[r..r + a]),
                    9 if odd => w[r..r + a].copy_from_slice(&n[r + W - a..r + W]),
                    9 => w[r + W - a..r + W].copy_from_slice(&n[r..r + a]),
                    5 => {
                        w.copy_within(r..r + W - 1, r + 1);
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
