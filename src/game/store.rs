//! The curio inventory of each player: the attachment `curios:inventory` (saved, synced to the player and to the
//! players who see them, copied on respawn), and the small numbers of online players that the item place keys use.

use crate::inventory::nbt::{decode, encode};
use crate::inventory::{Handler, Inventory};
use mod_api::{AttachmentCodec, AttachmentType, Compound, Holder, Host, ItemStack, ServerHost};
use std::sync::Mutex;

/// The inventory of a player.
pub static INVENTORY: AttachmentType<Inventory> = AttachmentType {
    namespace: "curios",
    name: "inventory",
    default: Inventory::default,
    codec: Some(AttachmentCodec {
        encode: |inventory| Ok(encode(inventory)),
        decode: |data: &Compound| Ok(decode(data)),
    }),
    copy_on_death: true,
    sync: true,
};

/// The inventory of `player`; empty when the player is not here.
pub fn read(host: &mut dyn ServerHost, player: u128) -> Inventory {
    INVENTORY.get(host, Holder::Player(player)).unwrap_or_default()
}

/// Writes the inventory of `player` (in the open transaction, if any). False when it could not be written.
pub fn write(host: &mut dyn ServerHost, player: u128, inventory: Inventory) -> bool {
    INVENTORY.set(host, Holder::Player(player), inventory).is_ok()
}

/// Changes the inventory of `player` with `f` and writes it; `f`'s answer comes back.
pub fn change<R>(host: &mut dyn ServerHost, player: u128, f: impl FnOnce(&mut Inventory) -> R) -> R {
    let mut inventory = read(host, player);
    let out = f(&mut inventory);
    write(host, player, inventory);
    out
}

/// The stack of a saved compound.
pub fn stack_of(host: &dyn Host, nbt: &Compound) -> Option<ItemStack> {
    ItemStack::from_nbt(host, nbt).filter(|s| s.count() > 0)
}

/// The saved compound of a stack; `None` for an empty one.
pub fn nbt_of(host: &dyn ServerHost, stack: Option<&ItemStack>) -> Option<Compound> {
    stack.filter(|s| s.count() > 0).and_then(|s| s.to_nbt(host))
}

/// The stack in slot `index` of `handler`.
pub fn stack_in(host: &dyn ServerHost, handler: &Handler, index: usize, cosmetic: bool) -> Option<ItemStack> {
    handler.stack(index, cosmetic).and_then(|c| stack_of(host, c))
}

/// Gives stacks to `player`: into the inventory, or on the ground when it is full.
pub fn give_back(host: &mut dyn ServerHost, player: u128, stacks: Vec<Compound>) {
    if stacks.is_empty() {
        return;
    }
    let Some(handle) = host.player(player) else { return };
    for nbt in stacks {
        if let Some(stack) = stack_of(&*host, &nbt) {
            let _ = handle.give_stack(host, stack);
        }
    }
}

/// The online players by a small number (the keys of the item places hold it).
static NUMBERS: Mutex<Vec<u128>> = Mutex::new(Vec::new());

/// The number of `player`; a new player takes a free number.
pub fn number(player: u128) -> u32 {
    let mut list = NUMBERS.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(i) = list.iter().position(|p| *p == player) {
        return i as u32;
    }
    if let Some(i) = list.iter().position(|p| *p == 0) {
        list[i] = player;
        return i as u32;
    }
    list.push(player);
    (list.len() - 1) as u32
}

/// The player of a number.
pub fn player_of(number: u32) -> Option<u128> {
    let list = NUMBERS.lock().unwrap_or_else(|p| p.into_inner());
    list.get(number as usize).copied().filter(|p| *p != 0)
}

/// Frees the number of a player who left.
pub fn forget(player: u128) {
    let mut list = NUMBERS.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(i) = list.iter().position(|p| *p == player) {
        list[i] = 0;
    }
}
