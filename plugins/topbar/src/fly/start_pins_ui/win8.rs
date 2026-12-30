//! Win8-style full-screen Start: pinned tiles stand in groups from left to right on one
//! horizontally scrolling canvas. Four tile sizes (small/medium/wide/large), saved per app.

use std::collections::HashMap;

pub(in crate::fly) fn win8_on() -> bool {
    #[cfg(test)]
    return false;
    #[cfg(not(test))]
    return crate::opt(crate::Opt::StartWin8) != 0
        && super::QUERY.with_borrow(|q| q.is_empty())
        && !crate::start_win7()
        && !crate::mac();
}

/// The four tile sizes of the Windows 8 Start screen.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(in crate::fly) enum TileSize {
    Small,
    #[default]
    Medium,
    Wide,
    Large,
}

impl TileSize {
    /// Width and height in logical px, as Windows 8 sizes them against a 100 px medium tile.
    pub(in crate::fly) fn px(self) -> (i32, i32) {
        match self {
            TileSize::Small => (48, 48),
            TileSize::Medium => (100, 100),
            TileSize::Wide => (204, 100),
            TileSize::Large => (204, 204),
        }
    }

    fn key(self) -> &'static str {
        match self {
            TileSize::Small => "small",
            TileSize::Medium => "medium",
            TileSize::Wide => "wide",
            TileSize::Large => "large",
        }
    }

    fn parse(s: &str) -> Option<Self> {
        match s {
            "small" => Some(TileSize::Small),
            "medium" => Some(TileSize::Medium),
            "wide" => Some(TileSize::Wide),
            "large" => Some(TileSize::Large),
            _ => None,
        }
    }
}

fn sizes_file() -> std::path::PathBuf { crate::appdata_file("topbar-start-tile-sizes.txt") }

fn with_sizes<R>(f: impl FnOnce(&mut HashMap<String, TileSize>) -> R) -> R {
    use std::sync::{Mutex, OnceLock};
    static SIZES: OnceLock<Mutex<Option<HashMap<String, TileSize>>>> = OnceLock::new();
    let m = SIZES.get_or_init(|| Mutex::new(None));
    let mut g = m.lock().unwrap_or_else(|e| e.into_inner());
    f(g.get_or_insert_with(|| {
        if cfg!(test) { return HashMap::new(); }
        std::fs::read_to_string(sizes_file()).unwrap_or_default().lines().filter_map(|l| {
            let (size, key) = l.trim().split_once('\t')?;
            Some((key.to_string(), TileSize::parse(size)?))
        }).collect()
    }))
}

/// The saved size of a tile; medium when nothing is saved.
pub(in crate::fly) fn tile_size(key: &str) -> TileSize {
    with_sizes(|m| m.get(key).copied().unwrap_or_default())
}

/// Saves a tile's size; the open Start relays out on its next frame.
pub(in crate::fly) fn set_tile_size(key: &str, size: TileSize) {
    with_sizes(|m| {
        m.insert(key.to_string(), size);
        if cfg!(test) { return; }
        let mut lines: Vec<String> = m.iter().filter(|(_, s)| **s != TileSize::Medium)
            .map(|(k, s)| format!("{}\t{k}", s.key())).collect();
        lines.sort();
        let _ = std::fs::write(sizes_file(), lines.join("\n") + "\n");
    });
}

/// The persistence key of a pinned item: its path, or [name] for a group.
pub(in crate::fly) fn item_key(item: &crate::start_pins::StartItem) -> String {
    match item {
        crate::start_pins::StartItem::App(p) => p.trim().to_lowercase(),
        crate::start_pins::StartItem::Group { name, .. } => format!("[{name}]"),
    }
}

const TILE: i32 = 100;
const GAP: i32 = 4;
const COLS: i32 = 3;
const ROWS: i32 = 6;
const GROUP_W: i32 = COLS * TILE + (COLS - 1) * GAP;
const GROUP_GAP: i32 = 80;
const LEFT: i32 = 80;
const CANVAS_H: i32 = ROWS * (TILE + GAP) - GAP;

/// (tile cells, canvas width). Tiles fill a group top to bottom, groups stand left to right.
/// A run of medium tiles lands exactly where the old fixed grid put them.
pub(super) fn cells_sized(n: usize, sizes: &[TileSize]) -> (Vec<(i32, i32, i32, i32)>, i32) {
    let mut out = Vec::with_capacity(n);
    let (mut g, mut x, mut y, mut row_h) = (0i32, 0i32, 0i32, 0i32);
    for i in 0..n {
        let (w, h) = sizes.get(i).copied().unwrap_or_default().px();
        if x + w > GROUP_W && x > 0 { x = 0; y += row_h + GAP; row_h = 0; }
        if y + h > CANVAS_H { g += 1; x = 0; y = 0; row_h = 0; }
        let lx = LEFT + g * (GROUP_W + GROUP_GAP) + x;
        out.push((lx, y, lx + w, y + h));
        x += w + GAP;
        row_h = row_h.max(h);
    }
    let groups = g + 1;
    let width = if n == 0 { 0 } else { LEFT * 2 + groups * GROUP_W + (groups - 1) * GROUP_GAP };
    (out, width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_stand_left_to_right() {
        let (c, w) = cells_sized(19, &[TileSize::Medium; 19]);
        assert_eq!(c[0], (80, 0, 180, 100));
        assert_eq!(c[18].0, 80 + GROUP_W + GROUP_GAP);
        assert_eq!(w, 160 + 2 * GROUP_W + GROUP_GAP);
    }

    #[test]
    fn an_empty_start_has_no_canvas() {
        let (c, w) = cells_sized(0, &[]);
        assert!(c.is_empty());
        assert_eq!(w, 0);
    }

    #[test]
    fn a_wide_tile_takes_two_medium_columns_and_small_tiles_pack_four_to_a_medium() {
        let (c, _) = cells_sized(3, &[TileSize::Wide, TileSize::Medium, TileSize::Small]);
        assert_eq!(c[0], (80, 0, 284, 100));
        assert_eq!(c[1], (288, 0, 388, 100));
        assert_eq!(c[2], (80, 104, 128, 152));
        let (c, _) = cells_sized(7, &[TileSize::Small; 7]);
        assert_eq!(c[3].0, 80 + 3 * 52);
        assert_eq!(c[5], (80 + 5 * 52, 0, 80 + 5 * 52 + 48, 48));
        assert_eq!(c[6], (80, 52, 128, 100));
    }

    #[test]
    fn a_large_tile_pushes_the_next_row_down_by_its_own_height() {
        let (c, _) = cells_sized(2, &[TileSize::Large, TileSize::Medium]);
        assert_eq!(c[0], (80, 0, 284, 204));
        assert_eq!(c[1], (288, 0, 388, 100));
        let (c, _) = cells_sized(4, &[TileSize::Large, TileSize::Medium, TileSize::Medium, TileSize::Medium]);
        assert_eq!(c[3].1, 208);
    }

    #[test]
    fn size_round_trip_and_default() {
        for s in [TileSize::Small, TileSize::Medium, TileSize::Wide, TileSize::Large] {
            assert_eq!(TileSize::parse(s.key()), Some(s));
        }
        assert_eq!(TileSize::parse("huge"), None);
        assert_eq!(tile_size("C:\\\\nowhere\\\\app.lnk"), TileSize::Medium);
        set_tile_size("C:\\\\test\\\\app.lnk", TileSize::Wide);
        assert_eq!(tile_size("C:\\\\test\\\\app.lnk"), TileSize::Wide);
    }
}
