//! Curios for Horizon: accessory slots for players, a screen for them, and an API that other mods build on.
//! A port of the Java mod Curios API (LGPL-3.0-or-later; this port is GPL-3.0-only).
//!
//! Without the game, and tested in `tests`: `preset` (the slot types that Curios ships), `slot` (the data files),
//! `inventory` (the slots of an entity and their saved form), `layout` (the screen), `drops` (the death rules).

pub mod drops;
pub mod inventory;
pub mod layout;
pub mod preset;
pub mod slot;
#[cfg(test)]
mod tests;

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, _registrar: &mut dyn Registrar, _context: &RegistrationContext) {}
}
