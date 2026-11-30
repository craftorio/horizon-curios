# Design: the core of Curios

## Context

Curios API 17.0.2+26.3 (branch `26.x`, commit `1039823`) is about 15 700 lines of Java on NeoForge. Its parts:
slot data from data packs, an entity attachment with the stacks, a menu and a screen, packets, events, a renderer
layer, commands and mixins. Horizon gives a native mod these tools (checked at commit `ecf595de…`):

- Attachments on players (`AttachmentType`, `Holder::Player`), saved, synced to the player and to those who track
  the player, copied on respawn (`copy_on_death`). The codec maps the value to and from an NBT `Compound`. The codec
  has no host.
- Server reload listeners (`add_server_reload_listeners`) that read a folder of data files in all namespaces.
- Item places of a mod (`place_provider`, `ItemPlace::Mod { provider, key }`) and item capabilities
  (`ITEM_ITEMS`) of a mod's item.
- Mod menus with no block (`data/<id>/horizon/menu/*.json`, `PlayerRef::open_mod_menu`), slot rules
  (`menu_slot_rules`), clicks (`menu_clicked`), slot backing (`player_back_mod_menu_slots`), screens through CUI.
- Key mappings (`register_key_mapping`, `consume_click`), widgets on vanilla screens through CUI.
- Player render layers (`register_entity_layers`, `LayerTarget::Player`), `render_player_pre`.
- Attribute modifiers (`living_add/replace/remove_attribute_modifier`), data component types (`component_types`),
  tooltips (`item_tooltip`, tooltip appenders), `living_drops` with listener priority, `player_clone`, game rules,
  `register_commands`, the engine events `mod_slot_will_change` and `mod_slot_changed`.
- Mod dependencies: another mod declares `curios = "^0.1"` in `[dependencies]` of its `horizon-mod.toml`, and the
  launcher links our root crate under the alias `curios` (`concepts/dependencies.md`).

## Goals

- The data files and item tags of other Curios mods work without a change.
- The same rules as the original: which item goes into which slot, slot counts, drops, attribute modifiers.
- An API that a port of Artifacts can use with little change in its logic.
- No change to `../horizon`.

## Decisions

### D1. One crate: the mod and the API

The root crate `craftorio-curios` is the mod and the library. Other mods call `curios::…`. The API is in
`src/api/` and is re-exported at the root. The modules without the game (`slot`, `inventory`, `rules`,
`modifiers`, `drops`) have no engine types where it is possible, so tests run without the game.

State that other mods must see lives in the engine: the attachment `curios:inventory`, the tags, the data
components. The registries of behaviour (item behaviour, validators, renderers) are Rust statics behind a `Mutex`,
as in CUI. The docs say that a dependency links dependency-first, so one copy of the statics exists. Task 1.3
checks this with a test mod; if each mod gets its own copy, the registries go into the engine through
`mod_slot_will_change`/`mod_slot_changed` and item parts (`ItemPart`) instead.

### D2. Slot data

- A server reload listener reads `curios/slots/*.json` and `curios/entities/*.json` of all namespaces, the
  `curios` namespace first, then the others in the order of their ids, as the original does.
- `src/slot/` parses and merges the files with the rules of `SlotType.Builder.apply` and `EntitiesData`: `order`
  (lowest wins; default 1000), `size` with `operation` `set` (largest wins) or `add`/`remove` (summed), `replace`,
  `use_native_gui` (and), `add_cosmetic` (or), `render_toggle` (and), `icon` and `drop_rule` (last wins),
  `validators` (union; a file without them adds `curios:tag`), `entities` (union). An entities entry is a slot id
  (create with defaults) or `{create, slot}`. `neoforge:conditions` is read and ignored (Horizon has no NeoForge
  conditions); we log it once.
- We fix two crashes of the original and keep the rest: an entities file with `replace: true` for an entity with no
  slots works; an unknown icon uses `curios:slot/empty_curio_slot`.
- The result is a table of slot types and, for each entity type, its slot types. v1 uses only `minecraft:player`.
- Our own entities file `data/curios/curios/entities/players.json` gives players `head`, `necklace`, `back`,
  `belt`, `bracelet`, `charm` and `ring` (the owner's decision, 2026-11-29). The original ships no such file. An
  entities file does not change a slot type that a slot file made, so the second ring slot comes from a slot file
  `data/curios_defaults/curios/slots/ring.json` with `"size": 2` (the largest size wins). A data pack can change both.
- The client gets the slot types it needs inside the synced inventory of each player (D3): id, order, size, icon,
  `use_native_gui`, `render_toggle`, `add_cosmetic`. There is no separate packet.

### D3. Storage and sync

- One attachment `curios:inventory` on `Holder::Player`, `sync: true`, `copy_on_death: true`.
- The value: a map from slot id to a handler, sorted by (order, id). A handler has the stacks, the cosmetic stacks,
  the render switches, the active states, the base size, the slot type fields of D2, and the modifiers (permanent,
  saved; transient, from items, not saved).
- The codec has no host. So the value keeps each stack as its NBT `Compound` (from `ItemStack::to_nbt(host)`), and
  the code turns it into an `ItemStack` (`ItemStack::from_nbt`) where it has a host. A test checks that a stack goes
  there and back with its components.
- The saved form uses the keys of the original (`Curios`, `Identifier`, `BaseSize`, `Size`, `Stacks`, `Cosmetics`,
  `Renders`, `ActiveStates`, `Cosmetic`, `Visible`, `ToggleRender`, `DropRule`, `PermanentModifiers`), under
  Horizon's `horizon:attachments`. The data is not compatible with a Java world, and it need not be: Horizon has its
  own worlds. The keys only make the port easier to compare.
- Sync sends the whole value on each change (the engine has no partial sync). A full inventory is small (tens of
  stacks), so this is acceptable. A change in one tick goes once.
- On a reload of the data, the handlers keep their stacks, switches and modifiers, change their sizes, and give back
  items that are no longer valid (as `loadInventoryConfiguration`).
- The slot count: `floor(base + Σadd + base × Σmultiply_base)`, then times each `multiply_total` amount, at least 0,
  as the original (the original multiplies by `amount`, not by `1 + amount`; we keep it, and the API docs say so).
  When slots go, their items go into the player's inventory or fall. Cosmetic items of removed slots also go there
  (the original deletes them; we do not lose items).

### D4. The slots as item places

- A place provider `curios:slot`. Its key packs the slot type index, the slot index and the cosmetic flag. Its
  `stack`, `insert` and `extract` read and write the attachment, and they apply the rules of D6. So the engine's item
  moves, other mods (`ItemPlace::Mod`) and a backpack worn in a curio slot (`MenuSlotPlace::ModItem`) work.
- The key is per player: the provider finds the player from the transaction's acting player. Task 1.1 checks how a
  provider knows the player. If it cannot, the key also holds a small player number that the mod keeps for online
  players.

### D5. The screen and drag and drop

The change `curios-paperdoll` (agreed 2026-11-30) replaces the column of slots below with a paperdoll screen: a menu
of 27 slots (the armour, 11 doll places, a strip of 9), see its design.md. The rest of this section is the screen
of this change as it was built.

The engine cannot put real slots into the vanilla inventory screen. So Curios opens its own screen, as the
original does.

- A mod menu type `curios:curios` (`data/curios/horizon/menu/curios.json`) with as many container slots as a page
  holds (48, the original's `maxSlotsPerPage`).
- CUI draws it with `craftorio_ui::menu::{MenuLayout, SlotGrid}`: the curio panel on the left (width
  `14 + 18 × columns`, columns `clamp(ceil(n / 8), min(n, minimumColumns), 8)`), the player's inventory on the
  right, the page buttons, the render switch (8 × 8 at the slot's `x + 12, y − 1`), the empty slot icons, the tooltips
  "Slot", "Inactive". The textures are the original's `inventory.png` and sprites.
- **Slot backing, two ways.** Task 1.1 is a spike that decides:
  - *A (preferred): real backing.* The menu backs its slots with `MenuSlotPlace::ModItem { provider:
    "curios:panel", key, slot }`. `ModItem` shows the container inside the stack at a mod place, not the place
    itself. So a second place provider `curios:panel` holds one fixed carrier stack (an item `curios:panel` that no
    player can get), and an `ITEM_ITEMS` provider for that item answers a handler over the player's curio slots of
    the page. Then pickup and shift-click, the sync of the slots and the transactions come from the engine. The mod
    answers drag, number-key swap, double-click collect and throw in `menu_clicked`, as the docs say.
  - *B (fallback): own clicks.* The slots stay the mod's (`menu_clicked`), as Knockout's body screen. The mod does
    pickup, place, swap, split, shift-click and drag itself with `ItemPlace` writes to the slot place (D4) and to the
    cursor (`MenuRef::cursor`), in one transaction, and shows the stacks through CUI.
  - A needs less code and gives the vanilla feel. B needs no trick. The spike tests A: a click, a shift-click, a
    drag, a full slot, a wrong item, a close while the cursor holds an item, a page change, and two players.
- **The spikes' results (2026-11-29, in game, Horizon `ecf595de`).**
  - 1.1: way A works. `player_back_mod_menu_slots` with `ModItem` over the carrier stack backs the slots, and a
    click, a shift-click in and out, a refused item (it stays on the cursor) and a close with an item on the cursor
    (it goes back into the inventory) work through our handler. The backing must wait one server tick after
    `open_mod_menu`: at once it gives `NoPlayerOrWindow`. A drag (mode 5) and a number-key swap (mode 2) come to
    `menu_clicked`, for every slot of the menu (also the player's inventory): the mod does them with `ItemPlace`
    writes. The `log` crate of a mod does not reach the server log; `host.messages().broadcast` does, but not from a
    player's hook (a command).
  - 1.2: the armour and the off hand work in a mod menu with `MenuSlotPlace::EntityItems { entity: player, slot:
    36..=40 }` (feet to head, then the off hand); the game's own rules apply (a helmet does not go on the feet). No
    backing shows the 2 × 2 crafting grid in a mod menu. So the first screen was the original's inventory copy
    without the crafting grid: the curio panel, the armour, the off hand, the player model, the inventory and the
    hotbar. In game the off-hand slot drew as a plain grey square. The owner then took the copy away (see "The
    inventory part").
  - The menu has 54 container slots: a page of 48 curio slots and 6 unused slots. The engine checks the slots of
    a mod menu with the rules of a chest of `slots / 9` rows. With 53 slots that chest has 5 rows, so it has no
    rules for the menu slots past 80, and every hotbar slot but the first refused each click (found in game,
    2026-11-29). A multiple of 9 avoids this without an engine change. 54 is the smallest multiple of 9 that holds
    the original's page of 48 (`maxSlotsPerPage`); a page of 45 with 45 slots would change the original's page
    size and the pages of a player with many slots, for 9 fewer unused slots. Nothing backs the unused slots, our
    `menu_slot_rules` lets no stack into them, and their places are far outside the window.
  - A shift-click in the engine's backed menu moves an inventory stack only into the backed slots. An item that no
    curio slot takes stays where it is; vanilla would move it between the inventory and the hotbar.
  - A click that the mod does itself (a drag, a number key, a double click, a throw) changes the menu after the
    engine sent it to the client. The engine sends a backed menu again only after its own clicks or when a backing
    gets shorter, so the mod backs the menu once with one more place and then with its own places (`menu::resend`).
  - Slot counts from vanilla armour (`curios:<slot>` in `minecraft:attribute_modifiers`) need the attributes
    `curios:<slot>` in the attribute registry. A Horizon mod cannot add an attribute, so only curio items change slot
    counts now (`curios:attribute_modifiers`).
  - 1.3: statics are shared. A test mod that declares `curios = "^0.1"` and calls our function changes the same
    static that Curios reads (the count was 2 with both mods). The registries stay Rust statics (D1).
- **Slot rules.** `menu_slot_rules` allows a stack only where the slot's validators allow it. A slot holds a full stack of
  its item, as the original's slots do (they set no lower limit). The server checks again in the place provider (D6).
- **Pages.** A page change backs the slots again with the next page's slots. Shift-click into a full page goes to a
  page with room, as the original's `quick_move`.
- **The inventory part.** Only the player's inventory and hotbar: no armour, no off hand, no player model, no
  crafting grid (the owner's decision, 2026-11-29). Why: a mod menu cannot show the 2 × 2 crafting grid (spike 1.2),
  and in game the off-hand slot drew as a plain grey square, so a copy of the survival inventory stays incomplete.
  The vanilla inventory is one click (or G) away for the rest. The layout: the curio panel on the left (as before),
  then an inventory window of 176 × 103, drawn from vanilla's chest window (`generic_54`: its top edge and its player
  part), with the label "Inventory" at `8, 10`, the inventory at `8, 22` and the hotbar 58 lower. The screen's
  height is the larger of 103 and the panel's height.
- **The button back.** On the Curios screen the button is 10 × 10 at the right end of the label row of the
  inventory window (`left + 159, 9`), above the last column; the original's place, the corner of the player model,
  is gone with the model. On the survival inventory screen the button stays at the original's place. A click on the
  button back sends `Back` (the server takes the cursor stack), then the client closes the Curios screen as Escape
  does and opens the inventory: `open_inventory` refuses while a screen is open.
- **The off-hand key (F).** Over a curio slot it still swaps the slot's stack with the off hand, as vanilla's chest
  screens do, although the off hand is not on the screen.
- **Opening.** A CUI button on the survival inventory screen (`Target::screen("inventory")` with the inventory menu,
  as CUI's docs say) and a key mapping `curios:open` (G). The client sends a CUI event; the server opens the menu.
  The key in the Curios screen closes it. The button shows only when the player has a visible slot. The button in the
  Curios screen goes back to the vanilla inventory.

### D6. Equip rules and item behaviour

- A stack may go into a slot when: the slot is active; a validator of the slot allows it (`curios:tag`: the item is in
  `#curios:<slot>` or `#curios:curio`; `curios:all`; `curios:none`; validators that other mods register); for the
  slot `curio`, also an item that fits another slot of the player and is not in `#curios:generic_exclusions`; the
  item's behaviour says "can equip"; no `mod_slot_will_change` listener cancels it.
- A stack may leave a slot when: it has no Curse of Binding (the `minecraft:prevent_armor_change` effect; we read
  the `minecraft:enchantments` component) or the player is in creative; the behaviour says "can unequip"; no listener
  cancels it.
- Item behaviour (`CurioItem`, the port of `ICurio`/`ICurioItem`): `tick`, `on_equip`, `on_unequip`, `can_equip`,
  `can_unequip`, `drop_rule`, `attribute_modifiers` (the default when the stack has no component), `can_equip_from_use`,
  `on_equip_from_use`, `equip_sound`, `slots_tooltip`, `attributes_tooltip`. Mods register it per item id. An item
  with no behaviour still goes into a slot that its tags allow.
- Each player tick (`player_tick_post`, server and own client) calls `tick` of the items in active slots. The server
  compares each slot with the last tick and calls `on_equip`/`on_unequip` and `mod_slot_changed`, as the original's
  `CurioChangeEvent`.
- A right-click with an item that `can_equip_from_use` puts it into the first empty valid slot, or swaps it with
  the first full slot that takes it, and plays the equip sound (`right_click_item`).

### D7. Attribute modifiers

- A data component type `curios:attribute_modifiers` with the JSON of the original: `{modifiers: [{type, id, amount,
  operation, slot}], show_in_tooltip}` or a list. `slot` is a slot type predicate (`id`, `size`, `drop_rule`,
  `add_cosmetic`, `render_toggle`). We match several ids as "any" (the original matches them as "all", a bug).
- The engine applies item modifiers only for vanilla slot groups. So the mod adds them itself: when a stack enters an
  active slot, `living_add_attribute_modifier` (transient) with the id `<id>/<slot>/<index>`; when it leaves,
  `living_remove_attribute_modifier`. After a login or a respawn the mod applies them again from the attachment.
- A modifier with the type `curios:<slot>` changes the slot count (D3), not an attribute. Such modifiers on vanilla
  armour (`item_attribute_modifier` and the equipment change) count too, as the original.
- Tooltips (`item_tooltip`): the line "Slot: …" (gold label, yellow names, the original's rules about `curios:all`
  and `curio`), and for each slot "When worn as …" with the modifier lines.

### D8. Death, drops and Knockout

- A `living_drops` listener with `priority = 100` (the original uses the highest priority). For a player who is not a
  spectator, for each stack: the rule from the item behaviour, else the slot type's `drop_rule`; `always_keep` keeps
  it; `default` keeps it when `keepCurios` is `on`, or when it is `default` and `keepInventory` is true; else the slot
  is emptied, and the stack goes into `event.drops` unless the rule is `destroy` or it has Curse of Vanishing
  (`minecraft:prevent_equipment_drop`).
- Kept stacks stay in the attachment; `copy_on_death` copies it to the new player.
- Knockout's `living_drops` listener has priority 0, so it runs after ours and takes our stacks into the body. A
  body holds at most 41 items; more fall on the ground. We do not change Knockout here.
- If another listener cancels the drops, the curio stacks are lost, as in the original (changed in the work,
  2026-11-29). To put them back, Curios would need a second `living_drops` listener after all others
  (`receive_cancelled`), but a Horizon mod has one listener for each hook, and ours must run before Knockout's.
  Knockout does not cancel the drops, so nothing is lost with it.

### D9. Commands

`register_commands`: `/curios list | set | add | remove | replace | clear | drop | reset`, gamemaster level (2), the
arguments of the original (a slot type argument with suggestions, a player, an amount, an index, an item). `set`,
`add` and `remove` keep one permanent modifier `curios:command`, as the original. The messages use the original's
lang keys.

`reset` differs from the original on purpose (the owner, 2026-11-30). The original deletes the items in the slots
(`CurioInventory.reset`). Here `reset` reads all stacks first (normal and cosmetic, all pages, also past the base
count), resets the slots, and gives the stacks to the player with `store::give_back` (inventory, else the ground).
Reason: an operator command must not silently delete a player's items.

### D10. Drawing on the player

- A renderer registry: a mod registers a `CurioRenderer` for an item id. The layer `LayerTarget::Player(Wide)` and
  `(Slim)` calls it for each slot whose render switch is on, with the posed parts (`PosedParts`) and a draw context.
  JEA's poses come through the posed parts.
- `submit` gets only an entity id. So `render_player_pre` (which has a host) reads the synced attachment of that
  player and keeps a client cache: entity id → the stacks to draw. The cache drops a player on logout and on leave.
- The render switch: a button in the screen sends a CUI event; the server flips the switch in the attachment; the
  sync takes it to the other players.

### D11. Player text and assets

- `assets/curios/lang/en_us.json`, `ru_ru.json`, `uk_ua.json` from the original, with the missing keys added
  (`feet`; the keys that ru and uk lack). The other 16 languages come in `curios-more`.
- The sprites and textures of the original: `textures/slot/*`, `textures/gui/curios/*`, the atlas file. The unused
  copies (`textures/gui/container/sprites/*`, `textures/entity/*`) are not taken.
- A script copies them and writes the list for `NOTICE.md`, as Iron Chests' `scripts/copy_assets.py`.

## What needs an engine change, and the workaround

| Feature | What the engine lacks | Workaround in v1 / plan |
|---|---|---|
| Slots in the vanilla inventory screen | No hook adds slots to the inventory menu | Our own screen, a button and a key (as the original) |
| A menu slot that shows a mod place itself | `MenuSlotPlace` has no such variant | The carrier trick (D5 A) or own clicks (D5 B) |
| Item attribute modifiers in custom slots | A named slot group is stored, not applied | The mod adds transient modifiers (D7) |
| Partial sync of an attachment | The whole value goes | Acceptable for a small value (D3) |
| Piglins, powder snow, `Inventory.contains`, NBT and selector options | No hook for curio slots | `curios-more`: a native mixin, as Knockout's, or an engine change after the owner agrees |
| NeoForge conditions in data files | Not in Horizon | Read and ignored (D2) |

## Risks

- **The carrier trick may not work** (D5 A): the engine may look at the carrier stack in ways we do not expect. Task
  1.1 decides early; B is ready as the fallback.
- **Shared statics** (D1): not yet tested at run time. Task 1.3 tests it.
- **Knockout bodies** hold 41 items. With a full inventory, curios fall on the ground.
- **Sync size**: a player with many slots and big stacks (shulker boxes) sends a large value on each change. The
  engine refuses a value past the frame limit and logs it. A test measures a full inventory of shulker boxes.
- **Attribute modifiers and respawn**: transient modifiers go on death and logout. The mod applies them again on
  `player_respawned` and on login; a test checks it.
