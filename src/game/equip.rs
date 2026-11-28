//! Equip from use (`CuriosCommonEvents.rightClickItem`): a right-click with an item whose behaviour says
//! `can_equip_from_use` puts it into the first free slot that takes it, or swaps it with the stack of the first slot
//! that takes it, and plays the equip sound. Items with no registered behaviour are not equipped this way, as in
//! the original (its default `canEquipFromUse` is false).

use super::{client, places, rules, store};
use crate::api::{self, SlotContext};
use crate::inventory::Inventory;
use mod_api::{
    Flow, Host, HostSide, HostTransaction, InteractionResult, ItemPlace, ItemResource, ItemStack, RightClickItemEvent,
    ServerHost, SoundSource,
};

/// The slots, in the screen's order, that take `stack` from use: (slot type, index, empty).
fn targets(host: &dyn Host, inventory: &Inventory, player: u128, stack: &ItemStack) -> Vec<(SlotContext, bool)> {
    let Some(behaviour) = rules::item_id(host, stack).and_then(|id| api::item(&id)) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for h in &inventory.handlers {
        for index in 0..h.size() {
            let context = SlotContext {
                player,
                slot: h.id.clone(),
                index,
                cosmetic: false,
            };
            if rules::may_enter(host, inventory, &context, stack) && behaviour.can_equip_from_use(&context, stack) {
                out.push((context, h.stack(index, false).is_none()));
            }
        }
    }
    out
}

/// `right_click_item`.
pub fn right_click(host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
    let click = event.click;
    let stack = click.stack;
    if stack.count() == 0 {
        return Flow::Continue;
    }
    let done = match host {
        HostSide::Client(host) => {
            let view: &dyn Host = &*host;
            !targets(view, &client::own(), click.player, stack).is_empty()
        }
        HostSide::Server(host) => equip(host, click.player, click.hand, stack),
    };
    if !done {
        return Flow::Continue;
    }
    *event.cancellation_result = match click.side == mod_api::LogicalSide::Client {
        true => InteractionResult::Success,
        false => InteractionResult::SuccessServer,
    };
    event.cancelled = true;
    Flow::Cancel
}

fn equip(host: &mut dyn ServerHost, player: u128, hand: mod_api::Hand, stack: &ItemStack) -> bool {
    let inventory = store::read(host, player);
    let list = targets(&*host, &inventory, player, stack);
    let creative = host.player(player).and_then(|p| p.is_creative(&*host)).unwrap_or(false);
    let Some((context, _)) = list.iter().find(|(_, empty)| *empty).or_else(|| list.first()) else {
        return false;
    };
    let Some(slot) = places::place_of(host, player, &context.slot, context.index, false) else {
        return false;
    };
    let held = ItemPlace::PlayerHand { player, hand };
    let resource = ItemResource::of(stack);
    let count = stack.count();
    let done = host
        .transaction(|host, tx| {
            let present = slot.resource(host).map(|r| (r.clone(), slot.amount(host)));
            if let Some((r, n)) = &present
                && slot.extract(host, tx, r, *n) != *n
            {
                return Err(());
            }
            if !creative && held.extract(host, tx, &resource, count) != count {
                return Err(());
            }
            if slot.insert(host, tx, &resource, count) != count {
                return Err(());
            }
            if let Some((r, n)) = &present
                && held.insert(host, tx, r, *n) != *n
            {
                return Err(());
            }
            Ok(())
        })
        .is_ok();
    if done {
        let sound = rules::item_id(&*host, stack)
            .and_then(|id| api::item(&id))
            .map(|b| b.equip_sound(context, stack))
            .unwrap_or_default();
        if let Some(p) = host.player(player) {
            p.play_sound(host, &sound, SoundSource::Players, 1.0, 1.0);
        }
    }
    done
}
