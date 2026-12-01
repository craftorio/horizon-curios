//! The API for other native mods (declare `curios = "^0.1"` in `[dependencies]` of `horizon-mod.toml`, and use the
//! crate alias `curios`). The registries are statics of this crate; the launcher links one copy of it for all mods
//! (spike 1.3). The state of the slots lives in the engine: the player attachment `curios:inventory`.
//!
//! - Item behaviour: [`register_item`] with a [`CurioItem`] (the original's `ICurio`/`ICurioItem`).
//! - Slot validators: [`register_validator`] (the original's `CuriosSlotTypes.registerPredicate`).
//! - Drawing: [`register_renderer`] with a [`CurioRenderer`] (the original's `ICurioRenderer`). A renderer draws in
//!   vanilla's model frame of the player (+y down, the front towards -z, the posed parts in it), as in the original.
//! - Reading and writing slots: [`equipped`], [`find`], [`set_stack`], [`slot_modifier`] in `query`;
//!   [`try_equip`] with the checks of a click.
//! - Worn stacks outside the slots: [`show_on`] and [`shown_on`] (a set of stacks that a non-player entity shows,
//!   saved and synced), [`death_drops`] (the curios of a death in this tick, with their slots),
//!   [`take_for_death`] (the death rules for a death without drops).
//! - Events: listen to the engine hooks `mod_slot_will_change` (cancel a change) and `mod_slot_changed`; Curios
//!   asks `mod_slot_will_change` with `source` `curios:menu`, `curios:command` or `curios:api` (the death drops do
//!   not ask), and sends `mod_slot_changed` on the next tick with `curios:tick`.
//!
//! A ring that a right-click puts on, and a validator that a slot file can name in `validators`:
//!
//! ```
//! use craftorio_curios::api::{self, CurioItem, SlotContext};
//! use mod_api::ItemStack;
//! use std::sync::Arc;
//!
//! struct Ring;
//!
//! impl CurioItem for Ring {
//!     fn can_equip_from_use(&self, _context: &SlotContext, _stack: &ItemStack) -> bool {
//!         true
//!     }
//! }
//!
//! api::register_item("mymod:ring", Arc::new(Ring));
//! api::register_validator("mymod:rings_only", Arc::new(|_host, context, _stack| context.slot == "ring"));
//! assert!(api::item("mymod:ring").is_some());
//! assert!(api::validator("mymod:rings_only").is_some());
//! ```

mod query;
mod registry;
mod shown;

pub use query::{SlotResult, equipped, find, set_stack, slot_modifier};
pub use registry::{
    CurioItem, CurioRenderer, SlotContext, Validator, item, register_item, register_renderer, register_validator,
    renderer, validator,
};
pub use shown::{DroppedCurio, ShownCurio, death_drops, show_on, shown_on, take_for_death, try_equip};
