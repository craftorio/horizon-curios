//! A player's death (`CuriosCommonEvents.playerDrops`, at the highest priority): each curio stack is kept, dropped
//! into the death drops, or destroyed. The listener runs before Knockout's (priority 0), so Knockout takes the
//! dropped curios into the body. When a later listener cancels the drops, the stacks go back into their slots on the
//! next tick (the original loses them).

use super::{rules, store};
use crate::api::{self, SlotContext};
use crate::drops::{Fate, KeepCurios, fate, parse_keep};
use crate::inventory::Inventory;
use mod_api::{ConfigFile, GameMode, GameRuleValue, ItemDrop, LivingDropsEvent, ServerHost};
use std::collections::HashMap;
use std::sync::Mutex;

static KEEP: Mutex<KeepCurios> = Mutex::new(KeepCurios::Default);
/// The inventories as they were before a death, until the drops are certain: player → inventory.
static BEFORE: Mutex<Option<HashMap<u128, Inventory>>> = Mutex::new(None);

pub const CONFIG_FILE: &str = "curios-server.toml";

/// `config_loading` and `config_reloading`.
pub fn take_config(file: &ConfigFile) {
    if file.mod_id == "curios" {
        *KEEP.lock().unwrap_or_else(|p| p.into_inner()) = parse_keep(&file.text);
    }
}

fn keep_inventory(host: &dyn ServerHost) -> bool {
    ["keep_inventory", "minecraft:keep_inventory", "keepInventory"]
        .iter()
        .find_map(|id| host.game_rule(id).ok())
        .is_some_and(|v| v == GameRuleValue::Bool(true))
}

/// `living_drops`.
pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(player) = event.player else { return };
    let Some(handle) = host.player(player) else { return };
    if handle.game_mode(&*host) == Some(GameMode::Spectator) {
        return;
    }
    let keep = *KEEP.lock().unwrap_or_else(|p| p.into_inner());
    let keep_inventory = keep_inventory(&*host);
    let mut inventory = store::read(host, player);
    let before = inventory.clone();
    let at = handle.entity().position(&*host).unwrap_or([0.0; 3]);
    let mut n = 0u32;
    for h in inventory.handlers.iter_mut() {
        for cosmetic in [false, true] {
            for index in 0..h.size() {
                let Some(stack) = store::stack_in(&*host, h, index, cosmetic) else { continue };
                let context = SlotContext {
                    player,
                    slot: h.id.clone(),
                    index,
                    cosmetic,
                };
                let behaviour = rules::item_id(&*host, &stack).and_then(|id| api::item(&id));
                let rule = behaviour.and_then(|b| b.drop_rule(&context, &stack)).unwrap_or(h.drop_rule);
                let vanishing = rules::has_enchantment(&stack, "minecraft:vanishing_curse");
                match fate(rule, keep, keep_inventory, vanishing) {
                    Fate::Keep => continue,
                    Fate::Destroy => {}
                    Fate::Drop => {
                        // from the eyes (minus 0.3), with a small toss, and 40 ticks before a pickup, as the original
                        n += 1;
                        let angle = f64::from(n) * 2.4;
                        let velocity = [angle.cos() * 0.1, 0.2, angle.sin() * 0.1];
                        event.drops.push(ItemDrop::new(stack, [at[0], at[1] + 1.32, at[2]], velocity, 40));
                    }
                }
                let list = if cosmetic { &mut h.cosmetics } else { &mut h.stacks };
                list[index] = None;
            }
        }
    }
    if inventory != before {
        BEFORE.lock().unwrap_or_else(|p| p.into_inner()).get_or_insert_with(HashMap::new).insert(player, before);
        store::write(host, player, inventory);
    }
}

/// `living_drops` after every other listener (`receive_cancelled`): when the drops were cancelled, the stacks go
/// back into their slots.
pub fn after_drops(host: &mut dyn ServerHost, event: &LivingDropsEvent<'_>) {
    let Some(player) = event.player else { return };
    let before = BEFORE.lock().unwrap_or_else(|p| p.into_inner()).as_mut().and_then(|m| m.remove(&player));
    if let Some(before) = before
        && event.cancelled
    {
        store::write(host, player, before);
    }
}
