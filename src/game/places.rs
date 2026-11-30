//! The curio slots as item places of the engine.
//!
//! - `curios:slot` (`ItemPlace::Mod`): one slot. Its key holds the player's number, the slot type's place in the
//!   inventory, the index and the cosmetic flag. Other mods read and write slots through it.
//! - `curios:panel`: the carrier of the Curios screen (design D5, spike 1.1). It always holds one `curios:panel`
//!   stack, and the `ITEM_ITEMS` handler of that item is the doll places and a strip page of the player's slots
//!   (`crate::doll`). The menu backs its curio slots with `MenuSlotPlace::ModItem` over it, so clicks and
//!   shift-clicks go through `DollSlots`.

use super::{events, rules, store};
use crate::api::SlotContext;
use crate::doll::{self, CARRIER_SLOTS, DOLL_FIRST};
use mod_api::{
    ITEM_ITEMS, Identifier, ItemPlace, ItemResource, ItemStack, PlaceProvider, Registrar, ResourceHandler, ServerHost,
    Transaction,
};
use std::sync::Arc;

pub const SLOT: &str = "curios:slot";
pub const PANEL: &str = "curios:panel";

/// The key of one slot.
pub fn slot_key(number: u32, handler: usize, index: usize, cosmetic: bool) -> u64 {
    (u64::from(number) << 32) | ((handler as u64 & 0xFFF) << 20) | ((index as u64 & 0x7FFFF) << 1) | u64::from(cosmetic)
}

fn from_slot_key(key: u64) -> (u32, usize, usize, bool) {
    (
        (key >> 32) as u32,
        ((key >> 20) & 0xFFF) as usize,
        ((key >> 1) & 0x7FFFF) as usize,
        key & 1 == 1,
    )
}

/// The key of the panel with strip page `page`.
pub fn panel_key(number: u32, page: usize) -> u64 {
    (u64::from(number) << 16) | (page as u64 & 0xFFFF)
}

fn creative(host: &dyn ServerHost, player: u128) -> bool {
    host.player(player).and_then(|p| p.is_creative(host)).unwrap_or(false)
}

/// The stack of a slot.
fn read(host: &mut dyn ServerHost, context: &SlotContext) -> Option<ItemStack> {
    let inventory = store::read(host, context.player);
    let h = inventory.get(&context.slot)?;
    store::stack_in(&*host, h, context.index, context.cosmetic)
}

/// How much of `resource` slot `context` takes now (0 when the rules refuse it).
fn room(host: &mut dyn ServerHost, context: &SlotContext, resource: &ItemResource) -> u32 {
    let inventory = store::read(host, context.player);
    let Some(probe) = resource.to_stack(1) else { return 0 };
    if !rules::may_enter(&*host, &inventory, context, &probe) {
        return 0;
    }
    let max = host.max_stack_size(resource.item()).unwrap_or(64);
    match read(host, context) {
        Some(here) if resource.matches(&here) => max.saturating_sub(here.count()),
        Some(_) => 0,
        None => max,
    }
}

/// Puts up to `amount` of `resource` into a slot, with the rules and `mod_slot_will_change`.
fn insert(host: &mut dyn ServerHost, context: &SlotContext, resource: &ItemResource, amount: u32, source: &str) -> u32 {
    let went = amount.min(room(host, context, resource));
    if went == 0 {
        return 0;
    }
    let have = read(host, context).map_or(0, |s| s.count());
    let Some(stack) = resource.to_stack(have + went) else {
        return 0;
    };
    if events::write_slot(host, context, Some(stack), source) {
        went
    } else {
        0
    }
}

/// Takes up to `amount` of `resource` from a slot, with the rules and `mod_slot_will_change`.
fn extract(
    host: &mut dyn ServerHost,
    context: &SlotContext,
    resource: &ItemResource,
    amount: u32,
    source: &str,
) -> u32 {
    let Some(here) = read(host, context) else { return 0 };
    if !resource.matches(&here) || !rules::may_leave(&*host, context, &here, creative(&*host, context.player)) {
        return 0;
    }
    let came = amount.min(here.count());
    let rest = here.count() - came;
    let left = if rest == 0 { None } else { resource.to_stack(rest) };
    if events::write_slot(host, context, left, source) {
        came
    } else {
        0
    }
}

fn slot_context(host: &mut dyn ServerHost, key: u64) -> Option<SlotContext> {
    let (number, handler, index, cosmetic) = from_slot_key(key);
    let player = store::player_of(number)?;
    let inventory = store::read(host, player);
    let h = inventory.handlers.get(handler)?;
    (index < h.size()).then(|| SlotContext {
        player,
        slot: h.id.clone(),
        index,
        cosmetic,
    })
}

struct Slots;

impl PlaceProvider for Slots {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        let context = slot_context(host, key)?;
        read(host, &context)
    }
    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, key: u64, r: &ItemResource, amount: u32) -> u32 {
        slot_context(host, key).map_or(0, |c| insert(host, &c, r, amount, "curios:api"))
    }
    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, key: u64, r: &ItemResource, amount: u32) -> u32 {
        slot_context(host, key).map_or(0, |c| extract(host, &c, r, amount, "curios:api"))
    }
}

/// The carrier: one `curios:panel` stack for every key of an online player.
struct Panel;

impl PlaceProvider for Panel {
    fn stack(&self, host: &mut dyn ServerHost, key: u64) -> Option<ItemStack> {
        store::player_of((key >> 16) as u32)?;
        let item = host.item_key(&Identifier::parse(PANEL).ok()?)?;
        Some(ItemStack::of(item))
    }
    fn insert(&self, _: &mut dyn ServerHost, _: &Transaction, _: u64, _: &ItemResource, _: u32) -> u32 {
        0
    }
    fn extract(&self, _: &mut dyn ServerHost, _: &Transaction, _: u64, _: &ItemResource, _: u32) -> u32 {
        0
    }
}

/// The doll places and strip page `page` of a player, as one container: index `i` is container slot
/// `DOLL_FIRST + i` of the menu. A locked or hidden place and a strip place past the player's slots take nothing.
struct DollSlots {
    player: u128,
    page: usize,
}

impl DollSlots {
    fn context(&self, host: &mut dyn ServerHost, index: usize) -> Option<SlotContext> {
        let inventory = store::read(host, self.player);
        let (slot, index) = doll::slot_at(&inventory, self.page, DOLL_FIRST + index)?;
        Some(SlotContext {
            player: self.player,
            slot,
            index,
            cosmetic: false,
        })
    }
}

impl ResourceHandler<ItemResource> for DollSlots {
    /// Always all places: the menu backs all its curio slots, and a place with no slot behind it takes nothing.
    fn size(&self, _host: &mut dyn ServerHost) -> usize {
        CARRIER_SLOTS
    }
    fn resource(&self, host: &mut dyn ServerHost, index: usize) -> Option<ItemResource> {
        let c = self.context(host, index)?;
        read(host, &c).map(|s| ItemResource::of(&s))
    }
    fn amount(&self, host: &mut dyn ServerHost, index: usize) -> u32 {
        self.context(host, index)
            .and_then(|c| read(host, &c))
            .map_or(0, |s| s.count())
    }
    fn capacity(&self, host: &mut dyn ServerHost, index: usize, resource: &ItemResource) -> u32 {
        let Some(c) = self.context(host, index) else { return 0 };
        let have = read(host, &c).map_or(0, |s| s.count());
        room(host, &c, resource) + have
    }
    fn insert(&self, host: &mut dyn ServerHost, _: &Transaction, index: usize, r: &ItemResource, amount: u32) -> u32 {
        self.context(host, index)
            .map_or(0, |c| insert(host, &c, r, amount, "curios:menu"))
    }
    fn extract(&self, host: &mut dyn ServerHost, _: &Transaction, index: usize, r: &ItemResource, amount: u32) -> u32 {
        self.context(host, index)
            .map_or(0, |c| extract(host, &c, r, amount, "curios:menu"))
    }
}

pub fn register(r: &mut dyn Registrar) {
    r.place_provider(SLOT, Arc::new(Slots));
    r.place_provider(PANEL, Arc::new(Panel));
    r.item_capability(&ITEM_ITEMS, PANEL, |_host: &mut dyn ServerHost, at: &ItemPlace| {
        let ItemPlace::Mod { provider, key } = at else {
            return None;
        };
        if *provider != PANEL {
            return None;
        }
        let player = store::player_of((*key >> 16) as u32)?;
        let page = (*key & 0xFFFF) as usize;
        Some(Box::new(DollSlots { player, page }) as Box<dyn ResourceHandler<ItemResource>>)
    });
}

/// The item place of a slot of `player`, for other mods.
pub fn place_of(
    host: &mut dyn ServerHost,
    player: u128,
    slot: &str,
    index: usize,
    cosmetic: bool,
) -> Option<ItemPlace> {
    let inventory = store::read(host, player);
    let handler = inventory.handlers.iter().position(|h| h.id == slot)?;
    Some(ItemPlace::Mod {
        provider: SLOT,
        key: slot_key(store::number(player), handler, index, cosmetic),
    })
}
