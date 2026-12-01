# Curios for Horizon

Curios (mod id `curios`) is a mod for [Horizon](https://playhorizon.dev) (Minecraft Java Edition 26.3 in Rust, our
fork `craftorio/horizon`). It is a port of the Java mod [Curios API](https://github.com/TheIllusiveC4/Curios) by
TheIllusiveC4, for Craftorio's Horizon server.

**Status: first version (0.1).** What is done and what comes next: [`ROADMAP.md`](ROADMAP.md).
The first plan was `openspec/changes/curios-core/`; the next change, `openspec/changes/curios-more/`, adds the rest
of the original.

## What it gives

- Accessory slots for players: a ring, a necklace, a belt, a charm, a head slot and more. The slot types, their
  order and their icons are those of Curios API.
- A paperdoll screen: the player model in the middle, the armour beside it, and a fixed place for each kind of
  accessory around it (head, body, back, hands, belt and feet on the left; necklace, bracelet, two rings and charm on
  the right). A place that the player has no slot for is dimmed and locked. Other slots (more rings, the slots of
  other mods) are in a strip with pages under the model. The inventory and the hotbar are under it, or beside it when
  the window is small. A button on the inventory screen and a key (G) open it; a button on it goes back to the
  inventory.
- Accessories on the player model, with a switch to hide them.
- An API for other mods: slot types and slots in data files (the format of Curios API), item tags `curios:<slot>`,
  and Rust functions that other native mods call (equip, find, events, attribute modifiers).

## For mod authors

### Data files

The format is that of Curios API, so the data files of its mods work without a change.

- `data/<namespace>/curios/slots/<id>.json`: a slot type (`size`, `operation`, `order`, `icon`, `add_cosmetic`,
  `use_native_gui`, `render_toggle`, `drop_rule`, `validators`, `entities`, `replace`). Files of the same id merge
  as in the original.
- `data/<namespace>/curios/entities/<name>.json`: which entities have which slot types.
- The item tag `curios:<slot>` lets an item into that slot type; `curios:curio` lets it into every slot type.
- The data component `curios:attribute_modifiers` gives attribute modifiers while the stack is worn. An entry of
  type `curios:<slot>` changes the slot count of that slot type:

```
/give @s minecraft:gold_nugget[curios:attribute_modifiers={modifiers:[{type:"minecraft:max_health",
  id:"mymod:ring_health",amount:4.0d,operation:"add_value",slot:"ring"}]}]
```

### Rust API

A native mod declares `curios = "^0.1"` in `[dependencies]` of its `horizon-mod.toml` and uses the crate alias
`curios`. The functions are in `curios::api` (see its doc comments):

- `register_item(item, behaviour)`: a `CurioItem` for an item id: `tick`, `on_equip`, `on_unequip`, `can_equip`,
  `can_unequip`, `drop_rule`, `can_equip_from_use` (a right-click puts it on), `equip_sound`.
- `register_validator(id, validator)`: a slot validator that slot files name in `validators`.
- `register_renderer(item, renderer)`: a `CurioRenderer` that draws the worn stack on the player model. It draws in
  vanilla's model frame of the player, as the original's renderers do: +y down, the front towards -z, the origin at
  the model's root, the model's scale and every turn of the body (bed, swim, elytra, death) in it. The posed parts
  are in the same frame, so a model tree that takes their poses lies on the body with no more steps:

  ```rust,ignore
  fn render(&self, _stack: &ItemStack, _context: &SlotContext, parts: Option<&PosedParts>,
            draw: &mut dyn BlockEntityDrawContext) {
      let Some(body) = parts.and_then(|p| p.get(HumanoidPart::Body)) else { return };
      let mut belt = self.belt.lock().unwrap(); // a ModelPart tree with a part "body"
      belt.get_child_mut("body").unwrap().load_pose(body.pose);
      draw.model_part(&belt, "mymod:entity/belt", 0xFFFFFF);
  }
  ```
- `equipped`, `find`, `set_stack`, `slot_modifier`: read and change the slots of a player on the server.
- `try_equip(host, context, stack)`: puts a stack into an empty slot with the checks of a click (the slot is active,
  its validators and tags take the stack, the item's `can_equip` agrees); the stack comes back when it cannot.
- `show_on(host, entity, worn)` and `shown_on(host, entity)`: a non-player entity shows a set of stacks, each with
  its slot and render switch, drawn as a player's worn stacks (the layer is on every living entity type). It only
  draws: no effects, no slots, no drops. It is the entity attachment `curios:shown`, saved and synced; an empty list
  removes it. Knockout shows the curios of a dead player on the body this way:

  ```rust,ignore
  mod_api::if_installed!(host, curios, {
      let worn = curios::api::death_drops(player); // in living_drops, after Curios' listener (priority 100)
      curios::api::show_on(host, body_entity, worn);
  });
  ```
- `death_drops(player)`: the curios that Curios put into the drops of the player's death in this tick, with their
  slots and render switches. `take_for_death(host, player)`: the death rules for a death without drops; the dropped
  stacks come back for the caller to place.
- The engine hook `mod_slot_will_change` can refuse a change of a slot. Its source is `curios:menu` (the screen),
  `curios:command` or `curios:api` (the item place `curios:slot`, also equip from use). The death drops do not ask.
- The engine hook `mod_slot_changed` tells about each change of an active slot, on the next server tick, with the
  source `curios:tick`.
- The item place `curios:slot` (`ItemPlace::Mod`) reaches one slot through the engine's item transactions.

### Commands and settings

- `/curios list | replace | set | add | remove | clear | drop | reset`, for operators of level 2.
- The server setting `keep_curios` in `curios-server.toml`: `on` keeps the curios on death, `off` drops them,
  `default` follows the game rule `keepInventory`. Dropped curios go into a Knockout body.

## License and credits

This mod is licensed as a whole under the GNU General Public License, version 3 only (`GPL-3.0-only`, `LICENSE`)
(the owner's decision, 2026-11-29). It is a derivative work of Curios API, which is LGPL-3.0-or-later; the LGPL lets
us convey it under the GPL. Its code follows the original's logic, and it will carry the original's assets.

- Curios API: https://github.com/TheIllusiveC4/Curios, by TheIllusiveC4 (C4) and its contributors.
- `NOTICE.md` names the source commit and every file taken from Curios API.

## Building and testing

`make check`: the line limit (no Rust file longer than 400 lines), the license copies, `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings` and `cargo test`. See `AGENTS.md`.
