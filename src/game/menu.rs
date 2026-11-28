//! The Curios menu on the server (`CuriosMenu`): open it, back its slots one tick later (spike 1.1), turn pages,
//! flip render switches. The clicks that the engine leaves to the mod (drag, number keys, double click, throw) are
//! in `clicks`.

use super::net::ToServer;
use super::{cursor, places, store};
use crate::layout::{self, Page, PageSlot};
use mod_api::{MenuReplace, MenuSlotPlace, ServerHost, Text};
use std::collections::HashMap;
use std::sync::Mutex;

/// The menu type, `data/curios/horizon/menu/curios.json`.
pub const MENU: &str = "curios:curios";

/// The open Curios menus: player → (window, page).
static OPEN: Mutex<Option<HashMap<u128, (i32, usize)>>> = Mutex::new(None);
/// Menus whose slots wait for their backing: (player, window, page, tries).
static PENDING: Mutex<Vec<(u128, i32, usize, u32)>> = Mutex::new(Vec::new());

fn open_map<R>(f: impl FnOnce(&mut HashMap<u128, (i32, usize)>) -> R) -> R {
    f(OPEN
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(HashMap::new))
}

/// The window and page of the Curios menu that `player` has open.
pub fn opened(player: u128) -> Option<(i32, usize)> {
    open_map(|m| m.get(&player).copied())
}

/// What the client draws for page `page` of `player`.
pub fn page_of(host: &mut dyn ServerHost, player: u128, page: usize) -> Page {
    let inventory = store::read(host, player);
    let visible = places::visible(&inventory).len();
    let pages = layout::pages(visible);
    let page = page.min(pages - 1);
    let slots = places::page_slots(&inventory, page)
        .into_iter()
        .filter_map(|(id, index)| {
            let h = inventory.get(&id)?;
            Some(PageSlot {
                icon: h.icon.clone(),
                toggle: h.toggle_render,
                render: h.renders.get(index).copied().unwrap_or(true),
                active: h.is_active(index),
                id,
                index,
            })
        })
        .collect();
    Page { page, pages, slots }
}

/// Menus to open on the next tick: (player, page, in place). The page goes to the client first, in this tick, so
/// that it is there when the client lays out the screen.
static TO_OPEN: Mutex<Vec<(u128, usize, bool)>> = Mutex::new(Vec::new());

/// Opens the Curios menu at `page` for `player` (`CPacketOpenCurios`) on the next tick; the page goes to the client
/// now. `in_place` keeps the client's screen (a page turn). Nothing opens for a player with no visible slot.
pub fn open(host: &mut dyn ServerHost, player: u128, page: usize, in_place: bool) -> bool {
    let page = page_of(host, player, page);
    if page.slots.is_empty() || !super::net::send_page(host, player, &page) {
        return false;
    }
    TO_OPEN
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push((player, page.page, in_place));
    true
}

fn open_now(host: &mut dyn ServerHost, player: u128, page: usize, in_place: bool) -> bool {
    let Some(handle) = host.player(player) else {
        return false;
    };
    let page = page_of(host, player, page);
    let Some(menu) = host.menu_keys().into_iter().find(|k| k.id(&*host) == MENU) else {
        eprintln!("curios: no menu type {MENU}");
        return false;
    };
    let extra = serde_json::to_vec(&page).unwrap_or_default();
    let replace = if in_place {
        MenuReplace::InPlace
    } else {
        MenuReplace::CloseFirst
    };
    let title = Text::translate("container.crafting", Vec::new());
    let Ok(Some(window)) = handle.open_mod_menu(host, menu, title, extra, None, replace) else {
        return false;
    };
    open_map(|m| m.insert(player, (window, page.page)));
    PENDING
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .push((player, window, page.page, 0));
    true
}

/// Each server tick: backs the slots of the menus opened in the tick before.
pub fn tick(host: &mut dyn ServerHost) {
    for (player, page, in_place) in std::mem::take(&mut *TO_OPEN.lock().unwrap_or_else(|p| p.into_inner())) {
        open_now(host, player, page, in_place);
    }
    let list = std::mem::take(&mut *PENDING.lock().unwrap_or_else(|p| p.into_inner()));
    for (player, window, page, tries) in list {
        let Some(handle) = host.player(player) else { continue };
        if opened(player) != Some((window, page)) {
            continue;
        }
        let list = backing(host, player, page);
        match handle.back_mod_menu_slots(host, window, list) {
            Ok(()) if cursor::waiting(player) == Some(-1) => {
                cursor::put(host, player, window);
                resend(host, player);
            }
            Ok(()) => {}
            Err(_) if tries < 5 => {
                PENDING
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .push((player, window, page, tries + 1))
            }
            Err(_) => cursor::give_back(host, player),
        }
    }
    // the stacks that go back to the inventory screen's cursor
    for player in cursor::waiting_for(0) {
        if opened(player).is_none() {
            cursor::put(host, player, 0);
        }
    }
}

/// The places of the menu's slots: the whole page (its handler has a slot for each, unused ones take nothing),
/// then the armour (36 to 39, feet to head) and the off hand (40). The unused slot `layout::PAD` stays unbacked.
fn backing(host: &dyn ServerHost, player: u128, page: usize) -> Vec<MenuSlotPlace> {
    let key = places::panel_key(store::number(player), page);
    let Some(handle) = host.player(player) else {
        return Vec::new();
    };
    let entity = handle.entity();
    let mut list: Vec<MenuSlotPlace> = (0..layout::PAGE_SLOTS)
        .map(|slot| MenuSlotPlace::ModItem {
            provider: places::PANEL,
            key,
            slot,
        })
        .collect();
    list.extend((36..=40).map(|slot| MenuSlotPlace::EntityItems { entity, slot }));
    list
}

/// Sends the whole menu and the cursor to the client again, after a click that the mod did itself (a drag, a
/// double click, a throw, a number key). The engine resends a menu only after its own clicks, or when a backing
/// gets shorter, so the menu is backed once with the unused slot `layout::PAD` too and then without it.
pub fn resend(host: &mut dyn ServerHost, player: u128) {
    let Some((window, page)) = opened(player) else { return };
    let Some(handle) = host.player(player) else { return };
    let list = backing(&*host, player, page);
    let mut longer = list.clone();
    longer.extend(list.first().copied());
    if handle.back_mod_menu_slots(host, window, longer).is_ok() {
        let _ = handle.back_mod_menu_slots(host, window, list);
    }
}

/// The menu of `player` closed.
pub fn closed(player: u128, window: i32) {
    open_map(|m| {
        if m.get(&player).is_some_and(|(w, _)| *w == window) {
            m.remove(&player);
        }
    });
}

/// A message of a client.
pub fn received(host: &mut dyn ServerHost, player: u128, message: ToServer) {
    match message {
        ToServer::Open => {
            // from the inventory screen: its cursor stack goes onto the Curios screen's cursor
            cursor::take(host, player, 0, -1);
            if !open(host, player, 0, false) {
                cursor::give_back(host, player);
            }
        }
        ToServer::Back => {
            // the client opens the inventory screen itself, and that closes this menu: a close from here would
            // come after it and close the inventory screen too
            if let Some((window, _)) = opened(player) {
                cursor::take(host, player, window, 0);
            }
        }
        ToServer::Close => {
            if opened(player).is_some() {
                host.close_menu(player);
            }
        }
        ToServer::Page { next } => {
            let Some((_, page)) = opened(player) else { return };
            let pages = page_of(host, player, page).pages;
            let to = if next {
                (page + 1).min(pages - 1)
            } else {
                page.saturating_sub(1)
            };
            if to != page {
                open(host, player, to, true);
            }
        }
        ToServer::Render { slot } => {
            let Some((_, page)) = opened(player) else { return };
            let inventory = store::read(host, player);
            let Some((id, index)) = places::page_slots(&inventory, page).into_iter().nth(slot) else {
                return;
            };
            store::change(host, player, |inv| {
                if let Some(h) = inv.get_mut(&id)
                    && h.toggle_render
                    && let Some(r) = h.renders.get_mut(index)
                {
                    *r = !*r;
                }
            });
        }
    }
}
