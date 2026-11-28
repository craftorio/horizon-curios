//! The API for other native mods (declare `curios = "^0.1"` in `[dependencies]` of `horizon-mod.toml`, and use the
//! crate alias `curios`). The registries are statics of this crate; the launcher links one copy of it for all mods
//! (spike 1.3). The state of the slots lives in the engine: the player attachment `curios:inventory`.
//!
//! - Item behaviour: [`register_item`] with a [`CurioItem`] (the original's `ICurio`/`ICurioItem`).
//! - Slot validators: [`register_validator`] (the original's `CuriosSlotTypes.registerPredicate`).
//! - Drawing: [`register_renderer`] with a [`CurioRenderer`] (the original's `ICurioRenderer`).
//! - Reading and writing slots: [`equipped`], [`find`], [`set_stack`], [`slot_modifier`] in `query`.
//! - Events: listen to the engine hooks `mod_slot_will_change` (cancel a change) and `mod_slot_changed`; Curios
//!   asks `mod_slot_will_change` with `source` `curios:menu`, `curios:command` or `curios:api` (the death drops do
//!   not ask), and sends `mod_slot_changed` on the next tick with `curios:tick`.

mod query;
mod registry;

pub use query::{SlotResult, equipped, find, set_stack, slot_modifier};
pub use registry::{
    CurioItem, CurioRenderer, SlotContext, Validator, item, register_item, register_renderer, register_validator,
    renderer, validator,
};
