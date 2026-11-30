# Tasks: the paperdoll screen

Start after the owner approves this change. Each task ends with a check. "In game" means a scratch home under
`../horizon-work/`, a client built with craftorio-launcher's `scripts/horizon-native-client.sh` with `../horizon-ui`
and this mod, the test data pack of `curios-core`, and a check for the "Mods are missing" screen after each launch
and join (AGENTS.md). Screenshots go to `../horizon-work/screenshots/<NN>-curios-paperdoll/`. Long shell work goes
into a script file. No Rust file longer than 400 lines.

## 1. The model of the doll (no game)

- [x] 1.1 `src/doll.rs`: the table of design.md D2 (container slot, slot type, index, column, row). Test: 11 places, the
      container slots 4 to 14 in the order of the original's `order` values, each (type, index) once.
- [x] 1.2 The state of each place (`open`, `locked`, `hidden`) from an `Inventory` and the set of known slot types.
      Tests: the default player (body, hands, feet locked); one ring slot (second ring locked); `use_native_gui` false
      (hidden); a type not in the slot data (hidden); a handler of size 0 (locked).
- [x] 1.3 The extra list and the strip pages (9 a page), and the maps both ways: container slot → (type, index) and
      (type, index) → container slot and page. Tests: 12 rings (2 pages, ring 11 on page 2 at place 0); 3 `curio`
      slots and a slot type `wing` of another mod (order and id); a doll type with 2 slots (index 1 in the strip).

## 2. The menu (server)

- [x] 2.1 `data/curios/horizon/menu/curios.json` to 27 slots; `MENU_SLOTS = 27`, `STRIP_SLOTS = 9`; `PAGE_SLOTS`
      goes. Test: `MENU_SLOTS % 9 == 0` and `MENU_SLOTS > 4 + 11 + STRIP_SLOTS` (one unused slot for `resend`).
- [x] 2.2 `DollSlots` in place of `PageSlots` (`src/game/places.rs`): 20 places over the carrier, through
      `src/doll.rs`; a locked, hidden or empty-strip place takes nothing. Test over a fake inventory where the code
      allows; else in game with 2.3.
      Done: tested over the inventory model (`doll::slot_at`, `src/tests/doll_tests.rs`) and in game with 2.3.
- [x] 2.3 The backing of design.md D1 (armour `EntityItems` 39 to 36, then 20 `ModItem` places); `resend` still sends
      the menu again with the armour place first. Check in game: a helmet on and off by click; a ring in and out; a
      drag over two ring places is shown at once (the resend works).
- [x] 2.4 The `Page` of design.md D3 (doll entries with their state and icon, the strip, the strip pages); page turns
      only for the strip; `ToServer::Render` by container slot. Check in game: the render switch of ring place 1 and of
      a strip ring hides the right item on the model.

## 3. The screen (client)

- [x] 3.1 `src/layout.rs`: the places of design.md D6 for the tall and the side layout, with and without the strip;
      the size; the choice by the window's GUI height (unknown: tall). Tests: tall 176 × 214 and 176 × 248; side 356 ×
      124 and 356 × 158; 480 × 270 takes tall with the strip; 426 × 240 takes side with the strip; every slot inside
      the size; no two slots overlap.
- [x] 3.2 `render_gui_post` keeps the window's GUI size, as Iron Chests (`../horizon-ironchest/src/lib.rs:44-45`).
      Check in game: a screenshot of each layout (a big window, and a small one or a higher GUI scale).
- [x] 3.3 The background: CUI's vanilla panel for the doll and the strip, the slot frames, the inventory part from
      `generic_54`, the label "Other slots", the page buttons, the button back. Check with screenshots at GUI scale 2
      and 4; tune the numbers of D6 and write the final ones into design.md.
- [x] 3.4 The player model (design.md D8). Check in game: it follows the mouse; a worn test curio with a test renderer
      shows on it (if not, write it into design.md and tell the owner).
      Result (design.md D8): the curio and the armour show with Horizon `a7745a707f` (the copy of the local player
      wears its armour and has its entity id). The mod's workaround (the curios also under id 0) is removed.
      Screenshots: `../horizon-work/screenshots/30-gui-model-armour/`.
- [x] 3.5 The icons: slot type icons for empty places and strip slots, vanilla's armour icons, the render switches.
      Check with a screenshot.
- [x] 3.6 Locked places: the dark fill, the lock (open question 5; first look for a small lock sprite in vanilla 26.3's
      GUI atlas; else our own 8 × 8 sprite with a row in `NOTICE.md` as our own file), and `menu_slot_rules` refuses
      them on the client. Check in game: a ring clicked onto the second ring place with one ring slot stays on the
      cursor and does not flicker into the place.
      Result: vanilla 26.3 has a small lock (`container/cartography_table/locked`); it is used at half size, no new
      asset.
- [x] 3.7 The tooltips: the slot name of an empty open place, "Inactive", the locked text of open question 6, the page
      text. The new keys `gui.curios.extra`, `gui.curios.locked`, `gui.curios.locked.hint` in `en_us.json`,
      `ru_ru.json` and `uk_ua.json`. Check with a screenshot in each language.
      Not seen in game: the line "Inactive" (no slot was inactive in the test); its code is the one of `curios-core`.

## 4. Clicks and shift-click (in game)

- [x] 4.1 Click, right click, drag, double click, throw, number keys and the off-hand key (F) on an armour slot, a doll
      place and a strip slot. Check: each does what it does in a chest; Curse of Binding keeps a helmet on outside
      creative.
- [x] 4.2 The shift-click order of design.md D5 and the spec: a helmet goes to the head armour; a tagged carved pumpkin
      goes to the armour first, a second one to the `head` place; a ring goes to the doll before the strip; a stick
      stays in the inventory; a shift-click from each kind of slot goes into the inventory, hotbar end first.
- [x] 4.3 Pages of the strip with 12 rings: the doll stays; a shift-click on page 2 fills page 2. Close with an item on
      the cursor: it goes into the inventory.
- [x] 4.4 The button on the survival inventory, the button back and the key G, as in `curios-core` (task 4.8): the
      item on the cursor stays on the cursor.
- [x] 4.5 Two players: the second player sees the first player's armour and curios change; the first player's screen
      shows only their own slots.

## 5. Finish

- [x] 5.1 Update `ROADMAP.md` (the paperdoll screen), `README.md` (the screen), and `curios-core`'s design.md D5 with
      a pointer to this change. In `curios-more`'s proposal, note that the cosmetic panel and the settings
      `menu.minimumColumns` and `menu.maxSlotsPerPage` are planned again for the doll (design.md D9).
- [x] 5.2 `make check` (the line limit, the license copies, fmt, clippy with `-D warnings`, tests) and
      `openspec validate --all --strict`.
- [x] 5.3 In game, all scenarios of the spec delta, at GUI scale 4 on a 1920 × 1080 window (or GUI scale 8 on a window
      twice as big, as Iron Chests did), with Knockout and JEA. Screenshots in
      `../horizon-work/screenshots/<NN>-curios-paperdoll/`.
      Done in a scratch home with Knockout, JEA, CUI and a test-only probe mod; screenshots in
      `../horizon-work/screenshots/29-curios-paperdoll/`. "A slot comes later" was checked with `/curios add ring`,
      not with an item that gives a slot.
- [x] 5.3a The model stands on a black box with vanilla's inventory border (design.md D8), in both layouts. Screenshot:
      `../horizon-work/screenshots/31-curios-black-model-box/`.
- [ ] 5.4 Ship after the owner agrees, with `curios-core` (its task 10.3): the client and the server together. Check on
      the dev server with two players. Archive `curios-core` first, then this change.
