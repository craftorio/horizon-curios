//! Which stack may go into or leave a slot (`CuriosStacksResourceHandler.isValid` and `extract`,
//! `CuriosSlots.getSlotTypes`, the predicates `curios:tag`, `curios:all`, `curios:none`).

use super::data;
use crate::api::{self, SlotContext};
use crate::inventory::Inventory;
use mod_api::{Compound, Host, Identifier, ItemStack, Tag};

/// The id of a stack's item (`minecraft:diamond`).
pub fn item_id(host: &dyn Host, stack: &ItemStack) -> Option<String> {
    match stack.to_nbt(host)?.get(&"id".into())? {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

/// Whether the stack's item is in item tag `tag` (`curios:ring`).
pub fn in_tag(host: &dyn Host, stack: &ItemStack, tag: &str) -> bool {
    let Ok(id) = Identifier::parse(tag) else { return false };
    let tags = host.tags();
    tags.key(&id)
        .and_then(|key| tags.is_in_tag(stack.item(), key))
        .unwrap_or(false)
}

/// The component patch of a stack.
fn patch(stack: &ItemStack) -> Option<&Compound> {
    stack.components().map(|c| c.as_nbt())
}

/// Whether the stack has enchantment `id` (`minecraft:binding_curse`) in its `minecraft:enchantments`.
pub fn has_enchantment(stack: &ItemStack, id: &str) -> bool {
    let Some(Tag::Compound(e)) = patch(stack).and_then(|p| p.get(&"minecraft:enchantments".into())) else {
        return false;
    };
    let levels = match e.get(&"levels".into()) {
        Some(Tag::Compound(levels)) => levels,
        _ => e,
    };
    levels.contains_key(&id.into())
}

/// Whether one validator of slot type `slot` takes the stack.
fn validators_take(host: &dyn Host, context: &SlotContext, stack: &ItemStack) -> bool {
    let Some(slot) = data::slot_type(&context.slot) else {
        return false;
    };
    slot.validators.iter().any(|v| match v.as_str() {
        "curios:all" => true,
        "curios:none" => false,
        "curios:tag" => in_tag(host, stack, &format!("curios:{}", context.slot)) || in_tag(host, stack, "curios:curio"),
        other => api::validator(other).is_some_and(|f| f(host, context, stack)),
    })
}

/// Whether the stack may go into the slot of `context`, in `inventory` (the player's): a validator takes it (for
/// the slot `curio`, also an item that fits another slot and is not in `curios:generic_exclusions`), the slot is
/// active, and the item's behaviour agrees.
pub fn may_enter(host: &dyn Host, inventory: &Inventory, context: &SlotContext, stack: &ItemStack) -> bool {
    let Some(handler) = inventory.get(&context.slot) else {
        return false;
    };
    if context.index >= handler.size() || !handler.is_active(context.index) {
        return false;
    }
    let mut fits = validators_take(host, context, stack);
    if !fits && context.slot == "curio" && !in_tag(host, stack, "curios:generic_exclusions") {
        fits = inventory.handlers.iter().filter(|h| h.id != "curio").any(|h| {
            let other = SlotContext {
                slot: h.id.clone(),
                index: 0,
                ..context.clone()
            };
            validators_take(host, &other, stack)
        });
    }
    if !fits {
        return false;
    }
    let behaviour = item_id(host, stack).and_then(|id| api::item(&id));
    behaviour.is_none_or(|b| b.can_equip(host, context, stack))
}

/// Whether the stack may leave its slot: no Curse of Binding (except in creative mode), and the item's behaviour
/// agrees.
pub fn may_leave(host: &dyn Host, context: &SlotContext, stack: &ItemStack, creative: bool) -> bool {
    if !creative && has_enchantment(stack, "minecraft:binding_curse") {
        return false;
    }
    let behaviour = item_id(host, stack).and_then(|id| api::item(&id));
    behaviour.is_none_or(|b| b.can_unequip(host, context, stack))
}

/// The slot types that a stack fits, for the tooltip line "Slot:" (`CuriosClientEvents`): the slot types of the
/// table whose validators take it, without those that take every item (`curios:all`). An item in `curios:curio`
/// shows only `curio`.
pub fn slots_of(host: &dyn Host, stack: &ItemStack, player: u128) -> Vec<String> {
    if in_tag(host, stack, "curios:curio") {
        return vec!["curio".to_owned()];
    }
    data::with(|t| {
        let mut list: Vec<&crate::slot::SlotType> = t.types.values().collect();
        list.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        list.into_iter()
            .filter(|s| !s.validators.contains("curios:all") && s.id != "curio")
            .map(|s| s.id.clone())
            .collect::<Vec<_>>()
    })
    .into_iter()
    .filter(|id| {
        let context = SlotContext {
            player,
            slot: id.clone(),
            index: 0,
            cosmetic: false,
        };
        validators_take(host, &context, stack)
    })
    .collect()
}
