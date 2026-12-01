# Tasks

Do this after the change that fixes the frame of the layer (it edits `src/game/render.rs` too). Files at most 400
lines. Long shell work goes into a script file in the scratchpad.

## 1. The death record and the death rules

- [x] 1.1 Move the loop of `src/game/death.rs:42-76` into one function that returns the dropped curios with their
      contexts and render switches. The listener pushes them into the drops and keeps the record; `server_tick`
      clears it. Test in `src/tests/drops_tests.rs` where it needs no game.
      Done: `death::take_for_death` returns the dropped curios; the listener pushes them and keeps the record. The
      loop needs the game (stacks, item behaviour), so it has no test without the game; the death rules stay tested
      in `drops_tests.rs`.
- [x] 1.2 `api::death_drops(player)` and `api::take_for_death(host, player)`. Check in game: a test command or a log
      line shows the record of a death with Paper Curios items.
      Done: in game Knockout reads the record of a death with the Paper Curios set (the body's places), and
      `take_for_death` takes them at a give-up by leaving (Knockout's check 3.4).

## 2. The shown set

- [x] 2.1 `src/game/shown.rs`: the attachment `curios:shown` (codec, `sync: true`, not copied on death) on
      `Holder::Entity`; `api::show_on`, `api::shown_on`; a player is refused. Test of the codec.
      Done: `src/game/shown.rs`, `src/api/shown.rs`; codec tests in `src/tests/shown_tests.rs`.
- [x] 2.2 The client cache reads the entity rows of `curios:shown` too (`src/game/client.rs:128-136`), by entity id.
      Check in game: `/summon minecraft:mannequin` and a test command that sets a shown ring; the ring shows, also
      for a second client and after a restart.
      Done, checked with Knockout's bodies instead of a test command: the mannequin and the skeleton show the set, for
      a second client and after a restart (`../horizon-work/screenshots/47-body-curios/`).

## 3. Drawing

- [x] 3.1 The layer on every living entity type (`entity_types()` with `is_living`); a refused type is skipped.
      Check: the mannequin and a skeleton draw a shown set; a zombie with none draws as before.
      Done: the layer goes on every living type; Horizon refuses the armour stand and the ender dragon (logged, skipped).
      Mannequin and skeleton draw a shown set. Not checked: a zombie with none (no change of its look was seen).
- [x] 3.2 ~~`api::draw_worn(entity_id, parts, draw)`~~: dropped (2026-12-01, the coder). Knockout's carried copy
      is a whole-entity draw now (`whole-entity-copy`), which runs this layer; Knockout's `body-curios` dropped the
      call on 2026-11-30. The proposal and the spec say so.

## 4. The checked equip

- [x] 4.1 `api::try_equip`: slot exists, active, empty, valid (the rules of a click), then the write with source
      `curios:api`. Tests where they need no game; in game: a ring into a free and into a full slot.
      Done: `api::try_equip` (`rules::may_enter`, empty slot, `write_slot` with `curios:api`). In game through Knockout:
      the owner's curios go back into free slots; a backpack that the back slot does not take by tags is refused.
      Not checked: a ring into a full slot in game.

## 5. Checks and shipping

- [x] 5.1 The guide (`README.md`, "Rust API") and `src/api/mod.rs` list the new calls with a short example.
- [x] 5.2 `make check`; `openspec validate --strict curios-shown`.
- [x] 5.3 In game after each launch and join: `horizon-ctl screen`; on `"missing-mods"` fix the mod set or use a fresh
      world. Screenshots in `../horizon-work/screenshots/<NN>-curios-shown/`.
      Done in `../horizon-work/screenshots/47-body-curios/` (with Knockout's checks).
- [ ] 5.4 Shipping: with Knockout's `body-curios`; the main session ships. Say who checked it.
