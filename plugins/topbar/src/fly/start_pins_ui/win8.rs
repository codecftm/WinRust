//! Win8-style full-screen Start: pinned tiles stand in groups from left to right on one
//! horizontally scrolling canvas. Every tile is medium for now; sizes and drag come later.

use super::*;

pub(in crate::fly) fn win8_on() -> bool {
    #[cfg(test)]
    return false;
    #[cfg(not(test))]
    return crate::opt(crate::Opt::StartWin8) != 0
        && QUERY.with_borrow(|q| q.is_empty())
        && !crate::start_win7()
        && !crate::mac();
}

const TILE: i32 = 100;
const GAP: i32 = 4;
const COLS: i32 = 3;
const ROWS: i32 = 6;
const GROUP_W: i32 = COLS * TILE + (COLS - 1) * GAP;
const GROUP_GAP: i32 = 80;
const LEFT: i32 = 80;

/// (tile cells, canvas width). A group fills top to bottom, groups stand left to right.
pub(super) fn cells(n: usize) -> (Vec<(i32, i32, i32, i32)>, i32) {
    let per = (COLS * ROWS) as usize;
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let g = (i / per) as i32;
        let k = (i % per) as i32;
        let (c, r) = (k % COLS, k / COLS);
        let x = LEFT + g * (GROUP_W + GROUP_GAP) + c * (TILE + GAP);
        let y = r * (TILE + GAP);
        out.push((x, y, x + TILE, y + TILE));
    }
    let groups = n.div_ceil(per) as i32;
    let width = if groups == 0 { 0 } else { LEFT * 2 + groups * GROUP_W + (groups - 1) * GROUP_GAP };
    (out, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_stand_left_to_right() {
        let (c, w) = cells(19);
        assert_eq!(c[0], (80, 0, 180, 100));
        assert_eq!(c[18].0, 80 + GROUP_W + GROUP_GAP);
        assert_eq!(w, 160 + 2 * GROUP_W + GROUP_GAP);
    }

    #[test]
    fn an_empty_start_has_no_canvas() {
        let (c, w) = cells(0);
        assert!(c.is_empty());
        assert_eq!(w, 0);
    }
}
