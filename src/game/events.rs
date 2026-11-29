//! The server side of each player's slots: the inventory is fitted to the slot data at login and after a reload;
//! each tick the items in active slots tick, and a changed slot calls the item's equip and unequip, sends
//! `mod_slot_changed` and changes the attribute modifiers (`CuriosCommonEvents.tick`, `CurioChangeEvent`).

use super::{data, modifiers, rules, store};
use crate::api::{self, SlotContext};
use mod_api::{Compound, ItemStack, ServerHost};
use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;

/// What the server saw last of a player: the reload count the inventory was fitted to, and the stacks.
#[derive(Default)]
struct Seen {
    generation: u64,
    stacks: BTreeMap<(String, usize), Compound>,
    /// Ticks until the modifiers go on again after a respawn (the engine sets up the new player's attributes after
    /// the respawn hook, so modifiers applied at once are lost).
    again_in: u32,
}

static SEEN: Mutex<Option<HashMap<u128, Seen>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<u128, Seen>) -> R) -> R {
    f(SEEN
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(HashMap::new))
}

/// Fits the inventory of `player` to the slot data, and gives back the stacks that have no slot now.
pub fn fit(host: &mut dyn ServerHost, player: u128) {
    let slots = data::player_slots(&*host);
    let refs: Vec<&crate::slot::SlotType> = slots.iter().collect();
    let back = store::change(host, player, |inv| inv.configure(&refs));
    store::give_back(host, player, back);
    let generation = data::generation();
    with(|m| m.entry(player).or_default().generation = generation);
}

/// A player left: forget what was seen (the modifiers are transient and go with the player).
pub fn left(player: u128) {
    with(|m| m.remove(&player));
    store::forget(player);
}

/// A player came back after death or from the End: the attribute modifiers go on again `AGAIN_AFTER` ticks later.
pub fn respawned(player: u128) {
    with(|m| m.entry(player).or_default().again_in = AGAIN_AFTER);
}

/// Ticks after a respawn before the modifiers go on again.
const AGAIN_AFTER: u32 = 10;

/// Writes `stack` into the slot of `context`, after `mod_slot_will_change`. False when the slot is not there or a
/// listener refused it.
pub fn write_slot(host: &mut dyn ServerHost, context: &SlotContext, stack: Option<ItemStack>, source: &str) -> bool {
    let Some(player) = host.player(context.player) else {
        return false;
    };
    let mut inventory = store::read(host, context.player);
    let Some(handler) = inventory.get(&context.slot) else {
        return false;
    };
    if context.index >= handler.size() {
        return false;
    }
    let old = store::stack_in(&*host, handler, context.index, context.cosmetic);
    let entity = player.entity();
    let (slot, index, cosmetic) = (context.slot.as_str(), context.index, context.cosmetic);
    if !host.mod_slot_will_change(entity, slot, index, cosmetic, old, stack.clone(), source) {
        return false;
    }
    let nbt = store::nbt_of(&*host, stack.as_ref());
    let Some(handler) = inventory.get_mut(&context.slot) else {
        return false;
    };
    let list = if context.cosmetic {
        &mut handler.cosmetics
    } else {
        &mut handler.stacks
    };
    list[context.index] = nbt;
    store::write(host, context.player, inventory)
}

/// Each server tick of a player.
pub fn tick(host: &mut dyn ServerHost, player: u128) {
    if with(|m| m.get(&player).map(|s| s.generation)) != Some(data::generation()) {
        fit(host, player);
    }
    let mut inventory = store::read(host, player);
    let entity = host.player(player).map_or(-1, |p| p.entity().id() as i32);
    // a new entity (a respawn, the way back from the End): its modifiers are applied again below
    if inventory.entity != entity {
        inventory.entity = entity;
        store::write(host, player, inventory.clone());
        with(|m| m.entry(player).or_default().stacks.clear());
    }
    with(|m| {
        let seen = m.entry(player).or_default();
        if seen.again_in > 0 {
            seen.again_in -= 1;
            if seen.again_in == 0 {
                seen.stacks.clear();
            }
        }
    });
    let mut now: BTreeMap<(String, usize), Compound> = BTreeMap::new();
    for h in &inventory.handlers {
        for index in 0..h.size() {
            if let (true, Some(c)) = (h.is_active(index), h.stack(index, false)) {
                now.insert((h.id.clone(), index), c.clone());
            }
        }
    }
    let before = with(|m| std::mem::take(&mut m.entry(player).or_default().stacks));
    let mut keys: Vec<&(String, usize)> = before.keys().chain(now.keys()).collect();
    keys.sort();
    keys.dedup();
    for key in keys {
        let (old, new) = (before.get(key), now.get(key));
        if old == new {
            continue;
        }
        let context = SlotContext {
            player,
            slot: key.0.clone(),
            index: key.1,
            cosmetic: false,
        };
        changed(host, &context, old, new);
    }
    for ((slot, index), nbt) in &now {
        let Some(stack) = store::stack_of(&*host, nbt) else {
            continue;
        };
        let Some(behaviour) = rules::item_id(&*host, &stack).and_then(|id| api::item(&id)) else {
            continue;
        };
        let context = SlotContext {
            player,
            slot: slot.clone(),
            index: *index,
            cosmetic: false,
        };
        behaviour.tick(host, &context, &stack);
    }
    with(|m| m.entry(player).or_default().stacks = now);
}

fn changed(host: &mut dyn ServerHost, context: &SlotContext, old: Option<&Compound>, new: Option<&Compound>) {
    let old = old.and_then(|c| store::stack_of(&*host, c));
    let new = new.and_then(|c| store::stack_of(&*host, c));
    if let Some(stack) = &old {
        modifiers::remove(host, context, stack);
        if let Some(b) = rules::item_id(&*host, stack).and_then(|id| api::item(&id)) {
            b.on_unequip(host, context, new.as_ref());
        }
    }
    if let Some(stack) = &new {
        modifiers::apply(host, context, stack);
        if let Some(b) = rules::item_id(&*host, stack).and_then(|id| api::item(&id)) {
            b.on_equip(host, context, old.as_ref());
        }
    }
    if let Some(player) = host.player(context.player) {
        let entity = player.entity();
        let (slot, index) = (context.slot.as_str(), context.index);
        host.mod_slot_changed(entity, slot, index, false, old, new, "curios:tick");
    }
}
