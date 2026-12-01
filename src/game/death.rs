//! A player's death (`CuriosCommonEvents.playerDrops`, at the highest priority): each curio stack is kept, dropped
//! into the death drops, or destroyed. The listener runs before Knockout's (priority 0), so Knockout takes the
//! dropped curios into the body. A later listener that cancels the drops loses them, as in the original.

use super::{rules, store};
use crate::api::{self, DroppedCurio, SlotContext};
use crate::drops::{Fate, KeepCurios, fate, parse_keep};
use mod_api::{ConfigFile, GameMode, GameRuleValue, ItemDrop, LivingDropsEvent, ServerHost};
use std::collections::HashMap;
use std::sync::Mutex;

static KEEP: Mutex<KeepCurios> = Mutex::new(KeepCurios::Default);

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

/// The death drops of each player who died in this tick (`api::death_drops`). Cleared at the next server tick.
static RECORD: Mutex<Option<HashMap<u128, Vec<DroppedCurio>>>> = Mutex::new(None);

fn record<R>(f: impl FnOnce(&mut HashMap<u128, Vec<DroppedCurio>>) -> R) -> R {
    f(RECORD
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(HashMap::new))
}

/// The curios that Curios dropped at the death of `player` in this tick, with their slots and render switches.
pub fn recorded(player: u128) -> Vec<DroppedCurio> {
    record(|r| r.get(&player).cloned().unwrap_or_default())
}

/// `server_tick`: the record of the last tick goes.
pub fn clear_record() {
    record(HashMap::clear);
}

/// `living_drops`: the dropped curios go into the drops, and into the record for this tick.
pub fn drops(host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) {
    let Some(player) = event.player else { return };
    let Some(handle) = host.player(player) else { return };
    let at = handle.entity().position(&*host).unwrap_or([0.0; 3]);
    let dropped = take_for_death(host, player);
    for (n, d) in dropped.iter().enumerate() {
        // from the eyes (minus 0.3), with a small toss, and 40 ticks before a pickup, as the original
        let angle = (n + 1) as f64 * 2.4;
        let velocity = [angle.cos() * 0.1, 0.2, angle.sin() * 0.1];
        event.drops.push(ItemDrop::new(
            d.stack.clone(),
            [at[0], at[1] + 1.32, at[2]],
            velocity,
            40,
        ));
    }
    if !dropped.is_empty() {
        record(|r| r.insert(player, dropped));
    }
}

/// The death rules for each curio stack of `player`: kept stacks stay; dropped and destroyed stacks leave their
/// slots. The dropped stacks come back with their slots and render switches. Nothing for a spectator.
pub fn take_for_death(host: &mut dyn ServerHost, player: u128) -> Vec<DroppedCurio> {
    let Some(handle) = host.player(player) else {
        return Vec::new();
    };
    if handle.game_mode(&*host) == Some(GameMode::Spectator) {
        return Vec::new();
    }
    let keep = *KEEP.lock().unwrap_or_else(|p| p.into_inner());
    let keep_inventory = keep_inventory(&*host);
    let mut inventory = store::read(host, player);
    let before = inventory.clone();
    let mut out = Vec::new();
    for h in inventory.handlers.iter_mut() {
        for cosmetic in [false, true] {
            for index in 0..h.size() {
                let Some(stack) = store::stack_in(&*host, h, index, cosmetic) else {
                    continue;
                };
                let context = SlotContext {
                    player,
                    slot: h.id.clone(),
                    index,
                    cosmetic,
                };
                let behaviour = rules::item_id(&*host, &stack).and_then(|id| api::item(&id));
                let rule = behaviour
                    .and_then(|b| b.drop_rule(&context, &stack))
                    .unwrap_or(h.drop_rule);
                let vanishing = rules::has_enchantment(&stack, "minecraft:vanishing_curse");
                match fate(rule, keep, keep_inventory, vanishing) {
                    Fate::Keep => continue,
                    Fate::Destroy => {}
                    Fate::Drop => {
                        let shown = h.renders.get(index).copied().unwrap_or(true);
                        out.push(DroppedCurio { context, stack, shown });
                    }
                }
                let list = if cosmetic { &mut h.cosmetics } else { &mut h.stacks };
                list[index] = None;
            }
        }
    }
    if inventory != before {
        store::write(host, player, inventory);
    }
    out
}
