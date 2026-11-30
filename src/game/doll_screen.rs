//! The drawing of the Curios screen (the change `curios-paperdoll`, design D4, D6 to D8): CUI's vanilla panel for
//! the doll and the strip, the inventory part of vanilla's chest window, the slot frames, the empty slot icons, the
//! locked places, the player model, the render switches, the page buttons, the button back and the tooltips.

use super::screen::{self, blit, blit_to, open, shown, switches};
use crate::doll::{ARMOUR_SLOTS, DOLL_FIRST, MENU_SLOTS, Page, STRIP_FIRST, State};
use crate::layout::{Kind, Layout, MODEL, MODEL_SCALE, inside};
use craftorio_ui::draw::{panel, slot};
use mod_api::{ClientHost, DrawContext, GuiEntity, GuiEntityLook, GuiEntityView, ScreenView};

/// The original's GUI texture: the render switches and the page buttons.
const PANEL: &str = "curios:gui/curios/inventory";
/// Vanilla's chest window: its top edge and its player part make the inventory part.
const CHEST: &str = "minecraft:gui/container/generic_54";
/// Vanilla's small lock (the cartography table's), 10 × 14 (open question 5).
const LOCK: &str = "minecraft:gui/sprites/container/cartography_table/locked";
/// The empty armour slots: vanilla's icons, head to feet.
const ARMOUR_ICONS: [&str; ARMOUR_SLOTS] = ["helmet", "chestplate", "leggings", "boots"];
/// The colour of vanilla's container labels.
const LABEL: u32 = 0xFF40_4040;
/// The model box: black inside, with the slot border of vanilla's inventory (dark top and left, white bottom and right).
const BOX_DARK: u32 = 0xFF37_3737;
const BOX_LIGHT: u32 = 0xFFFF_FFFF;
const BOX_FILL: u32 = 0xFF00_0000;
/// The dark fill over a locked place.
const DIM: u32 = 0x8000_0000;

fn empty(host: &dyn ClientHost, c: usize) -> bool {
    host.screen_menu()
        .and_then(|m| m.slot(host, c))
        .is_none_or(|s| s.is_none())
}

fn tr(host: &dyn ClientHost, key: &str, fallback: &str) -> String {
    host.translate(key).unwrap_or_else(|| fallback.to_owned())
}

/// `screen_render_background`: the windows, the labels, the slot frames, the icons of the empty slots, the locked
/// places and the player model.
pub fn background(host: &dyn ClientHost, draw: &mut dyn DrawContext, view: &ScreenView<'_>) {
    if !screen::is_open(view) {
        return;
    }
    let Some((page, l)) = open() else { return };
    let o = [view.rect[0], view.rect[1]];
    let at = |p: [f32; 2]| [o[0] + p[0], o[1] + p[1]];
    let w = l.doll_window();
    panel(draw, [o[0] + w[0], o[1] + w[1], w[2], w[3]]);
    let part = at(l.inventory_part());
    if l.kind == Kind::Side {
        blit(draw, CHEST, [0.0, 0.0, 176.0, 7.0], [part[0], part[1] - 7.0]);
    }
    blit(draw, CHEST, [0.0, 126.0, 176.0, 96.0], part);
    let label = tr(host, "container.inventory", "Inventory");
    draw.text(&label, at(l.inventory_label()), LABEL, false);
    if l.strip {
        let label = tr(host, "gui.curios.extra", "Other slots");
        draw.text(&label, at(l.strip_label()), LABEL, false);
    }
    for c in (0..MENU_SLOTS).filter(|c| shown(&page, *c)) {
        let p = at(l.container(c));
        slot(draw, p);
        if c < ARMOUR_SLOTS {
            if empty(host, c) {
                let name = format!("minecraft:gui/sprites/container/slot/{}", ARMOUR_ICONS[c]);
                blit(draw, &name, [0.0, 0.0, 16.0, 16.0], p);
            }
        } else if c < STRIP_FIRST {
            let d = &page.doll[c - DOLL_FIRST];
            if d.state == State::Locked {
                blit(draw, &d.icon, [0.0, 0.0, 16.0, 16.0], p);
                draw.fill([p[0], p[1], 16.0, 16.0], DIM);
                blit_to(draw, LOCK, [0.0, 0.0, 10.0, 14.0], [p[0] + 11.0, p[1] + 9.0, 5.0, 7.0]);
            } else if empty(host, c) {
                blit(draw, &d.icon, [0.0, 0.0, 16.0, 16.0], p);
            }
        } else if empty(host, c) {
            blit(draw, &page.strip[c - STRIP_FIRST].icon, [0.0, 0.0, 16.0, 16.0], p);
        }
    }
    if let Some(player) = host.local_player() {
        let rect = [o[0] + MODEL[0], o[1] + MODEL[1], o[0] + MODEL[2], o[1] + MODEL[3]];
        model_box(draw, [rect[0], rect[1], rect[2] - rect[0], rect[3] - rect[1]]);
        let view = GuiEntityView::new(rect, MODEL_SCALE, 0.0625, GuiEntityLook::At(view.mouse));
        let _ = draw.entity(&GuiEntity::existing(player.entity()), view);
    }
}

/// The black box behind the model; `r` is (x, y, width, height), the border is inside it.
fn model_box(draw: &mut dyn DrawContext, r: [f32; 4]) {
    let [x, y, w, h] = r;
    draw.fill([x, y, w, h], BOX_DARK);
    draw.fill([x + 1.0, y + 1.0, w - 1.0, h - 1.0], BOX_LIGHT);
    draw.fill([x + 1.0, y + 1.0, w - 2.0, h - 2.0], BOX_FILL);
}

/// `screen_render_post`: the render switches, the page buttons, the button back and our tooltips.
pub fn foreground(host: &dyn ClientHost, draw: &mut dyn DrawContext, view: &ScreenView<'_>) {
    if !screen::is_open(view) {
        return;
    }
    let Some((page, l)) = open() else { return };
    let o = [view.rect[0], view.rect[1]];
    let mouse = [view.mouse[0] - o[0], view.mouse[1] - o[1]];
    for (_, r, render) in switches(&page, &l) {
        let u = if render { 75.0 } else { 83.0 };
        blit(draw, PANEL, [u, 0.0, 8.0, 8.0], [o[0] + r[0], o[1] + r[1]]);
    }
    if l.pages {
        for (k, r) in l.page_buttons().iter().enumerate() {
            let active = if k == 0 {
                page.page > 0
            } else {
                page.page + 1 < page.pages
            };
            let hovered = inside(*r, mouse);
            let u = 32.0 + 11.0 * k as f32 + if hovered && active { 22.0 } else { 0.0 };
            let v = 25.0 + if active { 0.0 } else { 12.0 };
            blit(draw, PANEL, [u, v, 11.0, 12.0], [o[0] + r[0], o[1] + r[1]]);
        }
    }
    let back = l.back_button();
    let sprite = if inside(back, mouse) {
        "button_highlighted"
    } else {
        "button"
    };
    let name = format!("curios:gui/curios/{sprite}");
    blit(draw, &name, [0.0, 0.0, 10.0, 10.0], [o[0] + back[0], o[1] + back[1]]);
    let lines = tooltip(host, &page, &l, mouse);
    if !lines.is_empty() {
        let width = lines.iter().map(|(s, _)| draw.text_width(s)).fold(0.0, f32::max) + 6.0;
        let (tx, ty) = (view.mouse[0] + 12.0, view.mouse[1] - 12.0);
        let h = lines.len() as f32 * 10.0 + 6.0;
        draw.fill([tx - 3.0, ty - 3.0, width, h], 0xF010_0010);
        for (k, (line, color)) in lines.iter().enumerate() {
            draw.text(line, [tx, ty + 10.0 * k as f32], *color, true);
        }
    }
}

/// The lines of our tooltip at `mouse` (the engine draws the tooltip of an item): the page text over the page
/// buttons, the slot name of an empty open place or strip slot ("Inactive" under it when so), and the text of a
/// locked place.
fn tooltip(host: &dyn ClientHost, page: &Page, l: &Layout, mouse: [f32; 2]) -> Vec<(String, u32)> {
    const WHITE: u32 = 0xFFFF_FFFF;
    const GREY: u32 = 0xFFAA_AAAA;
    let mut lines = Vec::new();
    let [prev, next] = l.page_buttons();
    if l.pages && (inside(prev, mouse) || inside(next, mouse)) {
        let text = tr(host, "gui.curios.page", "Page %d / %d")
            .replacen("%d", &(page.page + 1).to_string(), 1)
            .replacen("%d", &page.pages.to_string(), 1);
        lines.push((text, WHITE));
    }
    if switches(page, l).iter().any(|(_, r, _)| inside(*r, mouse)) {
        return lines;
    }
    let hovered = (ARMOUR_SLOTS..MENU_SLOTS).filter(|c| shown(page, *c)).find(|c| {
        let [x, y] = l.container(*c);
        inside([x, y, 16.0, 16.0], mouse)
    });
    let Some(c) = hovered else { return lines };
    let (id, state, active) = if c < STRIP_FIRST {
        let d = &page.doll[c - DOLL_FIRST];
        (&d.id, d.state, d.active)
    } else {
        let s = &page.strip[c - STRIP_FIRST];
        (&s.id, State::Open, s.active)
    };
    if state == State::Open && !empty(host, c) {
        return lines;
    }
    lines.push((super::tooltip::slot_name(host, id), WHITE));
    if state == State::Locked {
        lines.push((tr(host, "gui.curios.locked", "Slot inactive"), WHITE));
        lines.push((
            tr(
                host,
                "gui.curios.locked.hint",
                "The game has no items for this slot yet",
            ),
            GREY,
        ));
    } else if !active {
        lines.push((tr(host, "curios.tooltip.inactive", "Inactive"), WHITE));
    }
    lines
}
