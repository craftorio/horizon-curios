//! The clicks of the Curios menu that the engine leaves to the mod (spike 1.1): a drag (mode 5), a number key or
//! the off-hand key over a slot (mode 2), a double click that collects (mode 6) and a throw (mode 4). The engine does
//! pickup and shift-click itself. Each goes through `ItemPlace` writes in one transaction, so the rules of each slot
//! hold.

use super::menu;
use mod_api::{HostTransaction, ItemPlace, ItemResource, MenuClickedEvent, MenuRef, ServerHost};
use std::collections::HashMap;
use std::sync::Mutex;

/// The slots of a drag in progress: player → (button kind, slots).
type Drags = HashMap<u128, (i32, Vec<usize>)>;
static DRAGS: Mutex<Option<Drags>> = Mutex::new(None);

fn drags<R>(f: impl FnOnce(&mut Drags) -> R) -> R {
    f(DRAGS
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(HashMap::new))
}

/// `menu_clicked` of a player with the Curios menu open.
pub fn clicked(host: &mut dyn ServerHost, event: &MenuClickedEvent) {
    if menu::opened(event.uuid).map(|(w, _)| w) != Some(event.window) {
        return;
    }
    let Some(menu) = host.menu(event.uuid, event.window) else {
        return;
    };
    match event.mode {
        5 => drag(host, menu, event),
        2 => {
            if let Ok(slot) = usize::try_from(event.slot) {
                swap(host, menu, event.uuid, slot, event.button);
            }
        }
        6 => {
            if let Ok(slot) = usize::try_from(event.slot) {
                collect(host, menu, slot);
            }
        }
        4 => {
            if let Ok(slot) = usize::try_from(event.slot) {
                throw(host, menu, event.uuid, slot, event.button == 1);
            }
        }
        _ => return,
    }
    // the end of a drag, or a click that is done now: the client sees the result
    if event.mode != 5 || event.button % 4 == 2 {
        menu::resend(host, event.uuid);
    }
}

fn place(menu: MenuRef, slot: usize) -> ItemPlace {
    ItemPlace::MenuSlot { menu, slot }
}

/// A drag: button 0, 4 or 8 starts it (left, right, middle), 1, 5 or 9 adds a slot, 2, 6 or 10 ends it.
fn drag(host: &mut dyn ServerHost, menu: MenuRef, event: &MenuClickedEvent) {
    let kind = event.button / 4;
    match event.button % 4 {
        0 => drags(|d| d.insert(event.uuid, (kind, Vec::new()))).map_or((), |_| ()),
        1 => {
            if let Ok(slot) = usize::try_from(event.slot) {
                drags(|d| {
                    if let Some((k, list)) = d.get_mut(&event.uuid)
                        && *k == kind
                        && !list.contains(&slot)
                    {
                        list.push(slot);
                    }
                });
            }
        }
        2 => {
            let Some((k, slots)) = drags(|d| d.remove(&event.uuid)) else {
                return;
            };
            if k == kind && !slots.is_empty() {
                spread(host, menu, &slots, kind == 1);
            }
        }
        _ => {}
    }
}

/// Puts the cursor's stack into `slots`: evenly (left drag) or one into each (right drag), as vanilla's
/// `QUICKCRAFT`. A slot that refuses keeps nothing; the rest stays on the cursor.
fn spread(host: &mut dyn ServerHost, menu: MenuRef, slots: &[usize], one: bool) {
    let cursor = menu.cursor();
    let _ = host.transaction(|host, tx| {
        let Some(resource) = cursor.resource(host) else {
            return Err(());
        };
        let total = cursor.amount(host);
        let each = if one { 1 } else { (total / slots.len() as u32).max(1) };
        let mut left = total;
        for &slot in slots {
            if left == 0 {
                break;
            }
            let to = place(menu, slot);
            match to.resource(host) {
                Some(here) if here != resource => continue,
                _ => {}
            }
            let went = to.insert(host, tx, &resource, each.min(left));
            if went > 0 && cursor.extract(host, tx, &resource, went) != went {
                return Err(());
            }
            left -= went;
        }
        Ok(())
    });
}

/// A number key over a slot: the stack of the slot and the stack of hotbar slot `button` trade places. Button 40 is
/// the off-hand key (F): the screen shows no off-hand slot, but vanilla's chest screens swap with the off hand too,
/// so this one does as well. Nothing moves when one side refuses the other's stack.
fn swap(host: &mut dyn ServerHost, menu: MenuRef, player: u128, slot: usize, button: i32) {
    let other = match button {
        0..=8 => ItemPlace::PlayerSlot { player, slot: button },
        40 => ItemPlace::PlayerSlot { player, slot: -106 },
        _ => return,
    };
    let here = place(menu, slot);
    let _ = host.transaction(|host, tx| {
        let a = here.resource(host).map(|r| (r, here.amount(host)));
        let b = other.resource(host).map(|r| (r, other.amount(host)));
        take(host, tx, &here, &a)?;
        take(host, tx, &other, &b)?;
        put(host, tx, &here, &b)?;
        put(host, tx, &other, &a)
    });
}

fn take(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    at: &ItemPlace,
    what: &Option<(ItemResource, u32)>,
) -> Result<(), ()> {
    match what {
        Some((r, n)) if at.extract(host, tx, r, *n) != *n => Err(()),
        _ => Ok(()),
    }
}

fn put(
    host: &mut dyn ServerHost,
    tx: &mod_api::Transaction,
    at: &ItemPlace,
    what: &Option<(ItemResource, u32)>,
) -> Result<(), ()> {
    match what {
        Some((r, n)) if at.insert(host, tx, r, *n) != *n => Err(()),
        _ => Ok(()),
    }
}

/// A double click: the cursor gathers its item from the menu's slots, up to a full stack (`PICKUP_ALL`).
fn collect(host: &mut dyn ServerHost, menu: MenuRef, clicked: usize) {
    let cursor = menu.cursor();
    let Some(size) = menu.slot_count(&*host) else { return };
    let _ = host.transaction(|host, tx| {
        let Some(resource) = cursor.resource(host) else {
            return Ok(());
        };
        let max = host.max_stack_size(resource.item()).unwrap_or(64);
        for slot in (0..size).filter(|s| *s != clicked) {
            let have = cursor.amount(host);
            if have >= max {
                break;
            }
            let from = place(menu, slot);
            if from.resource(host).as_ref() != Some(&resource) {
                continue;
            }
            let came = from.extract(host, tx, &resource, max - have);
            if came > 0 && cursor.insert(host, tx, &resource, came) != came {
                return Err(());
            }
        }
        Ok(())
    });
}

/// A throw: one item (or the whole stack) of the slot goes out of the player's hand.
fn throw(host: &mut dyn ServerHost, menu: MenuRef, player: u128, slot: usize, all: bool) {
    let from = place(menu, slot);
    let Some(handle) = host.player(player) else { return };
    let taken = host.transaction(|host, tx| {
        let resource = from.resource(host).ok_or(())?;
        let n = if all { from.amount(host) } else { 1 };
        let came = from.extract(host, tx, &resource, n);
        resource.to_stack(came).ok_or(())
    });
    if let Ok(stack) = taken
        && let Ok(Some(back)) = handle.drop_stack(host, stack, true)
    {
        let _ = handle.give_stack(host, back);
    }
}
