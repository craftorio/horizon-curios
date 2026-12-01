//! Worn stacks outside a player's slots: the shown set of a non-player entity, the curios of a death, and a checked
//! equip.

use super::SlotContext;
use crate::game::shown::{Row, SHOWN, Shown};
use crate::game::{death, events, rules, store};
use mod_api::{EntityRef, Holder, ItemStack, ServerHost};

/// A stack worn in a curio slot, with its slot and its render switch (`shown`). In a shown set, `context.player` is
/// not used.
#[derive(Clone, Debug)]
pub struct ShownCurio {
    pub context: SlotContext,
    pub stack: ItemStack,
    pub shown: bool,
}

/// A curio that a death took out of its slot: the same fields as a shown one.
pub type DroppedCurio = ShownCurio;

/// Gives `entity` (not a player) a set of stacks to draw, as a player's worn stacks are drawn: each with its slot and
/// render switch, the cosmetic stack of a slot in place of the normal one. It only draws: no effects, no slots, no
/// drops. Saved with the entity and synced to the players who see it. An empty list removes it. False for a player,
/// or when the entity is not loaded here.
pub fn show_on(host: &mut dyn ServerHost, entity: EntityRef, worn: Vec<ShownCurio>) -> bool {
    if is_player(&*host, entity) {
        return false;
    }
    let holder = Holder::Entity(entity.id());
    if worn.is_empty() {
        return SHOWN.remove(host, holder).is_ok();
    }
    let rows = worn
        .iter()
        .filter_map(|w| {
            Some(Row {
                slot: w.context.slot.clone(),
                index: w.context.index,
                cosmetic: w.context.cosmetic,
                shown: w.shown,
                stack: store::nbt_of(&*host, Some(&w.stack))?,
            })
        })
        .collect();
    SHOWN.set(host, holder, Shown { rows }).is_ok()
}

/// The shown set of `entity` (empty for none).
pub fn shown_on(host: &mut dyn ServerHost, entity: EntityRef) -> Vec<ShownCurio> {
    let Ok(Some(shown)) = SHOWN.get_existing(host, Holder::Entity(entity.id())) else {
        return Vec::new();
    };
    shown
        .rows
        .iter()
        .filter_map(|r| {
            Some(ShownCurio {
                context: SlotContext {
                    player: 0,
                    slot: r.slot.clone(),
                    index: r.index,
                    cosmetic: r.cosmetic,
                },
                stack: store::stack_of(&*host, &r.stack)?,
                shown: r.shown,
            })
        })
        .collect()
}

fn is_player(host: &dyn ServerHost, entity: EntityRef) -> bool {
    entity.kind(host).is_some_and(|k| k.id(host) == "minecraft:player")
}

/// The curios that Curios put into the drops of `player`'s death in this tick (its `living_drops` listener, priority
/// 100), with their slots and render switches. A listener with a lower priority reads it in the same event. Empty
/// after the next server tick.
pub fn death_drops(player: u128) -> Vec<DroppedCurio> {
    death::recorded(player)
}

/// The death rules for a death without drops (a mod that kills a player another way): each curio of `player` is
/// kept, dropped or destroyed as at a death (`keep_curios`, `keepInventory`, the drop rules, Curse of Vanishing).
/// The dropped and destroyed stacks leave their slots; the dropped ones come back, and the caller places them.
pub fn take_for_death(host: &mut dyn ServerHost, player: u128) -> Vec<DroppedCurio> {
    death::take_for_death(host, player)
}

/// Puts `stack` into the slot of `context` with the checks of a click: the slot is there, active and empty, and the
/// stack may go in (the slot's validators and tags, the item's `can_equip`). The stack comes back when it cannot.
pub fn try_equip(host: &mut dyn ServerHost, context: &SlotContext, stack: ItemStack) -> Result<(), ItemStack> {
    let inventory = store::read(host, context.player);
    let empty = inventory
        .get(&context.slot)
        .is_some_and(|h| context.index < h.size() && h.stack(context.index, context.cosmetic).is_none());
    if !empty || !rules::may_enter(&*host, &inventory, context, &stack) {
        return Err(stack);
    }
    if events::write_slot(host, context, Some(stack.clone()), "curios:api") {
        Ok(())
    } else {
        Err(stack)
    }
}
