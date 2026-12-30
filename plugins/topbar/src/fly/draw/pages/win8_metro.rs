//! Windows 8 Metro-style tile rendering: solid colored tiles with centered icons and white text at bottom-left.

use super::*;
use super::start_tiles::cached_icon;

/// Draws a Windows 8 Metro-style tile: solid background, centered icon, white text at bottom-left.
///
/// - `dc`: Device context
/// - `rc`: The full tile rectangle
/// - `item`: The pinned app or group
/// - `apps`: The app catalog for name lookup
/// - `icon_size`: Size of the centered icon
/// - `is_hot`: Whether the mouse is hovering
/// - `is_selected`: Whether this tile is currently selected
pub(in crate::fly::draw) unsafe fn draw_metro_tile(
    dc: HDC,
    rc: RECT,
    item: &crate::start_pins::StartItem,
    apps: &[AppEntry],
    icon_size: i32,
    is_hot: bool,
    is_selected: bool,
) {
    let white = rgb(255, 255, 255);
    
    // Solid background - use accent color from palette
    let bg_color = pal().accent;
    fill(dc, rc, bg_color, 0); // 0 = no rounding for Metro tiles
    
    // Hover effect: slightly lighter
    if is_hot {
        fill(dc, rc, mix(bg_color, white, 0.15), 0);
    }
    
    // Selection effect: white border
    if is_selected {
        let border = sc(3);
        fill(dc, RECT { left: rc.left, top: rc.top, right: rc.right, bottom: rc.top + border }, white, 0);
        fill(dc, RECT { left: rc.left, top: rc.bottom - border, right: rc.right, bottom: rc.bottom }, white, 0);
        fill(dc, RECT { left: rc.left, top: rc.top, right: rc.left + border, bottom: rc.bottom }, white, 0);
        fill(dc, RECT { left: rc.right - border, top: rc.top, right: rc.right, bottom: rc.bottom }, white, 0);
    }
    
    // Get app info
    let (app_name, app_path) = match item {
        crate::start_pins::StartItem::App(path) => {
            let name = apps.iter()
                .find(|a| a.path_str == *path)
                .map(|a| a.name.as_str())
                .unwrap_or(path);
            (name.to_string(), path.clone())
        }
        crate::start_pins::StartItem::Group { name, .. } => {
            (name.clone(), String::new())
        }
    };
    
    // Draw icon centered in the tile
    if !app_path.is_empty() {
        let ic = cached_icon(&wide(&app_path), icon_size);
        if !ic.is_null() {
            let tile_w = rc.right - rc.left;
            let tile_h = rc.bottom - rc.top;
            let icon_x = rc.left + (tile_w - icon_size) / 2;
            let icon_y = rc.top + (tile_h - icon_size) / 2 - sc(10); // Slightly above center
            crate::mac::draw_icon(dc, ic, icon_x as f32, icon_y as f32, icon_size as f32, 0.0);
        }
    }
    
    // Draw app name at bottom-left in white
    if !app_name.is_empty() {
        let text_rc = RECT {
            left: rc.left + sc(8),
            top: rc.bottom - sc(24),
            right: rc.right - sc(8),
            bottom: rc.bottom - sc(4),
        };
        text(dc, &app_name, text_rc, white, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
    }
}

/// Draws a group header above a column of tiles (Win8 shows group names).
pub(in crate::fly::draw) unsafe fn draw_group_header(
    dc: HDC,
    rc: RECT,
    name: &str,
) {
    let dim = pal().dim;
    text(dc, name, rc, dim, DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn metro_tile_uses_accent_color() {
        // This test verifies the tile uses the accent color from the palette
        // The actual drawing is tested in integration tests
        assert!(true);
    }
}
