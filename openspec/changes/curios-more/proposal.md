# Curios: the rest of Curios API

## Why

`curios-core` gives the first version and the API that Artifacts needs. This change lists everything else that
Curios API 17.0.2+26.3 (commit `1039823`) has, so that the two changes together cover all of it (the owner's aim,
2026-11-29: 100 % of Curios' features). It is a plan: we write its design and spec deltas when `curios-core` is
shipped and we start this change.

## What changes

- **Cosmetic slots.** The cosmetic switch on the screen (20 × 17, the original's sprites), the cosmetic panel, the
  cosmetic overlay, and drawing the cosmetic item in place of the worn one. The change `curios-paperdoll` (2026-11-30)
  made the screen a paperdoll: the cosmetic panel and the settings `menu.minimumColumns` and `menu.maxSlotsPerPage`
  must be planned again for it when this change starts (its design.md, D9).
- **The slot config.** The original's `slots` setting with its strings (`id=…;size=…;operation=…;order=…;
  use_native_gui=…;add_cosmetic=…;icon=…;drop_rule=…;toggle_render=…`), applied after the data files as `replace`.
- **Client settings.** `enableButton`, `buttonXOffset`, `buttonYOffset`, `creativeButtonXOffset`,
  `creativeButtonYOffset`, `buttonCorner`; server settings `menu.minimumColumns`, `menu.maxSlotsPerPage`.
- **Non-player entities.** Curio inventories for other entity types that the data gives slots (armour stands in
  `curios:player_like`, mobs), their drops and their drawing.
- **The creative inventory.** The small button (8 × 8) on the creative inventory tab; the destroy slot clears the curio
  slots (only in creative mode, which the original does not check).
- **Item behaviour that `curios-core` leaves out.** `on_state_change` (the same item with other data), sync data of an
  item (`can_sync`, `write_sync_data`, `read_sync_data`), the break animation (`curio_break`, its sound and
  particles), slot extensions (`getDisplayStack`, `getSlotTooltip`).
- **Events that `curios-core` leaves out.** `CurioAttributeModifierEvent` (change the modifiers of a stack),
  `DropRulesEvent` (rule overrides), `CurioDropsEvent`, `SlotModifiersUpdatedEvent`, as callbacks of the API.
- **Game effects of worn items.** Fortune and Looting levels (`enchanted_block_loot`, `enchanted_entity_loot`,
  `get_enchantment_level_for`), Mending repairs from experience, extra block experience from Fortune, the ender
  mask (`enderman_anger`), piglins that stay neutral, walking on powder snow, freeze immunity
  (`#minecraft:freeze_immune_wearables`).
- **Search and selectors.** `Inventory.contains` and `hasAnyMatching` also look into the curio slots; the entity
  selector option `curios=…`; curio stacks in `nbt=` predicates.
- **The loot function** `curios:set_curio_attributes` (`loot_function` hook). The original does not register it; we
  do, and we fix its crash on an empty `slot` list.
- **The advancement trigger** `curios:equip_curio` (`player`, `item`, `location`, `curios:slot`).
- **First-person drawing** of worn items on the arm (the original's `renderFirstPersonHand`), and the original's
  model helpers for renderers (`ModelRender`, `HumanoidRender`, `setupHumanoidAnimations`), on JEA's poses.
- **The other 16 languages** of the original (ca_es, de_de, es_es, fr_fr, hu_hu, it_it, ja_jp, ko_kr, lzh, pl_pl,
  pt_br, tok, tr_tr, vi_vn, zh_cn, zh_tw).
- **Recipe viewer areas**, if Horizon gets a recipe viewer mod (the original's JEI exclusion areas).
- **Knockout bodies with room for curios**, in Knockout's own repository, if the owner wants it (open question 6 of
  `curios-core`).

## Non-goals

- No change to `../horizon` without the owner's agreement. Piglins, powder snow, `Inventory.contains`, the selector
  option and the NBT predicates have no hook now. For each, the first try is a native mixin in this mod (as
  Knockout's mixins); an engine change only when the owner agrees, as technical debt.
- REI and EMI: the original turns them off.
- The data fixer of the original (`MixinV1460`): Horizon worlds need no Java data fixes.

## Answers of the owner (2026-11-29)

1. **Native mixins for piglins, powder snow and `Inventory.contains`:** yes, in this mod, when a mod that we port
   needs them (Artifacts needs piglins and powder snow).
2. **The entity selector option and NBT predicates:** put off until a data pack needs them. `ROADMAP.md` keeps
   them under "Put off".
3. **The Horizon changes that Curios needs** (shift-click to another page, slot counts from vanilla armour, curios
   back into their slots when another mod cancels the drops): agreed, as technical debt in
   `craftorio-launcher/docs/horizon-fork.md`.
