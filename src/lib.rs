//! Curios for Horizon: accessory slots for players, a screen for them, and an API that other mods build on.
//! A port of the Java mod Curios API (LGPL-3.0-or-later; this port is GPL-3.0-only).
//!
//! This is the skeleton. The plan is the OpenSpec change `openspec/changes/curios-core/`.
//! Without the game, and tested in `tests`: `preset` (the slot types that Curios ships).

pub mod preset;
#[cfg(test)]
mod tests;

use mod_api::{Hooks, Registrar, RegistrationContext};

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    /// Nothing to register yet. The tasks of `curios-core` add the attachment, the menu type and the hooks.
    fn register(&self, _registrar: &mut dyn Registrar, _context: &RegistrationContext) {}
}
