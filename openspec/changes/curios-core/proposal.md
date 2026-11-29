# Curios: the core

## Why

Craftorio wants accessories: rings, necklaces, belts, charms. The Java mod Curios API gives them in Minecraft Java.
Many mods build on Curios, first of all Artifacts, which we want to port next. Horizon (Minecraft 26.3 in Rust, our
fork `craftorio/horizon`) has no accessory mod. So we port Curios API as a native Horizon mod and a library that
other native mods use.

The source is Curios API 17.0.2+26.3: branch `26.x`, commit `103982397af5f622790f3799b72724085d6dbcd0`
(2026-11-25), in `../horizon-work/sources/curios`. Its license is LGPL-3.0-or-later. We take it as GPL-3.0-only
(the owner's decision, 2026-11-29), as `NOTICE.md` says.

## What changes

This change gives the first playable version and the API that Artifacts needs. `curios-more` gives the rest of
Curios API. Together they cover all of it.

- **The mod.** A native mod `curios` (the id of the original), `side = "both"`, pinned to the Horizon commit of our
  other mods (`ecf595de…`). It uses CUI for the screen (the owner's decision, 2026-11-29).
- **Default slots for players** (the owner's decision, 2026-11-29): `head`, `necklace`, `back`, `belt`, two `ring`,
  `bracelet` and `charm`, from the data file `data/curios/curios/entities/players.json`.
- **Slot data, in the format of Curios API.** Slot types from `data/<ns>/curios/slots/*.json` and the entity slots
  from `data/<ns>/curios/entities/*.json`, with all their fields and the merge rules of the original. The eleven
  slot types of the original (`curio`, `head`, `necklace`, `back`, `body`, `bracelet`, `hands`, `ring`, `belt`,
  `feet`, `charm`) with their orders and icons. The validators `curios:tag`, `curios:all` and `curios:none`, the item
  tags `curios:<slot>` and `curios:curio`, the tag `curios:generic_exclusions`, the entity tag `curios:player_like`.
- **The inventory of a player.** A player attachment `curios:inventory` that holds, for each slot type, the stacks,
  the cosmetic stacks, the render switches, the active states and the slot count modifiers. It is saved with the
  player and synced to the player and to the players who see them. The slot count follows the pseudo attributes
  `curios:<slot>`, as in the original. Each slot is an item place of the engine (`ItemPlace::Mod`), so other mods
  and the engine reach it.
- **The screen.** A screen with the curio slots in a panel to the left of an inventory, as in the original: pages,
  the render switch of each slot, the empty slot icons and tooltips. A button on the vanilla inventory screen opens
  it. A key (default G) opens and closes it. The server checks every click.
- **Equipping.** Clicks and shift-clicks in the screen. A right-click with an item in the hand, for items that allow
  it. The original's checks: the validators, "can equip", "can unequip", Curse of Binding.
- **Effects of worn items.** The data component `curios:attribute_modifiers` (the same JSON as in the original),
  applied while the item is in an active slot. The tooltip lines "Slot:" and "When worn as …".
- **Death.** The drop rules of the original (`default`, `always_drop`, `always_keep`, `destroy`), `keepInventory`,
  Curse of Vanishing, and the server setting `keepCurios`. Dropped curios go into the death drops, so Knockout puts
  them into the body of the player.
- **Commands.** `/curios list`, `set`, `add`, `remove`, `replace`, `clear`, `drop`, `reset`, at the permission
  level of the original.
- **Drawing on the player.** A renderer registry for other mods (as `ICurioRenderer`), a player render layer that
  calls it, and the render switch of each slot. Curios API itself draws no item: the mods that add the items do.
- **The Rust API for other mods.** Item behaviour (as `ICurio`/`ICurioItem`: tick, equip, unequip, can equip, can
  unequip, drop rule, attribute modifiers, equip from use), slot validators, finding and changing equipped items,
  slot count modifiers, the events of the original (through the engine events `mod_slot_will_change` and
  `mod_slot_changed`, and callbacks of this crate), and the renderer registry.
- **Player text** in en, ru and uk, from the lang files of the original. We add the keys that ru and uk miss and
  the `feet` keys that the original misses.

## Non-goals

- The parts that `curios-more` lists: cosmetic slots on the screen, the slot config strings, non-player entities
  (armour stands), the creative inventory button and the destroy slot, the loot function, the advancement trigger,
  the entity selector option and the NBT predicates, the Fortune, Looting, Mending, ender mask, piglin and powder
  snow effects, the `Inventory.contains` search, `onStateChange` and sync data, the break animation, first-person
  arm drawing, the other 16 languages, JEI areas.
- No change to `../horizon`. Where the engine has no way, the design gives a workaround in the mod or leaves the
  feature for later.
- No items. Curios API adds no accessory items. The Artifacts port adds them.
- No line in `mods.toml` of `../horizon-server` and no GitHub repository until the owner says so.

## Open questions for the owner

The owner approved this change and answered each question on 2026-11-29: the recommended answers, and for
question 1 the answer written there. The design uses these answers.

1. **Which slots does a player get by default?** The original gives no entity a slot: the mods that add items add
   the slots. *The owner's decision, 2026-11-29:* players get slots now, so that the mod can be checked in game
   before Artifacts: `head`, `necklace`, `back`, `belt`, `ring` (2), `bracelet` and `charm`. They come from our own
   data file `data/curios/curios/entities/players.json` (data, not code), so they are easy to change.
2. **The key.** *Recommended:* G, as the original ("Open/Close Curios Inventory", category "Curios"). A player can
   change it in the controls.
3. **The button position.** *Recommended:* the original's default corner, top left of the player model
   (`leftPos + 28`, `topPos + 10`, 10 × 10, the original's sprites), on the survival inventory screen only.
4. **The screen layout.** The original copies the whole survival inventory (2 × 2 crafting grid, armour, off hand,
   player model) and puts the curio panel on its left. *Recommended:* the same, if the first task shows that a
   mod menu can show the armour, off hand and crafting slots of the player. If not: the curio panel and the player's
   inventory and hotbar only, the armour and the model drawn, and a later task for the rest.
   *The owner's decision, 2026-11-29 (after spike 1.2 and the check in game):* the curio panel and the player's
   inventory and hotbar only, with no armour, off hand, model or crafting grid (design.md D5, task 4.8).
5. **Cosmetic slots in v1?** *Recommended:* no. v1 reads `add_cosmetic` and keeps cosmetic stacks in the saved data,
   so nothing is lost. The cosmetic switch on the screen and the drawing of cosmetic items come in `curios-more`.
6. **Curio items and Knockout bodies.** *Recommended:* yes. Curios adds the dropped curios to the death drops with a
   high priority (100), before Knockout (priority 0) takes the drops into the body. Risk: a Knockout body holds at
   most 41 items; more items fall on the ground as in vanilla. A later change in Knockout's own repository can give
   the body room for curios.
7. **The server setting `keepCurios`.** *Recommended:* `default` (follow `keepInventory`), as the original.
8. **Licence of the API crate.** *Recommended:* GPL-3.0-only for all of it, as the owner said. A mod that links the
   API crate is then GPL too. All our mods are GPL-3.0-only, so this is no problem.
