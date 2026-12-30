//! Windows 8 Metro tiles: solid accent squares, centered icon, white label at bottom left.

use super::*;

/// Draws one Metro tile of the Win8 full-screen Start.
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
    let base = pal().accent; // Win8 colors every tile with the system accent
    fill(dc, rc, base, 0);
    if is_hot {
        fill(dc, rc, mix(base, white, 0.15), 0);
    }
    if is_selected {
        let b = sc(3).max(2);
        fill(dc, RECT { left: rc.left, top: rc.top, right: rc.right, bottom: rc.top + b }, white, 0);
        fill(dc, RECT { left: rc.left, top: rc.bottom - b, right: rc.right, bottom: rc.bottom }, white, 0);
        fill(dc, RECT { left: rc.left, top: rc.top, right: rc.left + b, bottom: rc.bottom }, white, 0);
        fill(dc, RECT { left: rc.right - b, top: rc.top, right: rc.right, bottom: rc.bottom }, white, 0);
    }
    let (name, path) = match item {
        crate::start_pins::StartItem::App(path) => (app_name_for_path(apps, path), path.clone()),
        crate::start_pins::StartItem::Group { name, .. } => (name.clone(), String::new()),
    };
    if !path.is_empty() {
        let ic = cached_icon(&wide(&path), icon_size);
        if !ic.is_null() {
            let tw = rc.right - rc.left;
            let th = rc.bottom - rc.top;
            let ix = rc.left + (tw - icon_size) / 2;
            let iy = rc.top + (th - icon_size) / 2 - sc(8);
            crate::mac::draw_icon(dc, ic, ix as f32, iy as f32, icon_size as f32, 0.0);
        }
    }
    let label = RECT { left: rc.left + sc(8), top: rc.bottom - sc(26), right: rc.right - sc(6), bottom: rc.bottom - sc(6) };
    text(dc, &name, label, white, DT_LEFT);
}