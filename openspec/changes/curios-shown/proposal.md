# Curios: worn items shown on any entity, and the death record

## Why

The owner (2026-11-30): Knockout must be able to draw all worn curios: on a body (a mannequin), on a skeleton, and on
the copy of a carried player. Knockout's change `body-curios` (`../horizon-knockout/openspec/changes/body-curios/`)
needs a small, general API in Curios for this. Curios stays free of Knockout: any mod can use the API.

Today (the facts):

- Curios keeps worn items only for players (`src/game/store.rs:10-30`), and its client cache reads only player rows
  (`src/game/client.rs:128-136`).
- The layer goes only on the two player models (`src/game/render.rs:32-35`). The original adds it to every living
  renderer and to the player models (`horizon-work/sources/curios/.../client/CuriosClientMod.java:65-86`).
- The death listener pushes the dropped curios into the drops and forgets their slots (`src/game/death.rs:42-75`).
  `ItemDrop` has no field to mark them (`horizon/crates/horizon-mod-vocab/src/item/types.rs:193-212`).

## What changes

- **The shown set.** `api::show_on(host, entity: EntityRef, worn: Vec<ShownCurio>)` gives a non-player entity a list
  of stacks to draw, each with its `SlotContext` and its render switch. `api::shown_on(host, entity)` reads it. An
  empty list removes it. It is a saved, synced entity attachment `curios:shown` (sync on set and when a client starts
  to track the entity; `horizon/docs/modding/src/concepts/attachments.md:105-112`). It only draws: no tick, no
  modifiers, no drops, no slots.
- **The layer on every living entity type**, as in the original: each type of `entity_types()` with `is_living`
  (Horizon refuses the types that do not draw as mobs; that refusal is ignored). The layer draws a player's worn items
  as now, and an entity's shown set with the same rules (the render switch, the cosmetic stack in place of the normal
  one; `src/game/client.rs:42-66`).
- ~~A client call to draw for an entity (`api::draw_worn`)~~: dropped (2026-12-01). Knockout's carried copy is now a
  whole-entity draw (Knockout's change `whole-entity-copy`, Horizon `draw.entity()`), which runs this layer for the
  entity itself. Knockout's `body-curios` dropped it on 2026-11-30; this change follows.
- **The death record.** The death listener keeps the list of the curios it dropped for each player:
  `api::death_drops(player) -> Vec<DroppedCurio>` (`context`, `stack`, `shown`). It is cleared at the next server tick.
- **A death without drops.** `api::take_for_death(host, player) -> Vec<DroppedCurio>` applies the same death rules,
  empties the slots, and returns the dropped stacks (for Knockout's give-up, which has no `living_drops`).
- **A checked equip.** `api::try_equip(host, player, context, stack) -> Result<(), ItemStack>`: the slot exists, is
  active and empty, and the stack is valid there (tags, validators, `can_equip`), then `set_stack`. `set_stack`
  checks none of this (`src/api/query.rs:46-50`).
- The guide for mod authors (`README.md`, "Rust API") and the API doc (`src/api/mod.rs`) list the new calls.

## Non-goals

- A real curio inventory on entities (`curios:player_like`, mobs): `curios-more`.
- Any change to the frame of the layer for sleep, swim and other poses: the other change in work.
- Any change to Horizon. None is needed.

## Impact

- `src/api/` (a new file for the shown set and the death calls), `src/game/death.rs`, `src/game/client.rs`,
  `src/game/render.rs`, a new `src/game/shown.rs` (the attachment), `README.md`.
- Order: after the layer frame change, which edits `src/game/render.rs` too.

## Choices (2026-11-30)

The owner did not answer these two questions. The main session took the recommendations (the main session's choice,
2026-11-30):

1. **The layer goes on every living entity type**, as in the original, not only on mannequins and skeletons. The
   cost for an entity with nothing to draw is one map lookup a frame. It also prepares `curios-more`.
2. **A shown set only on non-player entities.** A player's worn items come from the player's slots; two sources
   would conflict. `show_on` refuses a player.

Knockout's owner answers of the same day that touch this change: the skeleton shows the curios, and only the owner
gets items put back into the slots on a take (`try_equip` is called only for the owner).
