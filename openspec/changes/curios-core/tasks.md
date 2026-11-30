# Tasks: the core of Curios

Each task ends with a check. "In game" means a scratch home under `../horizon-work/`, a client built with
craftorio-launcher's `scripts/horizon-native-client.sh` with `../horizon-ui` and this mod, and a check for the
"Mods are missing" screen after each launch and join (AGENTS.md). Screenshots go to
`../horizon-work/screenshots/<NN>-curios/`.

## 1. Spikes (they decide the design)

- [x] 1.1 Slot backing prototype (design D5 A). A test menu type with 4 slots, a place provider `curios:panel` with a
      carrier item `curios:panel`, an `ITEM_ITEMS` provider over a small `Mutex<Vec<…>>` store, and
      `player_back_mod_menu_slots` with `MenuSlotPlace::ModItem`. Also find how a place provider knows the player of
      a key (design D4). Check in game: a click puts an item in and takes it out; a shift-click moves it to the
      inventory and back; a wrong item (a rule refuses it) stays on the cursor; a drag and a number key do what
      `menu_clicked` says; closing with an item on the cursor puts it into the inventory; a second player sees no
      change in their own slots. Write the result into `design.md` (D5): A or B. Throw the prototype away.
- [x] 1.2 Mod menu with the player's armour, off hand and 2 × 2 crafting slots (open question 4). Check in game:
      armour goes on in the menu; the crafting result works and the grid items go back to the inventory on close
      (the bug that Curios 17.0.2 fixed). Write the result into `design.md`.
      Later (the owner, 2026-11-29): the screen shows no armour, off hand, model or crafting grid (task 4.8).
- [x] 1.3 Shared statics across mods (design D1). A test mod that declares `curios = "^0.1"` registers a validator;
      Curios uses it. Check in game (or in the launcher's build with a log line) that one copy of the registry exists.
      Write the result into `design.md`.

## 2. Slot data (no game)

- [x] 2.1 `src/slot/`: parse a slot file with all fields and defaults. Tests: each field, the defaults, a bad file is
      refused with its path and logged.
- [x] 2.2 Merge slot files with the rules of `SlotType.Builder.apply` (order, size and operation, replace, the and/or
      flags, last-wins fields, validators, entities). Tests from cases of the original, with the namespace order.
- [x] 2.3 Parse and apply entities files (string entries, `{create, slot}`, `replace`, tags). Tests, including
      `replace` for an entity with no slots (no crash).
- [x] 2.4 Copy the eleven slot files and the tag `player_like` of the original to `data/curios/`. Add the tags
      `curios:curio` and `curios:generic_exclusions` (empty) where the original reads them. Test: the presets load
      to the table in `src/preset.rs`. Rows in `NOTICE.md`.
- [x] 2.5 The server reload listener: read `curios/slots/` and `curios/entities/` of all namespaces. Check in game
      with a test data pack: `/reload` changes a slot's size.

## 3. The inventory (no game, then the attachment)

- [x] 3.1 `src/inventory/`: handlers, stacks as NBT, sizes, the slot count from modifiers (the formula of D3).
      Tests: each operation, a size that goes down gives back its items, cosmetic items are not lost.
- [x] 3.2 The codec of the attachment with the keys of the original. Tests: a value goes to a `Compound` and back.
- [x] 3.3 The attachment `curios:inventory` (sync, copy on death), filled from the slot table at login and after a
      reload. Check in game: a player with the test data pack has the slots after a relog and a server restart.
- [x] 3.4 The place provider `curios:slot` (D4) with the rules of D6. Tests over a fake store; check in game with a
      command that puts an item into a slot through `ItemPlace::Mod`.

## 4. The screen

- [x] 4.1 Copy the screen textures and sprites, the atlas file and the slot icons (`scripts/copy_assets.py`, rows in
      `NOTICE.md`). Copy the lang files en, ru, uk and add the missing keys.
- [x] 4.2 The menu type `curios:curios` and its layout (`MenuLayout`, the panel formula of D5). Tests of the layout
      for 1, 8, 9, 48 and 49 slots.
- [x] 4.3 Open the menu from the server; back its slots with the way that task 1.1 chose; slot rules. Check in game:
      a ring goes into the ring slot and not into the necklace slot.
- [ ] 4.4 Pages and the page buttons; shift-click into a full page goes to a page with room. Check in game with 60
      slots. Done in game: two pages and the page buttons (63 slots). Open: the engine's shift-click goes only into
      the slots of the open page (design.md, spike results).
- [x] 4.5 The render switch buttons, the empty slot icons and the tooltips "Slot" and "Inactive". Check with a
      screenshot next to a screenshot of the original's screen. (No screenshot of the original was at hand: the
      screen draws the original's texture parts at the original's places; screenshots 08–19 of 21-curios.)
- [x] 4.6 The button on the survival inventory screen and the button back. Check in game: both buttons work; the item on
      the cursor stays on the cursor (the original's `grabbed_item`); no button for a player with no slots.
      Later (2026-11-29, task 4.8): the button back did not work. `open_inventory` refuses while a screen is open, and
      the first check could not tell the two screens apart. Now the client closes the Curios screen first. Open: the
      stack on the cursor goes onto the server's inventory cursor, but the client does not draw it there; the next
      click in the inventory puts it down, and the Curios button or a close brings it back.
- [x] 4.7 The key mapping `curios:open` (G): open, and close in the screen. Check in game, and in the controls screen
      under "Curios".
- [x] 4.8 The Curios screen without the survival inventory copy (the owner's decision, 2026-11-29; design.md D5
      "The inventory part"): the curio panel and the player's inventory and hotbar only; 54 menu slots (48 curio,
      6 unused that take nothing); the button back in the label row. Check in game: open with G and with the
      button, go back, a curio in and out by click, shift-click, drag and a number key, pages, close with an item on
      the cursor. Screenshots before and after (`26-curios-screen`). Done in game (2026-11-29): all of these
      work; the off-hand key (F) over a curio slot swaps with the off hand; shift-click on page 2 works.

## 5. Equipping and behaviour

- [x] 5.1 Validators `curios:tag`, `curios:all`, `curios:none`, the `curio` slot rule and the registry of mod
      validators. Tests.
- [x] 5.2 Curse of Binding and "can unequip"; creative mode. Tests and a check in game.
- [x] 5.3 The `CurioItem` trait and its registry; `tick`, `on_equip`, `on_unequip` from the player tick; the engine
      events `mod_slot_will_change` and `mod_slot_changed`. Check with a test item in the test data pack.
- [x] 5.4 Equip from use (right-click) with the sound. Check in game.

## 6. Attribute modifiers

- [x] 6.1 The component type `curios:attribute_modifiers` and the slot type predicate. Tests of the JSON from the
      original's docs.
- [x] 6.2 Apply and remove transient modifiers with the ids `<id>/<slot>/<index>`; apply again after login and
      respawn. Check in game: a test ring with +4 max health gives two more hearts and loses them when taken off.
- [ ] 6.3 Slot count modifiers `curios:<slot>` from curio items and from vanilla armour. Check in game: a test helmet
      gives one more ring slot. Done for curio items (in game: one more ring slot while worn). Open: vanilla armour
      needs an attribute `curios:<slot>` in the registry, and a mod cannot add an attribute (design.md).
- [x] 6.4 Tooltips "Slot: …" and "When worn as …". Check with a screenshot in en, ru and uk.

## 7. Death

- [x] 7.1 `src/drops.rs`: the rule order, `keepCurios`, `keepInventory`, Curse of Vanishing, `destroy`. Tests for each
      case.
- [x] 7.2 The `living_drops` listener (priority 100) and the server setting `keepCurios`. Check in game: with
      Knockout, a dead player's ring is in the body; with `keepInventory`, the ring stays in the slot after respawn.

## 8. Commands

- [x] 8.1 `/curios list | set | add | remove | replace | clear | drop | reset` with the slot type argument. Check each
      in game as an operator, and that a player who is not an operator cannot run them.
- [x] 8.2 `/curios reset` gives the items in the slots back (inventory, else the ground) instead of deleting them
      (owner, 2026-11-30). Unit test of `Inventory::all_stacks`. Check in game: `/curios add ring 20`, a nugget on
      page 1 and one on page 2, `/curios reset` gives both back; with a full inventory they fall on the ground.

## 9. Drawing and the API

- [x] 9.1 The client cache from the synced attachment, the player render layer and the `CurioRenderer` registry.
      Check in game with a test renderer (a cube on the head) on our player and on a second player; the render
      switch hides it for both.
- [x] 9.2 The public API in `src/api/` with doc comments: slot types, find and change equipped items, modifiers,
      behaviour, validators, renderers, events. Doc tests. A short guide in `README.md` for mod authors.

## 10. Finish

- [x] 10.1 `make check` (the line limit, the license copies, fmt, clippy with `-D warnings`, tests) and
      `openspec validate --all --strict`.
- [ ] 10.2 In game with the test data pack, all checks of the spec scenarios, two players, with Knockout and JEA.
      Done in game (2026-11-29, Host and Guest, with Knockout, JEA and a test mod): every scenario but three. Open:
      "Shift-click" to another page and "A helmet gives a ring slot" need engine changes (docs/horizon-fork.md of
      craftorio-launcher); "Many slots" shows the page text as the tooltip of the page buttons, as the original does.
- [ ] 10.3 Ship after the owner agrees: a GitHub repository `craftorio/horizon-curios`, a line in `mods.toml` of
      `../horizon-server`, the client and the server together (`make horizon-release` in craftorio-launcher). Check
      on the dev server with two players. Archive this change.
