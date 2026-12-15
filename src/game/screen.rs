//! The Curios screen on the client (`CuriosScreen`, the change `curios-paperdoll`): the page that the server sent,
//! the layout that fits the window (`crate::layout`), the slot rules of the client's prediction, and the clicks on
//! our buttons. The drawing is in `doll_screen`.

use super::menu::MENU;
use super::net::{self, ToServer};
use crate::doll::{DOLL_FIRST, Page, STRIP_FIRST, State, UNUSED_FROM};
use crate::layout::{Layout, inside};
use mod_api::{ClientHost, DrawContext, MenuContainer, MenuScreenEvent, Screen, ScreenView};
use std::sync::Mutex;

/// The page and the layout of the Curios screen that is open on this client.
static OPEN: Mutex<Option<(Page, Layout)>> = Mutex::new(None);
/// The local player of the open Curios screen: the slot rules use the page only for this player's menu (a LAN host
/// runs the server in the same process).
static OWNER: Mutex<Option<u128>> = Mutex::new(None);
/// The GUI size of this client's window, as the last HUD frame drew it.
static GUI: Mutex<Option<[f32; 2]>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|p| p.into_inner())
}

/// The open page and its layout.
pub fn open() -> Option<(Page, Layout)> {
    lock(&OPEN).clone()
}

/// The layout of `page` in this client's window.
fn layout_of(page: &Page) -> Layout {
    Layout::choose(!page.strip.is_empty(), page.pages > 1, *lock(&GUI))
}

/// The page that the server sent for the next Curios screen.
pub fn set_page(page: Page) {
    let layout = layout_of(&page);
    *lock(&OPEN) = Some((page, layout));
}

/// Keeps the window's GUI size (`render_gui_post`), for the choice of the layout.
pub fn note_gui(size: [f32; 2]) {
    *lock(&GUI) = Some(size);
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
/// under `textures/`) drawn into `dst` (`[x, y, w, h]`). False when no name of it is a GUI sprite.
pub fn blit_to(draw: &mut dyn DrawContext, texture: &str, src: [f32; 4], dst: [f32; 4]) -> bool {
    names(texture).iter().any(|name| draw.sprite(name, src, dst, None))
}

/// A part `src` of texture `texture` drawn at `at`, at its own size.
pub fn blit(draw: &mut dyn DrawContext, texture: &str, src: [f32; 4], at: [f32; 2]) -> bool {
    blit_to(draw, texture, src, [at[0], at[1], src[2], src[3]])
}

/// Whether container slot `c` shows on the screen of `page`: the armour, a doll place that is not hidden, a strip
/// slot with a slot behind it.
pub fn shown(page: &Page, c: usize) -> bool {
    match c {
        c if c < DOLL_FIRST => true,
        c if c < STRIP_FIRST => page.state(c - DOLL_FIRST) != State::Hidden,
        c if c < UNUSED_FROM => c - STRIP_FIRST < page.strip.len(),
        _ => false,
    }
}

/// The `menu_screen` of `curios:curios`.
pub struct CuriosMenu;

#[mod_api::horizon_part]
impl mod_api::MenuPart for CuriosMenu {
    /// The unused slots of this menu (they only make the slot count a multiple of 9) take nothing. On the client, a
    /// locked or hidden doll place and an empty strip place take nothing either, so that the client does not
    /// predict a move that the server undoes. A dedicated server has no page here; its handler refuses them.
    fn menu_slot_rules(&self, _host: &dyn mod_api::Host, event: &mut mod_api::MenuSlotRulesEvent<'_>) {
        if event.menu != MENU || event.container != MenuContainer::Main {
            return;
        }
        let ours = event.context.player.is_some() && event.context.player == *lock(&OWNER);
        let takes = match lock(&OPEN).as_ref() {
            Some((page, _)) if ours => page.takes(event.slot),
            _ => event.slot < UNUSED_FROM,
        };
        if !takes {
            event.may_place = false;
        }
    }

    fn menu_screen(&self, host: &dyn ClientHost, _event: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        if let Some(page) = host
            .screen_extra_data()
            .and_then(|b| serde_json::from_slice::<Page>(&b).ok())
        {
            set_page(page);
        }
        *lock(&OWNER) = host.local_player().map(|p| p.uuid());
        let page = open().map(|(p, _)| p).unwrap_or_default();
        // the window may have changed since the page came
        set_page(page.clone());
        let layout = layout_of(&page);
        let [width, height] = layout.size();
        let inv = layout.inventory();
        Some(Screen {
            width,
            height,
            slots: layout
                .menu_slots(&|c| shown(&page, c))
                .into_iter()
                .map(|p| {
                    p.map(|position| mod_api::ScreenSlot {
                        position,
                        no_item_icon: None,
                    })
                })
                .collect(),
            inventory_x: inv[0],
            inventory_y: inv[1],
            own_labels: true,
            own_background: true,
            ..Default::default()
        })
    }
}

/// Whether the Curios screen is the open screen.
pub fn is_open(screen: &ScreenView<'_>) -> bool {
    screen.menu == Some(MENU)
}

/// The container slots that have a render switch on the screen of `page`, with the switch's box.
pub fn switches(page: &Page, l: &Layout) -> Vec<(usize, [f32; 4], bool)> {
    let doll = page
        .doll
        .iter()
        .enumerate()
        .filter(|(_, d)| d.state == State::Open && d.toggle)
        .map(|(k, d)| (DOLL_FIRST + k, Layout::render_switch(l.place(k)), d.render));
    let strip = page
        .strip
        .iter()
        .enumerate()
        .filter(|(_, s)| s.toggle && l.strip)
        .map(|(i, s)| (STRIP_FIRST + i, Layout::render_switch(l.strip_slot(i)), s.render));
    doll.chain(strip).collect()
}

/// `screen_mouse_button_pressed_pre`: our buttons. True when the click was ours.
pub fn clicked(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> bool {
    if !is_open(screen) || button != 0 {
        return false;
    }
    let Some((mut page, l)) = open() else { return false };
    let mouse = [screen.mouse[0] - screen.rect[0], screen.mouse[1] - screen.rect[1]];
    if inside(l.back_button(), mouse) {
        net::send(host, &ToServer::Back);
        super::client::want_inventory();
        return true;
    }
    if l.pages {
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
    for (slot, r, _) in switches(&page, &l) {
        if inside(r, mouse) {
            net::send(host, &ToServer::Render { slot });
            if slot < STRIP_FIRST {
                let d = &mut page.doll[slot - DOLL_FIRST];
                d.render = !d.render;
            } else {
                let s = &mut page.strip[slot - STRIP_FIRST];
                s.render = !s.render;
            }
            *lock(&OPEN) = Some((page, l));
            return true;
        }
    }
    false
}
