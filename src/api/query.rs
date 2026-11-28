//! Reading and writing the curio slots of a player.

use super::SlotContext;
use crate::game::{events, store};
use crate::inventory::{ModifierOp, SizeModifier};
use mod_api::{ItemStack, ServerHost};

/// A worn stack and where it is (the original's `SlotResult`).
#[derive(Clone, Debug)]
pub struct SlotResult {
    pub context: SlotContext,
    pub stack: ItemStack,
}

/// Every stack in the normal (not cosmetic) slots of `player`, in the order of the slot types. Inactive slots are
/// left out.
pub fn equipped(host: &mut dyn ServerHost, player: u128) -> Vec<SlotResult> {
    let inventory = store::read(host, player);
    let mut out = Vec::new();
    for h in &inventory.handlers {
        for index in 0..h.size() {
            if !h.is_active(index) {
                continue;
            }
            if let Some(stack) = store::stack_in(&*host, h, index, false) {
                out.push(SlotResult {
                    context: SlotContext {
                        player,
                        slot: h.id.clone(),
                        index,
                        cosmetic: false,
                    },
                    stack,
                });
            }
        }
    }
    out
}

/// The worn stacks of `player` that `test` takes.
pub fn find(host: &mut dyn ServerHost, player: u128, test: impl Fn(&ItemStack) -> bool) -> Vec<SlotResult> {
    equipped(host, player).into_iter().filter(|r| test(&r.stack)).collect()
}

/// Puts `stack` into a slot, without the checks of a click; the old stack is lost to the caller. False for a slot
/// that is not there, or when a `mod_slot_will_change` listener refuses it.
pub fn set_stack(host: &mut dyn ServerHost, context: &SlotContext, stack: Option<ItemStack>) -> bool {
    events::write_slot(host, context, stack, "curios:api")
}

/// Adds (`amount` is not `None`) or removes a modifier of the slot count of `slot` for `player`. A permanent
/// modifier is saved; a transient one goes at logout. Stacks of slots that go come back into the inventory.
pub fn slot_modifier(
    host: &mut dyn ServerHost,
    player: u128,
    slot: &str,
    id: &str,
    amount: Option<(f64, ModifierOp)>,
    permanent: bool,
) -> bool {
    let back = store::change(host, player, |inv| match amount {
        Some((amount, op)) => inv.set_modifier(
            slot,
            SizeModifier {
                id: id.to_owned(),
                amount,
                op,
            },
            permanent,
        ),
        None => inv.remove_modifier(slot, id),
    });
    match back {
        Some(stacks) => {
            store::give_back(host, player, stacks);
            true
        }
        None => false,
    }
}
