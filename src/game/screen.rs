//! The Curios screen on the client (`CuriosScreen`): its layout (from the page that the server put into the menu's
//! extra data), the background (vanilla's inventory, the curio panel of the original's `inventory.png`), the icons
//! of empty slots, the render switches, the page buttons, the button back to the inventory and the tooltips.

use super::menu::MENU;
use super::net::{self, ToServer};
use crate::layout::{ARMOUR, CURIOS, Layout, OFF_HAND, Page, inside};
use mod_api::{ClientHost, DrawContext, GuiEntity, GuiEntityLook, GuiEntityView, MenuScreenEvent, Screen, ScreenView};
use std::sync::Mutex;

/// The page of the Curios screen that is open on this client.
static OPEN: Mutex<Option<Page>> = Mutex::new(None);
const PANEL: &str = "curios:gui/curios/inventory";
const INVENTORY: &str = "minecraft:gui/container/inventory";
const PANEL_GREY: u32 = 0xFFC6_C6C6;

fn page() -> Option<Page> {
    OPEN.lock().unwrap_or_else(|p| p.into_inner()).clone()
}

/// The page that the server sent for the next Curios screen.
pub fn set_page(page: Page) {
    *OPEN.lock().unwrap_or_else(|p| p.into_inner()) = Some(page);
}

fn layout_of(page: &Page) -> Layout {
    Layout::new(page.slots.len(), page.pages)
}

/// The names a texture may have in the GUI sprites: the texture path, vanilla's without its namespace, and the
/// sprite name that the original's atlas file (`assets/minecraft/atlases/gui.json`) gives `gui/curios/` textures.
fn names(texture: &str) -> Vec<String> {
    let mut out = vec![texture.to_owned()];
    if let Some(path) = texture.strip_prefix("minecraft:") {
        out.push(path.to_owned());
    }
    if let Some(name) = texture.strip_prefix("curios:gui/curios/") {
        out.push(format!("curios:{name}"));
    }
    // a slot icon (`curios:slot/empty_ring_slot`): Horizon's GUI drawing reads `textures/gui/`, so the mod keeps a
    // copy there; a sprite of the GUI atlas is `<ns>:gui/sprites/<path>`
    if let Some((ns, path)) = texture.split_once(':')
        && !path.starts_with("gui/")
    {
        out.push(format!("{ns}:gui/{path}"));
        out.push(format!("{ns}:gui/sprites/{path}"));
    }
    out
}

/// A part `src` (`[u, v, w, h]` in the texture's pixels) of texture `texture` (`curios:gui/curios/inventory`, a path
/// under `textures/`) drawn at `at`, at its own size. False when no name of it is a GUI sprite.
pub fn blit(draw: &mut dyn DrawContext, texture: &str, src: [f32; 4], at: [f32; 2]) -> bool {
    let dst = [at[0], at[1], src[2], src[3]];
    names(texture).iter().any(|name| draw.sprite(name, src, dst, None))
}

/// The `menu_screen` of `curios:curios`.
pub struct CuriosMenu;

#[mod_api::horizon_part]
impl mod_api::MenuPart for CuriosMenu {
    /// The off hand of this menu takes only a shield or a totem, so that a shift-click from the inventory does not
    /// put every item there (vanilla's inventory menu puts only such items there).
    fn menu_slot_rules(&self, host: &dyn mod_api::Host, event: &mut mod_api::MenuSlotRulesEvent<'_>) {
        if event.menu == MENU && event.slot == OFF_HAND {
            let ok = ["minecraft:shield", "minecraft:totem_of_undying"];
            let id = super::rules::item_id(host, event.stack);
            event.may_place &= id.is_some_and(|id| ok.contains(&id.as_str()));
        }
    }

    fn menu_screen(&self, host: &dyn ClientHost, _event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        let page = match host
            .screen_extra_data()
            .and_then(|b| serde_json::from_slice::<Page>(&b).ok())
        {
            Some(page) => page,
            None => self::page().unwrap_or_default(),
        };
        let layout = layout_of(&page);
        set_page(page);
        let [width, height] = layout.size();
        let inv = layout.inventory();
        Some(Screen {
            width,
            height,
            slots: layout.menu_slots(),
            inventory_x: inv[0],
            inventory_y: inv[1],
            own_labels: true,
            own_background: true,
            ..Default::default()
        })
    }
}

fn ours(screen: &ScreenView<'_>) -> bool {
    screen.menu == Some(MENU)
}

/// `screen_render_background`: vanilla's inventory window without its crafting grid, the curio panel, and the
/// icons of the empty curio slots.
pub fn background(host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    if !ours(screen) {
        return;
    }
    let Some(page) = page() else { return };
    let l = layout_of(&page);
    let [x, y] = [screen.rect[0], screen.rect[1]];
    let left = x + l.left();
    blit(draw, INVENTORY, [0.0, 0.0, 176.0, 166.0], [left, y]);
    // the crafting grid and its label: this menu has none (spike 1.2)
    draw.fill([left + 87.0, y + 6.0, 82.0, 58.0], PANEL_GREY);
    // the empty armour and off-hand slots: vanilla's icons
    let menu = host.screen_menu();
    let icons = ["boots", "leggings", "chestplate", "helmet", "shield"];
    for (k, icon) in icons.iter().enumerate() {
        let empty = menu.and_then(|m| m.slot(host, ARMOUR + k)).is_none_or(|s| s.is_none());
        let at = if k < 4 { l.armour(k) } else { l.off_hand() };
        if empty {
            let name = format!("minecraft:gui/sprites/container/slot/{icon}");
            blit(draw, &name, [0.0, 0.0, 16.0, 16.0], [x + at[0], y + at[1]]);
        }
    }
    panel(draw, &l, [x, y]);
    for (i, slot) in page.slots.iter().enumerate() {
        let [sx, sy] = l.slot(i);
        let empty = menu.and_then(|m| m.slot(host, CURIOS + i)).is_none_or(|s| s.is_none());
        if empty {
            blit(draw, &slot.icon, [0.0, 0.0, 16.0, 16.0], [x + sx, y + sy]);
        }
    }
}

/// The panel of the original (`CuriosScreen.extractBackground`): the backplate in columns and the slot frames.
fn panel(draw: &mut dyn DrawContext, l: &Layout, [x, y]: [f32; 2]) {
    if l.n == 0 {
        return;
    }
    let rows = l.rows() as f32;
    let upper = 7.0 + rows * 18.0 + if l.several_pages { 8.0 } else { 0.0 };
    let mut px = x;
    for c in 0..l.columns {
        let u = if c == 0 { 91.0 } else { 98.0 };
        blit(draw, PANEL, [u, 0.0, 25.0, upper], [px, y]);
        blit(draw, PANEL, [u, 159.0, 25.0, 7.0], [px, y + upper]);
        if l.columns == 1 {
            blit(draw, PANEL, [98.0, 0.0, 25.0, upper], [px + 7.0, y]);
            blit(draw, PANEL, [98.0, 159.0, 25.0, 7.0], [px + 7.0, y + upper]);
        }
        px += if c == 0 { 25.0 } else { 18.0 };
    }
    for c in 0..l.columns {
        let in_column = (0..l.n).filter(|i| i % l.columns == c).count() as f32;
        let [sx, sy] = l.slot(c);
        blit(
            draw,
            PANEL,
            [7.0, 7.0, 18.0, 18.0 * in_column],
            [x + sx - 1.0, y + sy - 1.0],
        );
    }
}

/// `screen_render_post`: the render switches, the page buttons and their text, the button back, and the tooltip of
/// an empty curio slot.
pub fn foreground(host: &dyn ClientHost, draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    if !ours(screen) {
        return;
    }
    let Some(page) = page() else { return };
    let l = layout_of(&page);
    let [x, y] = [screen.rect[0], screen.rect[1]];
    let mouse = [screen.mouse[0] - x, screen.mouse[1] - y];
    for (i, slot) in page.slots.iter().enumerate() {
        if slot.toggle {
            let r = l.render_switch(i);
            let u = if slot.render { 75.0 } else { 83.0 };
            blit(draw, PANEL, [u, 0.0, 8.0, 8.0], [x + r[0], y + r[1]]);
        }
    }
    if page.pages > 1 {
        for (k, r) in l.page_buttons().iter().enumerate() {
            let active = if k == 0 {
                page.page > 0
            } else {
                page.page + 1 < page.pages
            };
            let hovered = inside(*r, mouse);
            let u = 32.0 + 11.0 * k as f32 + if hovered && active { 22.0 } else { 0.0 };
            let v = 25.0 + if active { 0.0 } else { 12.0 };
            blit(draw, PANEL, [u, v, 11.0, 12.0], [x + r[0], y + r[1]]);
        }
    }
    if let Some(player) = host.local_player() {
        // the box's corners (x0, y0, x1, y1), as vanilla's `renderEntityInInventoryFollowsMouse`
        let (x0, y0) = (x + l.left() + 26.0, y + 8.0);
        let view = GuiEntityView::new(
            [x0, y0, x0 + 49.0, y0 + 70.0],
            30.0,
            0.0625,
            GuiEntityLook::At(screen.mouse),
        );
        let _ = draw.entity(&GuiEntity::existing(player.entity()), view);
    }
    let back = l.back_button();
    let sprite = if inside(back, mouse) {
        "button_highlighted"
    } else {
        "button"
    };
    blit(
        draw,
        &format!("curios:gui/curios/{sprite}"),
        [0.0, 0.0, 10.0, 10.0],
        [x + back[0], y + back[1]],
    );
    tooltip(host, draw, &page, &l, [x, y], mouse);
}

fn tooltip(host: &dyn ClientHost, draw: &mut dyn DrawContext, page: &Page, l: &Layout, at: [f32; 2], mouse: [f32; 2]) {
    let menu = host.screen_menu();
    let mut lines: Vec<String> = Vec::new();
    if page.pages > 1 && inside([l.left() - 28.0, 2.0, 22.0, 12.0], mouse) {
        let format = host
            .translate("gui.curios.page")
            .unwrap_or_else(|| "Page %d / %d".into());
        let text = format
            .replacen("%d", &(page.page + 1).to_string(), 1)
            .replacen("%d", &page.pages.to_string(), 1);
        lines.push(text);
    }
    for (i, slot) in page.slots.iter().enumerate() {
        let [sx, sy] = l.slot(i);
        if !inside([sx, sy, 16.0, 16.0], mouse) || inside(l.render_switch(i), mouse) {
            continue;
        }
        let empty = menu.and_then(|m| m.slot(host, CURIOS + i)).is_none_or(|s| s.is_none());
        if !empty {
            continue;
        }
        lines.push(super::tooltip::slot_name(host, &slot.id));
        if !slot.active {
            lines.push(
                host.translate("curios.tooltip.inactive")
                    .unwrap_or_else(|| "Inactive".into()),
            );
        }
    }
    if !lines.is_empty() {
        let width = lines.iter().map(|s| s.chars().count() as f32 * 6.0).fold(0.0, f32::max) + 6.0;
        let (tx, ty) = (at[0] + mouse[0] + 12.0, at[1] + mouse[1] - 12.0);
        let h = lines.len() as f32 * 10.0 + 6.0;
        draw.fill([tx - 3.0, ty - 3.0, width, h], 0xF010_0010);
        for (k, line) in lines.iter().enumerate() {
            draw.text(line, [tx, ty + 10.0 * k as f32], 0xFFFF_FFFF, true);
        }
    }
}

/// `screen_mouse_button_pressed_pre`: our buttons. True when the click was ours.
pub fn clicked(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> bool {
    if !ours(screen) || button != 0 {
        return false;
    }
    let Some(mut page) = page() else { return false };
    let l = layout_of(&page);
    let mouse = [screen.mouse[0] - screen.rect[0], screen.mouse[1] - screen.rect[1]];
    if inside(l.back_button(), mouse) {
        net::send(host, &ToServer::Back);
        super::client::want_inventory();
        return true;
    }
    if page.pages > 1 {
        let [prev, next] = l.page_buttons();
        if inside(prev, mouse) || inside(next, mouse) {
            net::send(
                host,
                &ToServer::Page {
                    next: inside(next, mouse),
                },
            );
            return true;
        }
    }
    for i in 0..page.slots.len() {
        if page.slots[i].toggle && inside(l.render_switch(i), mouse) {
            net::send(host, &ToServer::Render { slot: i });
            page.slots[i].render = !page.slots[i].render;
            *OPEN.lock().unwrap_or_else(|p| p.into_inner()) = Some(page);
            return true;
        }
    }
    false
}

/// Whether the Curios screen is the open screen.
pub fn is_open(screen: &ScreenView<'_>) -> bool {
    ours(screen)
}
