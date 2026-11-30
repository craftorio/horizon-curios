# Tasks

Do this after the change that fixes the frame of the layer (it edits `src/game/render.rs` too). Files at most 400
lines. Long shell work goes into a script file in the scratchpad.

## 1. The death record and the death rules

- [ ] 1.1 Move the loop of `src/game/death.rs:42-76` into one function that returns the dropped curios with their
      contexts and render switches. The listener pushes them into the drops and keeps the record; `server_tick`
      clears it. Test in `src/tests/drops_tests.rs` where it needs no game.
- [ ] 1.2 `api::death_drops(player)` and `api::take_for_death(host, player)`. Check in game: a test command or a log
      line shows the record of a death with Paper Curios items.

## 2. The shown set

- [ ] 2.1 `src/game/shown.rs`: the attachment `curios:shown` (codec, `sync: true`, not copied on death) on
      `Holder::Entity`; `api::show_on`, `api::shown_on`; a player is refused. Test of the codec.
- [ ] 2.2 The client cache reads the entity rows of `curios:shown` too (`src/game/client.rs:128-136`), by entity id.
      Check in game: `/summon minecraft:mannequin` and a test command that sets a shown ring; the ring shows, also
      for a second client and after a restart.

## 3. Drawing

- [ ] 3.1 The layer on every living entity type (`entity_types()` with `is_living`); a refused type is skipped.
      Check: the mannequin and a skeleton draw a shown set; a zombie with none draws as before.
- [ ] 3.2 `api::draw_worn(entity_id, parts, draw)`: the loop of `render.rs` as one function; the layer calls it too.
      Check: the layer still draws on players (the paperdoll screen and the world).

## 4. The checked equip

- [ ] 4.1 `api::try_equip`: slot exists, active, empty, valid (the rules of a click), then the write with source
      `curios:api`. Tests where they need no game; in game: a ring into a free and into a full slot.

## 5. Checks and shipping

- [ ] 5.1 The guide (`README.md`, "Rust API") and `src/api/mod.rs` list the new calls with a short example.
- [ ] 5.2 `make check`; `openspec validate --strict curios-shown`.
- [ ] 5.3 In game after each launch and join: `horizon-ctl screen`; on `"missing-mods"` fix the mod set or use a fresh
      world. Screenshots in `../horizon-work/screenshots/<NN>-curios-shown/`.
- [ ] 5.4 Shipping: with Knockout's `body-curios`; the main session ships. Say who checked it.
