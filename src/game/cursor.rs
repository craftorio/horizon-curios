//! The item on the cursor stays on the cursor when the player goes from the inventory screen to the Curios screen
//! and back (the original's `grabbed_item`). The stack leaves the old menu's cursor before that menu closes (a
//! closing menu puts its cursor stack into the inventory), and goes onto the new menu's cursor when that menu is
//! there. If it cannot, the player gets it.

use mod_api::{HostTransaction, ItemResource, ItemStack, ServerHost};
use std::collections::HashMap;
use std::sync::Mutex;

/// Stacks between two menus: player → (stack, the window it goes to).
static HELD: Mutex<Option<HashMap<u128, (ItemStack, i32)>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut HashMap<u128, (ItemStack, i32)>) -> R) -> R {
    f(HELD
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(HashMap::new))
}

/// Takes the cursor stack of `player`'s menu `window` (0 is the inventory), to put it onto window `to` later.
pub fn take(host: &mut dyn ServerHost, player: u128, window: i32, to: i32) {
    let Some(menu) = menu_of(host, player, window) else {
        return;
    };
    let cursor = menu.cursor();
    let Some(resource) = cursor.resource(host) else { return };
    let amount = cursor.amount(host);
    let Some(stack) = resource.to_stack(amount) else { return };
    let taken = host
        .transaction(|host, tx| match cursor.extract(host, tx, &resource, amount) == amount {
            true => Ok(()),
            false => Err(()),
        })
        .is_ok();
    if taken {
        let old = with(|m| m.insert(player, (stack, to)));
        if let Some((old, _)) = old {
            give(host, player, old);
        }
    }
}

/// The window that the held stack of `player` waits for, if any.
pub fn waiting(player: u128) -> Option<i32> {
    with(|m| m.get(&player).map(|(_, w)| *w))
}

/// Menu `window` of `player`: a mod's menu, or the inventory (0), which `ServerHost::menu` does not give.
fn menu_of(host: &dyn ServerHost, player: u128, window: i32) -> Option<mod_api::MenuRef> {
    match window {
        0 => host
            .player(player)?
            .container_menu(host)
            .filter(|m| m.container_id(host) == Some(0)),
        _ => host.menu(player, window),
    }
}

/// The players whose held stack waits for window `window`.
pub fn waiting_for(window: i32) -> Vec<u128> {
    with(|m| m.iter().filter(|(_, (_, w))| *w == window).map(|(p, _)| *p).collect())
}

/// Puts the held stack of `player` onto the cursor of menu `window`; the player gets it when that fails.
pub fn put(host: &mut dyn ServerHost, player: u128, window: i32) {
    let Some((stack, _)) = with(|m| m.remove(&player)) else {
        return;
    };
    let Some(menu) = menu_of(host, player, window) else {
        give(host, player, stack);
        return;
    };
    let cursor = menu.cursor();
    let resource = ItemResource::of(&stack);
    let amount = stack.count();
    let put = host
        .transaction(|host, tx| match cursor.insert(host, tx, &resource, amount) == amount {
            true => Ok(()),
            false => Err(()),
        })
        .is_ok();
    if !put {
        give(host, player, stack);
    }
}

/// The player gets the held stack (a menu that did not open, a player who left).
pub fn give_back(host: &mut dyn ServerHost, player: u128) {
    if let Some((stack, _)) = with(|m| m.remove(&player)) {
        give(host, player, stack);
    }
}

fn give(host: &mut dyn ServerHost, player: u128, stack: ItemStack) {
    if let Some(p) = host.player(player) {
        let _ = p.give_stack(host, stack);
    }
}
