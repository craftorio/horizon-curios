# Roadmap

The features of Curios for Horizon: what is done, and what comes next. The aim is all of Curios API 17.0.2+26.3
(the owner, 2026-11-29). The plans are the OpenSpec changes in `openspec/changes/`. Keep this file in step with
them: tick a feature here when its change ships.

## Done (`curios-core`, version 0.1)

- [x] Slot types and entity slots from data files, in the format of the original; `/reload` reads them again.
- [x] Default player slots: head, necklace, back, belt, two rings, bracelet, charm.
- [x] The Curios screen: the curio panel with the player's inventory and hotbar (no armour, off hand or player
      model; the owner, 2026-11-29), a button on the inventory screen and one back, the key G (it can be changed in
      the controls screen), pages, render switches, slot icons and tooltips.
- [x] Clicks, shift-clicks on one page, drag, double click, throw, number keys; the cursor item stays between the
      inventory and the Curios screen.
- [x] Equip from use (a right click), with its sound.
- [x] Worn items on the player model, seen by other players.
- [x] Attribute modifiers of worn items (`curios:attribute_modifiers`); slot counts from curio items; tooltips.
- [x] Death: curios go into a Knockout body; `keepInventory` and the setting `keep_curios`; Curse of Vanishing and
      Curse of Binding.
- [x] Slots and items stay after a relog and a server restart.
- [x] `/curios list | replace | set | add | remove | clear | drop | reset` for operators.
- [x] The Rust API for other native mods: curio items, validators, renderers, find and change slots; a guide.
- [x] Languages: en, ru, uk.

## In work (`curios-paperdoll`)

- [x] The Curios screen as a paperdoll (the owner, 2026-11-30): the player model in the middle, the real armour slots
      beside it, a fixed place for each slot type around it, locked places for the slot types the player has no slot
      of, an extra strip with pages for the other slots, the inventory and the hotbar under it, or beside it in a small
      window. Done and checked in a scratch home; it ships with `curios-core`.
- [ ] The armour on the screen's player model: Horizon draws this model without its armour (put off,
      `craftorio-launcher/docs/horizon-fork.md`).

## Needs a Horizon change (agreed by the owner, 2026-11-29)

These are in `craftorio-launcher/docs/horizon-fork.md`, "Needed, put off".

- [ ] Shift-click into a full page goes to a page with room (task 4.4 of `curios-core`).
- [ ] Slot counts from vanilla armour: a mod registers the attributes `curios:<slot>` (task 6.3 of `curios-core`).
- [ ] When another mod cancels the death drops, the curios go back into their slots, as the spec first said. Now
      they are lost, as in the original. This needs a second listener on the same hook.

## Next (`curios-more`)

Game effects of worn items (first, because Artifacts needs them):

- [ ] Fortune and Looting levels; Mending repairs from experience; more block experience from Fortune.
- [ ] The ender mask (endermen stay calm) and freeze immunity.
- [ ] Piglins stay neutral and walking on powder snow: a native mixin in this mod (the owner agreed, 2026-11-29).
- [ ] `Inventory.contains` and `hasAnyMatching` also look into the curio slots: a native mixin (agreed).

For players:

- [ ] Cosmetic slots: the switch, the panel, the overlay, the cosmetic item drawn in place of the worn one.
- [ ] The button on the creative inventory; the destroy slot clears the curio slots (creative only).
- [ ] Curio slots on armour stands and mobs: their drops and drawing.
- [ ] Worn items in first person, on the arm.
- [ ] The 16 other languages of the original.
- [ ] Settings: the place of the inventory button, the slot config strings, columns and slots on one page (the
      last two are planned again for the paperdoll screen).

For mod authors:

- [ ] `on_state_change`, item sync data, the break animation with its sound and particles.
- [ ] Slot extensions (display stack, slot tooltip).
- [ ] Callbacks: modifier changes, drop rule overrides, drops, slot count updates.
- [ ] The loot function `curios:set_curio_attributes`.
- [ ] The advancement trigger `curios:equip_curio`.
- [ ] Model helpers for renderers, on JEA's poses.
- [x] The layer turns the pose stack as vanilla's layer frame does (`setupRotations`: sleep, swim, fall flying,
      death; the player scale 15/16) before it calls the renderers (`layer-frame`, 2026-11-30, superseded by
      `vanilla-layer-frame`). Found with Paper Curios: a worn item stayed upright on a sleeping or swimming player.
- [x] The layer draws in Horizon's model frame (`draw.model_frame()`, change `vanilla-layer-frame`, 2026-12-01): the
      items follow the eased swim tilt, the elytra tilt and its turn in flight, the shake and every other turn of
      the body. It replaces the frame of `layer-frame`.
- [ ] Other Horizon mods cannot add to the tags `curios:<slot>` (Horizon: no files in another mod's namespace); they
      use a slot validator and slot files in their own namespace, as Paper Curios does. The "Slot:" tooltip line reads
      only the tags.

A test set of worn items: Paper Curios, a separate mod (`craftorio/horizon-papercurios`).
- [ ] Recipe viewer areas, when Horizon has a recipe viewer mod.

## Put off

- The entity selector option `curios=…` and curio stacks in `nbt=` predicates. We make them when a data pack needs
  them (the owner, 2026-11-29).
- Knockout bodies with their own curio slots: only if the owner asks.

## Not planned

- REI and EMI support: the original turns them off.
- The data fixer of the original (`MixinV1460`): Horizon worlds need no Java data fixes.
