//! Block elements (U+2580–U+259F) and box drawing (U+2500–U+257F) painted as geometry.
//!
//! Font glyphs only cover the font's ascent and descent, so even at the font's line height
//! they leave gaps between lines (Claude Code's logo, `│` borders). Like Ghostty, Kitty, WezTerm and
//! Alacritty, Lyn draws these characters itself so they fill and join across cells.
//!
//! All coordinates here are physical pixels; the caller converts back to points.

use eframe::egui::{Pos2, Rect};

pub struct Graphic {
    /// Crisp, pixel-aligned rectangles.
    pub rects: Vec<Rect>,
    /// Anti-aliased polylines (rounded corners, diagonals), stroked at `stroke` pixels.
    pub paths: Vec<Vec<Pos2>>,
    pub stroke: f32,
    /// Coverage for the shade characters `░▒▓`; 1.0 otherwise.
    pub alpha: f32,
}

/// `cell` must be pixel-aligned; `light` is the light line thickness in whole pixels.
pub fn cell_graphic(ch: char, cell: Rect, light: f32) -> Option<Graphic> {
    if let Some((parts, alpha)) = block_element(ch) {
        let (w, h) = (cell.width(), cell.height());
        let rects = parts
            .into_iter()
            .map(|[x0, y0, x1, y1]| {
                Rect::from_min_max(
                    Pos2::new(cell.min.x + (x0 * w).round(), cell.min.y + (y0 * h).round()),
                    Pos2::new(cell.min.x + (x1 * w).round(), cell.min.y + (y1 * h).round()),
                )
            })
            .collect();
        return Some(Graphic {
            rects,
            paths: Vec::new(),
            stroke: light,
            alpha,
        });
    }
    box_drawing(ch, cell, light)
}

/// Block elements as rects in cell fractions `[x0, y0, x1, y1]`, plus coverage alpha.
pub fn block_element(ch: char) -> Option<(Vec<[f32; 4]>, f32)> {
    let quadrants = |mask: u8| {
        [
            (1, [0.0, 0.0, 0.5, 0.5]),
            (2, [0.5, 0.0, 1.0, 0.5]),
            (4, [0.0, 0.5, 0.5, 1.0]),
            (8, [0.5, 0.5, 1.0, 1.0]),
        ]
        .into_iter()
        .filter(|(bit, _)| mask & bit != 0)
        .map(|(_, r)| r)
        .collect()
    };
    let eighths = |n: u32| n as f32 / 8.0;
    Some(match ch as u32 {
        0x2580 => (vec![[0.0, 0.0, 1.0, 0.5]], 1.0),
        c @ 0x2581..=0x2588 => (vec![[0.0, 1.0 - eighths(c - 0x2580), 1.0, 1.0]], 1.0),
        c @ 0x2589..=0x258F => (vec![[0.0, 0.0, eighths(0x2590 - c), 1.0]], 1.0),
        0x2590 => (vec![[0.5, 0.0, 1.0, 1.0]], 1.0),
        c @ 0x2591..=0x2593 => (vec![[0.0, 0.0, 1.0, 1.0]], (c - 0x2590) as f32 * 0.25),
        0x2594 => (vec![[0.0, 0.0, 1.0, 0.125]], 1.0),
        0x2595 => (vec![[0.875, 0.0, 1.0, 1.0]], 1.0),
        0x2596 => (quadrants(4), 1.0),
        0x2597 => (quadrants(8), 1.0),
        0x2598 => (quadrants(1), 1.0),
        0x2599 => (quadrants(1 | 4 | 8), 1.0),
        0x259A => (quadrants(1 | 8), 1.0),
        0x259B => (quadrants(1 | 2 | 4), 1.0),
        0x259C => (quadrants(1 | 2 | 8), 1.0),
        0x259D => (quadrants(2), 1.0),
        0x259E => (quadrants(2 | 4), 1.0),
        0x259F => (quadrants(2 | 4 | 8), 1.0),
        _ => return None,
    })
}

/// Arms of each box-drawing character as up, right, down, left: `.` none, `L` light,
/// `H` heavy, `D` double. `-` marks characters drawn separately (dashes, arcs, diagonals).
const ARMS: [&str; 128] = [
    ".L.L", ".H.H", "L.L.", "H.H.", "----", "----", "----", "----", // 2500
    "----", "----", "----", "----", ".LL.", ".HL.", ".LH.", ".HH.", // 2508
    "..LL", "..LH", "..HL", "..HH", "LL..", "LH..", "HL..", "HH..", // 2510
    "L..L", "L..H", "H..L", "H..H", "LLL.", "LHL.", "HLL.", "LLH.", // 2518
    "HLH.", "HHL.", "LHH.", "HHH.", "L.LL", "L.LH", "H.LL", "L.HL", // 2520
    "H.HL", "H.LH", "L.HH", "H.HH", ".LLL", ".LLH", ".HLL", ".HLH", // 2528
    ".LHL", ".LHH", ".HHL", ".HHH", "LL.L", "LL.H", "LH.L", "LH.H", // 2530
    "HL.L", "HL.H", "HH.L", "HH.H", "LLLL", "LLLH", "LHLL", "LHLH", // 2538
    "HLLL", "LLHL", "HLHL", "HLLH", "HHLL", "LLHH", "LHHL", "HHLH", // 2540
    "LHHH", "HLHH", "HHHL", "HHHH", "----", "----", "----", "----", // 2548
    ".D.D", "D.D.", ".DL.", ".LD.", ".DD.", "..LD", "..DL", "..DD", // 2550
    "LD..", "DL..", "DD..", "L..D", "D..L", "D..D", "LDL.", "DLD.", // 2558
    "DDD.", "L.LD", "D.DL", "D.DD", ".DLD", ".LDL", ".DDD", "LD.D", // 2560
    "DL.L", "DD.D", "LDLD", "DLDL", "DDDD", "----", "----", "----", // 2568
    "----", "----", "----", "----", "...L", "L...", ".L..", "..L.", // 2570
    "...H", "H...", ".H..", "..H.", ".H.L", "L.H.", ".L.H", "H.L.", // 2578
];

const NONE: u8 = 0;
const LIGHT: u8 = 1;
const HEAVY: u8 = 2;
const DOUBLE: u8 = 3;
const UP: usize = 0;
const RIGHT: usize = 1;
const DOWN: usize = 2;
const LEFT: usize = 3;

fn box_drawing(ch: char, cell: Rect, t: f32) -> Option<Graphic> {
    let code = ch as u32;
    if !(0x2500..=0x257F).contains(&code) {
        return None;
    }
    let (x0, y0, x1, y1) = (cell.min.x, cell.min.y, cell.max.x, cell.max.y);
    // Start of a light line centred in the cell; every other weight is offset from it so
    // lines of the same weight meet exactly between neighbouring cells.
    let lx = x0 + ((cell.width() - t) * 0.5).floor();
    let ly = y0 + ((cell.height() - t) * 0.5).floor();
    let mut g = Graphic {
        rects: Vec::new(),
        paths: Vec::new(),
        stroke: t,
        alpha: 1.0,
    };

    let dashes = |count: u32, heavy: bool, vertical: bool, g: &mut Graphic| {
        let (across_lo, across_hi) = extent(if heavy { HEAVY } else { LIGHT }, t);
        let (start, len) = if vertical {
            (y0, cell.height())
        } else {
            (x0, cell.width())
        };
        let slot = len / count as f32;
        let gap = (slot * 0.3).round().max(1.0);
        for i in 0..count {
            let a = (start + i as f32 * slot + gap * 0.5).round();
            let b = (start + (i + 1) as f32 * slot - gap * 0.5).round();
            g.rects.push(if vertical {
                Rect::from_min_max(Pos2::new(lx + across_lo, a), Pos2::new(lx + across_hi, b))
            } else {
                Rect::from_min_max(Pos2::new(a, ly + across_lo), Pos2::new(b, ly + across_hi))
            });
        }
    };
    match code {
        0x2504..=0x250B => {
            let n = code - 0x2504;
            dashes(if n < 4 { 3 } else { 4 }, n % 2 == 1, n % 4 >= 2, &mut g);
            return Some(g);
        }
        0x254C..=0x254F => {
            let n = code - 0x254C;
            dashes(2, n % 2 == 1, n >= 2, &mut g);
            return Some(g);
        }
        0x256D..=0x2570 => {
            // Rounded corners: a quarter circle joining the two half-lines.
            let (cx, cy) = (lx + t * 0.5, ly + t * 0.5);
            let r = (x1 - cx).min(cx - x0).min(y1 - cy).min(cy - y0);
            let (sx, edge_x, sy, edge_y) = match code {
                0x256D => (1.0, x1, 1.0, y1),   // ╭ right, down
                0x256E => (-1.0, x0, 1.0, y1),  // ╮ left, down
                0x256F => (-1.0, x0, -1.0, y0), // ╯ left, up
                _ => (1.0, x1, -1.0, y0),       // ╰ right, up
            };
            let (ax, ay) = (cx + sx * r, cy + sy * r);
            let mut path = vec![Pos2::new(cx, edge_y)];
            for i in 0..=16 {
                let a = i as f32 / 16.0 * std::f32::consts::FRAC_PI_2;
                path.push(Pos2::new(ax - sx * r * a.cos(), ay - sy * r * a.sin()));
            }
            path.push(Pos2::new(edge_x, cy));
            g.paths.push(path);
            return Some(g);
        }
        0x2571..=0x2573 => {
            if code != 0x2572 {
                g.paths.push(vec![Pos2::new(x0, y1), Pos2::new(x1, y0)]);
            }
            if code != 0x2571 {
                g.paths.push(vec![Pos2::new(x0, y0), Pos2::new(x1, y1)]);
            }
            return Some(g);
        }
        _ => {}
    }

    let arms: [u8; 4] = {
        let spec = ARMS[(code - 0x2500) as usize].as_bytes();
        std::array::from_fn(|i| match spec[i] {
            b'L' => LIGHT,
            b'H' => HEAVY,
            b'D' => DOUBLE,
            _ => NONE,
        })
    };
    for dir in [UP, RIGHT, DOWN, LEFT] {
        let weight = arms[dir];
        if weight == NONE {
            continue;
        }
        let horizontal = dir == RIGHT || dir == LEFT;
        let positive = dir == RIGHT || dir == DOWN;
        // Perpendicular arms on the low and high side of this arm, and the opposite arm.
        let (lo_perp, hi_perp) = if horizontal {
            (arms[UP], arms[DOWN])
        } else {
            (arms[LEFT], arms[RIGHT])
        };
        let opposite = arms[(dir + 2) % 4];
        let perp_union = || {
            [lo_perp, hi_perp]
                .into_iter()
                .filter(|&w| w != NONE)
                .map(|w| extent(w, t))
                .reduce(|a, b| (a.0.min(b.0), a.1.max(b.1)))
        };
        // Where the arm stops near the centre, as an offset from the light line's start.
        let inner_single = || {
            let (lo, hi) = if lo_perp == DOUBLE && hi_perp == DOUBLE {
                (t, 0.0) // stop at the near line of a double line passing through
            } else {
                perp_union().unwrap_or(extent(weight, t))
            };
            if positive { lo } else { hi }
        };
        let mut lines = Vec::new();
        if weight == DOUBLE {
            for (across, adjacent, other) in [
                ((-t, 0.0), lo_perp, hi_perp),
                ((t, 2.0 * t), hi_perp, lo_perp),
            ] {
                let inner = if adjacent == DOUBLE {
                    if positive { t } else { 0.0 }
                } else if opposite == DOUBLE || other == DOUBLE {
                    if positive { -t } else { 2.0 * t }
                } else if adjacent != NONE || other != NONE {
                    inner_single()
                } else if positive {
                    -t
                } else {
                    2.0 * t
                };
                lines.push((across, inner));
            }
        } else {
            lines.push((extent(weight, t), inner_single()));
        }
        for ((a_lo, a_hi), inner) in lines {
            g.rects.push(if horizontal {
                let (from, to) = if positive {
                    (lx + inner, x1)
                } else {
                    (x0, lx + inner)
                };
                Rect::from_min_max(Pos2::new(from, ly + a_lo), Pos2::new(to, ly + a_hi))
            } else {
                let (from, to) = if positive {
                    (ly + inner, y1)
                } else {
                    (y0, ly + inner)
                };
                Rect::from_min_max(Pos2::new(lx + a_lo, from), Pos2::new(lx + a_hi, to))
            });
        }
    }
    Some(g)
}

/// Span a line of `weight` covers across its direction, relative to a light line's start.
fn extent(weight: u8, t: f32) -> (f32, f32) {
    let h0 = (t * 0.5).floor();
    match weight {
        HEAVY => (-h0, 2.0 * t - h0),
        DOUBLE => (-t, 2.0 * t),
        _ => (0.0, t),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell() -> Rect {
        Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(16.0, 40.0))
    }

    #[test]
    fn block_elements_fill_their_cell_fractions() {
        assert_eq!(block_element('█'), Some((vec![[0.0, 0.0, 1.0, 1.0]], 1.0)));
        assert_eq!(block_element('▌'), Some((vec![[0.0, 0.0, 0.5, 1.0]], 1.0)));
        assert_eq!(
            block_element('▁'),
            Some((vec![[0.0, 0.875, 1.0, 1.0]], 1.0))
        );
        assert_eq!(block_element('▛').unwrap().0.len(), 3);
        assert_eq!(block_element('▒').unwrap().1, 0.5);
        assert_eq!(block_element('a'), None);
    }

    #[test]
    fn lines_reach_the_cell_edges_so_neighbours_join() {
        let v = cell_graphic('│', cell(), 2.0).unwrap();
        let top = v.rects.iter().map(|r| r.min.y).fold(f32::MAX, f32::min);
        let bottom = v.rects.iter().map(|r| r.max.y).fold(f32::MIN, f32::max);
        assert_eq!((top, bottom), (0.0, 40.0));
        let h = cell_graphic('─', cell(), 2.0).unwrap();
        let left = h.rects.iter().map(|r| r.min.x).fold(f32::MAX, f32::min);
        let right = h.rects.iter().map(|r| r.max.x).fold(f32::MIN, f32::max);
        assert_eq!((left, right), (0.0, 16.0));
    }

    #[test]
    fn every_box_drawing_character_is_drawn() {
        for code in 0x2500..=0x257F {
            let ch = char::from_u32(code).unwrap();
            let g = cell_graphic(ch, cell(), 2.0).unwrap();
            assert!(
                !g.rects.is_empty() || !g.paths.is_empty(),
                "{ch} drew nothing"
            );
            for r in &g.rects {
                assert!(
                    r.width() > 0.0 && r.height() > 0.0,
                    "{ch} has an empty rect {r:?}"
                );
                assert!(
                    cell().expand(0.01).contains_rect(*r),
                    "{ch} leaves its cell: {r:?}"
                );
            }
        }
    }

    #[test]
    fn double_corner_leaves_a_hollow_centre() {
        // ╔: the light-line square at the centre sits in the gap between the two lines.
        let g = cell_graphic('╔', cell(), 2.0).unwrap();
        let centre = Pos2::new(8.0, 20.0);
        assert!(!g.rects.iter().any(|r| r.contains(centre)));
        assert_eq!(g.rects.len(), 4);
    }
}
