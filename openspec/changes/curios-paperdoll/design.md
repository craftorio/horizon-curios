# Design: the paperdoll screen

## Context

What `curios-core` has now (Horizon `481b2992a8`, `HORIZON_COMMIT`):

- The menu type `curios:curios` has 54 container slots (`data/curios/horizon/menu/curios.json`,
  `src/layout.rs:12`): a page of 48 curio slots (`src/layout.rs:8`) and 6 unused slots that take nothing
  (`src/game/screen.rs:68-72`).
- The menu backs slots 0 to 47 with `MenuSlotPlace::ModItem` over the carrier `curios:panel` (`src/game/menu.rs:137-146`).
  The carrier's `ITEM_ITEMS` handler is `PageSlots` (`src/game/places.rs:171-216`): index `i` is the `i`-th visible
  slot of the page (`places::page_slots`, `src/game/places.rs:52-58`), in the order of the handlers, which is
  (`order`, id) (`src/game/places.rs:42-49`).
- The server sends the page (`Page`, `src/layout.rs:30-51`) to the client before the menu opens (`src/game/menu.rs:61-71`,
  `src/game/net.rs:84`). The client lays out the screen once, in `menu_screen` (`src/game/screen.rs:74-96`).
- A page turn opens the menu again in place (`src/game/menu.rs:193-204`). A render switch names a slot by its place on
  the page (`ToServer::Render { slot }`, `src/game/menu.rs:205-219`).
- `resend` backs the menu once with one more place, then with the right places, so that the engine sends the menu again
  (`src/game/menu.rs:151-160`). So the menu needs at least one unused container slot.
- Before commit `24a18fa` the menu also backed the armour and the off hand with
  `MenuSlotPlace::EntityItems { entity, slot: 36..=40 }` (`git show 24a18fa^:src/game/menu.rs`, line 150), and the
  screen drew the player model with `draw.entity(&GuiEntity::existing(player.entity()), GuiEntityView::new(rect, 30.0,
  0.0625, GuiEntityLook::At(mouse)))` (`git show 24a18fa^:src/game/screen.rs`, lines 196-206), and the empty armour
  slots with vanilla's sprites `minecraft:gui/sprites/container/slot/{helmet,chestplate,leggings,boots}` (same file,
  lines 119-122).

What the engine does (Horizon `481b2992a8`):

- **Shift-click in a backed mod menu** (`crates/horizon-client/src/game/modding/native_menu_places.rs:510-559`,
  `click_quick_move`): a stack from the player's inventory goes into the backed container slots in index order,
  first onto matching stacks, then into empty slots, all or nothing. A stack from a container slot goes into the
  inventory, hotbar end first. Each slot's own handler decides what it takes.
- A click on a container slot that is not backed (`count..size`) is not the engine's
  (`native_menu_places.rs:439`). The backing is the first `count` slots
  (`player_back_mod_menu_slots`, `native_menu_places.rs:93-96`).
- **The player's armour slots** through `ENTITY_ITEMS` take only what the inventory menu lets them: a stick does not
  go on the head, a helmet not on the feet (`crates/horizon-client/src/game/modding/native_item_places.rs:1543-1567`).
  A helmet with Curse of Binding comes off only in creative (`native_item_places.rs:1262-1297`).
- **The hook `menu_quick_move`** lets a mod route a shift-click, but only for a menu of a mod block entity
  (`Slots::Block(pos)`, `crates/horizon-client/src/game/modding/native_quick_move.rs:103-105`;
  `crates/horizon-mod-vocab/src/hooks/menu_quick_move.rs:28-37`, `scope = "block_entity"`). The Curios menu has no
  block, so this hook does not help here.
- **The container slot count must be a multiple of 9.** The engine checks the slots of a mod menu with the rules of a
  chest of `slots / 9` rows; with 53 slots every hotbar slot but the first refused each click (`curios-core`
  design.md, D5, spike results; `src/layout.rs:9-12`).
- **No scroll for a mod screen.** The `screen` answer is asked once, when the menu opens. Iron Chests solved a tall
  screen with a side layout, chosen from the window's GUI size of the last HUD frame
  (`../horizon-ironchest/src/lib.rs:44-45`, `../horizon-ironchest/src/game/screen.rs:21-27`,
  `../horizon-ironchest/src/layout.rs:30-31`; its design.md, "The side layout").

The original's shift-click (`CuriosMenu.quickMoveStack`, `../horizon-work/sources/curios/src/main/java/top/theillusivec4/curios/common/inventory/container/CuriosMenu.java:358-418`):
an armour item goes to its armour slot when that slot is empty (lines 382-388); else a curio goes into the curio slots
in page order (lines 389-401).

## Goals

- The doll layout of the proposal, with real armour slots and the player model.
- The same rules for every slot as now; the server checks every click.
- It fits a window of 480 × 270 GUI pixels (GUI scale 4 on 1920 × 1080). Where it does not fit, the side layout.
- No Horizon change. (Changed 2026-11-30: the owner decided on one small Horizon change for the model, D8.)

## Decisions

### D1. The container slots: 27

| Container slots | What | Backing |
|---|---|---|
| 0–3 | armour: head, chest, legs, feet | `EntityItems { entity: player, slot: 39, 38, 37, 36 }` |
| 4–14 | the 11 doll places (D2) | `ModItem { provider: "curios:panel", key, slot: 0..=10 }` |
| 15–23 | the extra strip, one page of 9 | `ModItem { provider: "curios:panel", key, slot: 11..=19 }` |
| 24–26 | unused | none; `menu_slot_rules` lets nothing in; far outside the window |

- 27 is a multiple of 9 (the engine rule). It leaves 3 unused slots; `resend` needs one.
- `data/curios/horizon/menu/curios.json` gets `"slots": 27`. `MENU_SLOTS` is 27, `PAGE_SLOTS` (48) goes away, and
  `STRIP_SLOTS` is 9.
- The order makes the shift-click order of the owner (D5): the armour first, then the doll, then the strip.
- Options that we did not take: 36 slots (two strip rows; the tall screen is then 266 high, open question 8); 54 slots
  as now (more unused slots for nothing).

### D2. The doll places and their (slot type, index)

A fixed table in a new module `src/doll.rs` (no engine types, tested without the game). Each row: the container slot,
the slot type, the index of the slot in that type, the column and the row.

| Container slot | Slot type | Index | Column | Row |
|---|---|---|---|---|
| 4 | `head` | 0 | left | 0 |
| 5 | `necklace` | 0 | right | 0 |
| 6 | `back` | 0 | left | 2 |
| 7 | `body` | 0 | left | 1 |
| 8 | `bracelet` | 0 | right | 1 |
| 9 | `hands` | 0 | left | 3 |
| 10 | `ring` | 0 | right | 2 |
| 11 | `ring` | 1 | right | 3 |
| 12 | `belt` | 0 | left | 4 |
| 13 | `feet` | 0 | left | 5 |
| 14 | `charm` | 0 | right | 4 |

- The container order follows the `order` of the original's slot files (head 40, necklace 60, back 80, body 100,
  bracelet 120, hands 140, ring 160, belt 180, feet 190, charm 200; `data/curios/curios/slots/*.json`). So a
  shift-click tries the doll places in the same order as the original tries its slots. A data pack that changes an
  `order` does not move a doll place.
- The rows and columns are open question 1. The table is the one place to change them.
- `curio` has no doll place: its slots take any curio, so they go into the strip.
- **To (slot type, index).** Doll place `k` of player `p`: the row's (type, index) when `p` has a visible handler of
  that type with `size > index`; else the place is *locked* (no handler, or too few slots) or *hidden* (the handler
  has `use_native_gui = false`, `src/inventory/mod.rs:60`).
- **The extra list.** `places::visible` (`src/game/places.rs:42-49`) without the slots that a doll place shows (for
  each doll type, the indices below its number of doll places: `ring` 0 and 1, the others 0). Its order stays
  (`order`, id, index). Strip page `n` is items `9n .. 9n + 9` of that list.
- **Back from (slot type, index)** (for the render switch and the tests): a doll type with an index below its number
  of doll places is that doll place; any other visible slot is strip page `i / 9`, place `i % 9`, where `i` is its
  place in the extra list.
- The carrier handler (`PageSlots` now) becomes `DollSlots { player, page }` of size 20: index 0 to 10 is the doll
  table, 11 to 19 the strip page. A locked or hidden place, or a strip place past the list, resolves to no slot:
  `capacity` 0, `insert` 0 (as `PageSlots::context` returns `None` now, `src/game/places.rs:177-186`). The carrier key
  stays `(player number, page)` (`places::panel_key`, `src/game/places.rs:37-39`), where the page is the strip page.

### D3. What the client gets

`Page` (`src/layout.rs:45-51`) changes to:

- `doll`: 11 entries, in the order of the table: the slot type, its icon, `state` (`open`, `locked` or `hidden`),
  and for an open place `toggle`, `render` and `active`, as `PageSlot` now.
- `strip`: up to 9 `PageSlot`s; `page`, `pages` (of the strip; at least 1).

The icon of a locked place comes from the server's slot table (`game::data::with`, `src/game/data.rs:23-25`), because
the player has no handler of that type. A slot type that the table does not have (a data pack took it away) is
`hidden`.

`ToServer::Render { slot }` names the container slot (4–23), not the place on the page. The server maps it back with
D2.

### D4. Locked places

- Drawn: the frame, the slot type's icon, a dark fill over it (`0x80_000000`), and a lock sprite at the bottom right
  (open question 5). The lock is vanilla's: 26.3 has the cartography table's small lock
  (`minecraft:gui/sprites/container/cartography_table/locked`, 10 × 14). We draw it at half size, 5 × 7 at the slot's
  `x + 11, y + 9`, so the mod adds no asset and `NOTICE.md` gets no row.
- No item goes in: the server's handler refuses (D2). The client's `menu_slot_rules` also refuses a locked or hidden
  place from the page it has, so that the client does not predict a move that the server undoes. It does so only for
  the container slots (`MenuContainer::Main`) of the local player's own menu (`context.player`): the hook also runs
  on the server, and a LAN host runs the server in the same process as its client.
- The tooltip (open question 6): the slot name, "Slot inactive", and a grey hint line "The game has no items for this slot yet" (the owner, 2026-11-30: "No slot of this type" read wrong; players do not know data packs. A place is locked because the game has no items for that slot type yet, not because nothing is worn).
- A slot that the player gets later (an item gives `+1 ring`) shows at the next open or page turn, as a slot count
  change does now.
- A hidden place draws nothing: no frame, no icon.

### D5. Shift-click

The engine does it (`click_quick_move`) over the backed slots in container order. With D1:

1. An armour item: the armour slot that takes it (the game's rules), first onto a matching stack, then empty.
2. Else, or when that armour slot is full: the doll places, in container order, each with the slot's rules.
3. Then the extra strip of the open page.

The engine fills matching stacks in all slots before empty slots. An armour slot or a curio slot that holds one item
of the same kind and has room takes more first. This is as now for curio slots, and armour holds one item.

An item that is armour and also tagged as a curio (a carved pumpkin with `#curios:head`) goes on the head armour slot
first, as in the original (`CuriosMenu.java:382-388`).

A shift-click into a strip slot on another page stays the open Horizon change of `curios-core` (task 4.4,
`craftorio-launcher/docs/horizon-fork.md`). With the doll, it only matters for the strip.

A shift-click from an armour slot, a doll place or a strip slot goes into the inventory, hotbar end first (the
engine's rule), as from a curio slot now.

### D6. The layout: tall and side

All numbers are GUI pixels from the window's top left. "Slot" means the top left of the item (the frame is 1 pixel
around it). The numbers are the final ones, tuned in game with screenshots (task 3.3, 2026-11-30). The changes from
the first sketch: the armour column moved from `x = 28` to `x = 30`, because the render switches of the left column
(`x + 12` to `x + 20`) covered the armour frames; the model box starts at `x = 50`; the model scale is 45 (50 made the
player about 96 pixels high, close to the box); the page buttons moved to `(146, 118)` and `(157, 118)`, so that they
end above the strip's slot frames and line up with the last strip column.

**The doll part** (176 wide, the width of the inventory window):

- left curio column at `x = 8`, rows at `y = 8 + 18 × row` (rows 0 to 5);
- armour column at `x = 30`, rows 0 to 3 (head at the top);
- the model in the box `[50, 8] – [148, 116]`, looking at the mouse, at scale 45: the player is about 85 pixels high
  (vanilla's 30 in a 49 × 70 box makes about 60);
- right curio column at `x = 152`, rows 0 to 4;
- the doll part ends at `y = 118`.

**The button back** (the owner, 2026-11-30): 10 × 10 at `(52, 10)` of the doll window, 2 pixels inside the top left
corner of the model box, in both layouts. This is where vanilla's inventory has its Curios button (`(28, 10)` in a
window whose preview box starts at `(26, 8)`), so the button does not jump when the player switches screens. It
was at the right end of the "Inventory" label row.

**The extra strip** (only when the extra list is not empty, open question 3), 34 high: the label "Other slots" at
`(8, 121)`; when there are 2 or more pages, the page buttons (11 × 12, the original's sprites) at `(146, 118)` and
`(157, 118)` and the page text as their tooltip, as now; 9 slots at `y = 132`, `x = 8 + 18 × i`.

**The inventory part** (96 high, the player part of `generic_54` as now, `src/game/screen.rs:113-114`): its top is
`t = 118` without the strip, `152` with it; the label "Inventory" at `(8, t + 3)`; the first slot at `(8, t + 15)`;
the hotbar 58 lower.

| Layout | Without the strip | With the strip |
|---|---|---|
| Tall | 176 × 214 | 176 × 248 |
| Side | 356 × 124 | 356 × 158 |

**The side layout** (the owner's decision, 2026-11-30): the doll part and the strip as above, in a window of their own
(with a 6 pixel bottom edge); the inventory window (176 × 103, as now in `curios-core`) 4 pixels to the right, with
its label.

**The choice** (as Iron Chests): `render_gui_post` keeps the window's GUI size (`DrawContext::size`). `menu_screen`
takes the tall layout when its height fits the window's GUI height, else the side layout. With no size known yet (no
HUD frame drawn), the tall layout. The server's menu is the same in both layouts: only the places of the slots on
the client differ. At GUI scale 4 on 1920 × 1080 (480 × 270) the tall layout fits with and without the strip. The side
layout is for smaller windows, such as 1280 × 720 at GUI scale 3 (426 × 240) with the strip.

**The background** is drawn by the mod (`own_background`, `own_labels`, as now): CUI's vanilla panel
(`../horizon-ui/src/draw.rs:206`, `draw::panel`) for the doll part and the strip, the slot frames, the inventory part
from `generic_54` as now. The original's `inventory.png` column panel is no longer drawn.

### D7. Icons

- A doll place or a strip slot that is empty shows its slot type's icon (`curios:slot/empty_<type>_slot`, from the
  slot data, as now; files in `assets/curios/textures/slot/` and the copies in `assets/curios/textures/gui/slot/`).
  The icons of `body`, `hands` and `feet` are there already.
- An empty armour slot shows vanilla's sprite (`minecraft:gui/sprites/container/slot/helmet`, `chestplate`,
  `leggings`, `boots`), as before `24a18fa`.
- The render switch of an open place: 8 × 8 at the slot's `x + 12, y − 1`, as now (`src/layout.rs:135-138`).

### D8. The model

`draw.entity(&GuiEntity::existing(local_player.entity()), GuiEntityView::new(box, scale, 0.0625,
GuiEntityLook::At(mouse)))`, as before `24a18fa`, but in `screen_render_background`: the model is behind the items and
the tooltips that the engine draws later. The render layer of `curios-core` draws the worn curios on it.

**What the game showed (task 3.4, 2026-11-30), and the fix in Horizon:**

- At first the model showed no curio and no armour. Horizon drew this model as a plain copy of its `player_model`:
  a model with entity id 0 (`horizon-client/src/game/interface/perspective.rs:519-524`) and with no equipment (the
  player's armour is kept apart, in `Game.armor`). So the mods' layers got id 0 (`render_id`,
  `horizon-client/src/game/modding/native_mob_draw.rs:85-90`), and `gui_entity_geometry_at` found no armour. The
  client cache of `curios-core` keys the players by their real entity id, so the layer found nothing. Vanilla's own
  inventory preview takes the armour from `player_armor_layers()`, so it showed the helmet (screenshot 15).
- For a time the mod had a workaround: the client cache kept the local player's curios also under id 0.
- The owner decided (2026-11-30) to fix it in our Horizon fork, as a change for upstream: commit `a7745a707f` of
  `craftorio/horizon` (`craftorio-launcher/docs/horizon-fork.md`). The copy of `GuiEntity::existing` for the local
  player now wears the player's armour and has the player's entity id, and a screen's player gets its armour
  layers as in the world. The workaround is removed: the render layer
  gets the real id. So this change needs a Horizon at `a7745a707f` or later; with an older Horizon the model shows
  no curio and no armour (the slots still work).
- Checked in game with that commit: the model shows the armour and a worn curio; the vanilla inventory preview and
  the third-person view did not change (`../horizon-work/screenshots/30-gui-model-armour/`).

**The black box (the owner, 2026-11-30):** the model stands on a black box with vanilla's inventory border (dark
`0xFF373737` top and left, white bottom and right, 1 pixel, inside the model box), drawn by `model_box` in
`src/game/doll_screen.rs` just before the model, in both layouts. The box and the scale are the same (`[50, 8] –
[148, 116]`, scale 45); the player's head and feet stay inside it (screenshot 31).

### D9. Later: cosmetic slots (`curios-more`)

Only a note, so that this design does not block them. The original shows the cosmetic stacks in a second panel. On
the doll, a switch (the original's 20 × 17 cosmetic button) can show the cosmetic stack of each place in the same
places, with the original's cosmetic overlay. The carrier key has room for a cosmetic flag, and `SlotContext` already
has `cosmetic` (`src/game/places.rs:180-185`). `curios-more` plans this, and its settings `menu.minimumColumns` and
`menu.maxSlotsPerPage`, again.

### D10. Code layout

- `src/doll.rs` (new, no engine types): the table of D2, the extra list, the maps both ways, the state of each place.
  Tests in `src/tests/doll_tests.rs`.
- `src/layout.rs`: the places of D6 for both layouts, the size, the choice. The column panel code goes. Tests in
  `src/tests/layout_tests.rs`.
- `src/game/places.rs`: `DollSlots` in place of `PageSlots`; `page_slots` goes.
- `src/game/menu.rs`: the backing of D1, the page of D3, page turns of the strip, `Render` by container slot.
- `src/game/screen.rs`: the open page and its layout, the window's GUI size (`render_gui_post`), `menu_screen`,
  `menu_slot_rules` for locked places and the unused slots, the clicks on our buttons.
- `src/game/doll_screen.rs`: the drawing of D4, D6 to D8 and the tooltips.
- The mod uses CUI's `draw::panel` and `draw::slot`: `craftorio_ui` is a Cargo dependency (as in Iron Chests) and a
  `[dependencies]` line of `horizon-mod.toml` (`craftorio_ui = "^0.1"`); without that line the native build does not
  give the mod the crate. The server's mod list has CUI already (Iron Chests and Knockout need it).

## Horizon

One Horizon change came from this change (D8): commit `a7745a707f` of our fork.

| Place | What the engine lacks | Workaround in the mod |
|---|---|---|
| Shift-click order | No `menu_quick_move` for a menu with no block | The container order of D1 gives the order |
| Screen height | No scroll for a mod screen | The side layout (D6) |
| Off hand | It drew as a grey square | Left out (the owner's decision) |
| Crafting grid | A mod menu cannot show it | Left out |
| Shift-click into another strip page | The engine routes only into the open page | Stays the open item of `curios-core` (task 4.4); no new entry |
| The curios and the armour on the screen's model | `GuiEntity::existing` of the local player had id 0 and no armour | None now: fixed in Horizon `a7745a707f` (D8) |

## Other results in game (2026-11-30)

- **Shift-click of a stack.** The engine moves the whole stack in one shift-click: a stack of 2 carved pumpkins
  tagged `#curios:head` puts one on the head armour and one into the `head` place in one click. The order is the order
  of D5.
- **The slot type of another mod** has an id with no namespace, as in the original: `data/example/curios/slots/
  wing.json` makes the slot type `wing`. The spec scenario now says so (it said `example:wing`).
- **The test probe.** The probe mod of `curios-core` drew its gold nugget 2.3 blocks over the head, outside the model
  box. For these checks a copy of it (outside git, `../horizon-work/paperdoll-probe`) draws it beside the body.

## Risks

- **Two kinds of backing in one menu.** Spike 1.2 and the screen before `24a18fa` had `ModItem` and `EntityItems` in
  one backing, and it worked. `resend` adds `list.first()` once, which is now an armour place: task 2.3 checks that this
  still sends the menu again.
- **Number keys, drag, double click, throw on armour slots** go through `clicks.rs` with `ItemPlace::MenuSlot`
  (`src/game/clicks.rs:1-53`), so the armour slot's handler decides. Task 4.1 checks each in game.
- **A tall screen at the limit.** 248 of 270 pixels. A later row (cosmetics) may need the side layout at GUI scale 4.
- **The window size** is known only after a HUD frame. A screen opened before any HUD frame takes the tall layout.
