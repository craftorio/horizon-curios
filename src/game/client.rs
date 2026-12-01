//! The client: the key "Open/Close Curios Inventory" (default G), the Curios button on the survival inventory
//! screen (`CuriosScreenEvents`), and a cache of the synced inventories of the players this client draws (a render
//! layer and the screen hooks have no `&mut` host to read attachments).
//!
//! The cache keeps a player for a few ticks after the last frame that drew it (`kept`), so a hitch with two ticks
//! and no frame between them does not hide the items for a frame. Another player's inventory is the synced
//! attachment, read by the UUID that `sync` gave for the entity id, else the copy that `sync` brought. A non-player
//! entity's stacks are its shown set (`curios:shown`, `super::shown`).

use super::net::{self, ToServer};
use super::shown::{SHOWN, Shown, drawn};
use super::store::{self, INVENTORY};
use super::{rules, screen, sync};
use crate::api::SlotContext;
use crate::inventory::Inventory;
use crate::kept::Kept;
use crate::layout::{INVENTORY_BUTTON, inside};
use mod_api::{
    AttachmentHolder, AttachmentQueries, ClientHost, DrawContext, Holder, Host, ItemStack, KeyConflictContext,
    KeyRegistration, Registrar, ScreenView,
};
use std::collections::{HashMap, HashSet};
use std::sync::Mutex;

pub const KEY: &str = "open";

#[derive(Default)]
struct Cache {
    /// The local player's inventory.
    own: Inventory,
    /// Entity id → what that player wears and shows, for the render layer.
    players: HashMap<u32, Vec<Worn>>,
    /// Entity ids of players drawn since the last client tick.
    seen: HashSet<u32>,
    /// The players drawn lately: the cache keeps them for a few ticks.
    kept: Kept,
    /// The Curios screen asked to go back to the inventory screen.
    want_inventory: bool,
}

/// A stack that a player wears in a slot with its render switch on: the render layer draws it with the renderer of
/// its item. The cosmetic stack of a slot is shown in place of the normal one, as in the original.
#[derive(Clone)]
pub struct Worn {
    pub context: SlotContext,
    pub item: String,
    pub stack: ItemStack,
}

/// What `inventory` shows.
fn worn(host: &dyn Host, player: u128, inventory: &Inventory) -> Vec<Worn> {
    let mut out = Vec::new();
    for h in &inventory.handlers {
        for index in 0..h.size() {
            if !h.renders.get(index).copied().unwrap_or(true) {
                continue;
            }
            let cosmetic = h.stack(index, true).is_some();
            let Some(stack) = h.stack(index, cosmetic).and_then(|c| store::stack_of(host, c)) else {
                continue;
            };
            let Some(item) = rules::item_id(host, &stack) else {
                continue;
            };
            let context = SlotContext {
                player,
                slot: h.id.clone(),
                index,
                cosmetic,
            };
            out.push(Worn { context, item, stack });
        }
    }
    out
}

/// What a shown set of an entity shows (`shown::drawn`).
fn shown_worn(host: &dyn Host, shown: &Shown) -> Vec<Worn> {
    drawn(shown)
        .into_iter()
        .filter_map(|r| {
            let stack = store::stack_of(host, &r.stack)?;
            let item = rules::item_id(host, &stack)?;
            let context = SlotContext {
                player: 0,
                slot: r.slot.clone(),
                index: r.index,
                cosmetic: r.cosmetic,
            };
            Some(Worn { context, item, stack })
        })
        .collect()
}

static CACHE: Mutex<Option<Cache>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Cache) -> R) -> R {
    f(CACHE
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(Cache::default))
}

pub fn register(r: &mut dyn Registrar) {
    r.register_key_mapping(
        KeyRegistration::new(KEY, "key.keyboard.g")
            .label("key.curios.open.desc")
            .category("key.category.curios.general")
            .context(KeyConflictContext::InGame),
    );
}

/// The local player's inventory, as the server synced it.
pub fn own() -> Inventory {
    with(|c| c.own.clone())
}

/// What the player with entity id `entity` wears and shows, as the server synced it. A client tick reads it.
pub fn worn_by(entity: u32) -> Vec<Worn> {
    with(|c| {
        c.seen.insert(entity);
        c.players.get(&entity).cloned().unwrap_or_default()
    })
}

/// The Curios screen asks for the inventory screen (its back button).
pub fn want_inventory() {
    with(|c| c.want_inventory = true);
}

/// Each client tick: the key, the inventory screen that the back button asked for, and the cache.
pub fn tick(host: &mut dyn ClientHost) {
    while host.consume_click("curios", KEY) {
        net::send(&*host, &ToServer::Open);
    }
    if with(|c| std::mem::take(&mut c.want_inventory)) {
        // `open_inventory` refuses while a screen is open: close the Curios screen first, as Escape does (the
        // server gets the container close after the message `Back`, which took the cursor stack)
        host.close_screen();
        host.open_inventory();
    }
    let Some(local) = host.local_player() else {
        with(|c| *c = Cache::default());
        sync::tick(None);
        return;
    };
    let own = read(host, local.uuid());
    let local_id = local.entity().id();
    let view: &dyn Host = &*host;
    sync::tick(Some(&|id| view.entity(id).is_some()));
    let drawn: HashSet<u32> = with(|c| std::mem::take(&mut c.seen));
    let mut players = HashMap::new();
    let mut others = Vec::new();
    for id in with(|c| c.kept.tick(drawn)) {
        if host.entity(id).is_none() {
            // an entity that is gone leaves the cache at once
            with(|c| c.kept.forget(id));
        } else if id == local_id {
            players.insert(id, worn(&*host, local.uuid(), &own));
        } else if let Some((uuid, sent)) = sync::tracked(id) {
            let synced = INVENTORY.get_existing(host.attachments(), Holder::Player(uuid));
            let inventory = synced.ok().flatten().unwrap_or(sent);
            players.insert(id, worn(&*host, uuid, &inventory));
        } else {
            others.push(id);
        }
    }
    // A player that `sync` did not name: the synced copies that Horizon linked to an entity. The render layer knows
    // a player by the entity id only.
    let view: &dyn Host = &*host;
    if !others.is_empty()
        && let Ok(rows) = view.query(&INVENTORY)
    {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Player(player) = row.holder
                && others.contains(&player.entity().id())
            {
                players.insert(player.entity().id(), worn(view, player.uuid(), row.value));
            }
        }
    }
    // The shown sets of other entities (`curios:shown`: a body of Knockout), by entity id. Few rows: all of them.
    if let Ok(rows) = view.query(&SHOWN) {
        for row in rows.iter().flatten() {
            if let AttachmentHolder::Entity(entity) = row.holder {
                players.insert(entity.id(), shown_worn(view, row.value));
            }
        }
    }
    with(|c| {
        c.own = own;
        c.players = players;
    });
}

/// The synced inventory of `player`; empty when the server sent none.
fn read(host: &mut dyn ClientHost, player: u128) -> Inventory {
    INVENTORY
        .get_existing(host.attachments(), Holder::Player(player))
        .ok()
        .flatten()
        .unwrap_or_default()
}

/// The survival inventory screen (not a mod's menu, not the creative screen).
fn survival_inventory(screen: &ScreenView<'_>) -> bool {
    screen.id == "inventory" && screen.slots == 46 && screen.menu.is_none_or(|m| m == "minecraft:inventory")
}

fn has_visible_slot(inventory: &Inventory) -> bool {
    inventory.handlers.iter().any(|h| h.visible && h.size() > 0)
}

/// `screen_render_post` on the survival inventory: the Curios button, while the player has a visible slot.
pub fn draw_button(draw: &mut dyn DrawContext, screen: &ScreenView<'_>) {
    if !survival_inventory(screen) || !with(|c| has_visible_slot(&c.own)) {
        return;
    }
    let [x, y] = [screen.rect[0], screen.rect[1]];
    let r = INVENTORY_BUTTON;
    let mouse = [screen.mouse[0] - x, screen.mouse[1] - y];
    let sprite = if inside(r, mouse) {
        "button_highlighted"
    } else {
        "button"
    };
    let at = [x + r[0], y + r[1]];
    screen::blit(draw, &format!("curios:gui/curios/{sprite}"), [0.0, 0.0, 10.0, 10.0], at);
}

/// `screen_mouse_button_pressed_pre` on the survival inventory: the Curios button. True when the click was ours.
pub fn click_button(host: &dyn ClientHost, screen: &ScreenView<'_>, button: i32) -> bool {
    if button != 0 || !survival_inventory(screen) || !with(|c| has_visible_slot(&c.own)) {
        return false;
    }
    let mouse = [screen.mouse[0] - screen.rect[0], screen.mouse[1] - screen.rect[1]];
    if !inside(INVENTORY_BUTTON, mouse) {
        return false;
    }
    net::send(host, &ToServer::Open);
    true
}

/// `screen_key_pressed_pre`: the key of Curios closes the Curios screen (the screen drops the key's clicks).
pub fn key_in_screen(host: &dyn ClientHost, screen: &ScreenView<'_>, key: &str) -> bool {
    if !screen::is_open(screen) {
        return false;
    }
    let bound = host.mod_key("curios", KEY).map(|(k, _)| k);
    if bound.as_deref() != Some(key) {
        return false;
    }
    net::send(host, &ToServer::Close);
    true
}
