# Curios: worn items in vanilla's model frame, from Horizon

## Why

Worn items jump in the air when a player goes from swimming to walking. The owner saw it on the dev server
(2026-11-30). The cause is the layer frame that Curios makes itself (change `layer-frame`).

In Java, a `RenderLayer` gets the `PoseStack` after `LivingEntityRenderer`'s `setupRotations`, the flip
`scale(-1, -1, 1)`, the renderer's `scale` and `translate(0, -1.501, 0)`. A layer and every item renderer follow the
body exactly: the eased swim tilt, the elytra tilt and its turn in flight, the bed, death, the riptide spin, upside
down, the frozen shake and the model scale. The original Curios only passes that stack on
(`horizon-work/sources/curios/src/main/java/top/theillusivec4/curios/client/CuriosLayer.java:49-73`). Its
`ICurioRenderer` has no helpers of its own for the frame
(`horizon-work/sources/curios/src/main/java/top/theillusivec4/curios/api/client/ICurioRenderer.java:55-404`).

Horizon gives a mod's entity layer only the feet and the body turn: `mob_pose`
(`horizon/crates/horizon-client/src/game/modding/native_mob_draw.rs:164-166`), used by `registered_layer_geometry`
(`horizon/crates/horizon-client/src/game/modding/native_entity_layers.rs:213-237`). So Curios re-makes the rotations
from the render state (`src/game/frame.rs:80-122`). The render state has no swim amount and no fall flying time
(`horizon/crates/horizon-mod-vocab/src/client/entity_renderers.rs:38-71`). So `frame.rs` turns the body fully at once
in the swimming pose (`src/game/frame.rs:111-115`) and drops the tilt at once when the pose ends, while vanilla eases
it over about 11 ticks (`horizon/crates/horizon-client/src/mobs.rs:5225-5238`, 0.09 a tick).

Horizon already computes all of vanilla's frame for its own model draw: `base_transform_at`
(`horizon/crates/horizon-client/src/mobs/render.rs:1206-1337`), with the swim amount
(`render.rs:1318-1332`), the fall flying time and turn (`render.rs:1285-1306`), the shake (`render.rs:1208-1212`) and
the model flip, scale and offset (`render.rs:1334-1336`). The model is drawn from it
(`render.rs:1676`, `1699`, `1748`).

The owner's decision (2026-11-30): fix this in Horizon (our fork, at `373b3b43c0`) and send it upstream.

## What changes

### Horizon (one commit, additive; to send upstream)

- A new method of the draw context, `BlockEntityDrawContext::model_frame(&mut self) -> bool`
  (`horizon-mod-vocab/src/host/draw.rs`, beside `set_glint`, `draw.rs:388-396`). In an entity layer it multiplies
  the current pose by the step from the layer's start frame (the feet, turned with the body) to vanilla's model
  frame: the pose that `LivingEntityRenderer` draws the model and its layers in. True when it did. False, with no
  change, in any draw that is not an entity layer's. See design.md, D1 and D2.
- The engine sets that step once for each entity with layers, from the same mob, partial tick and camera that the
  model is drawn from: `mob_pose⁻¹ · base_transform(mob, partial, camera)`. So the world draw, the own player in
  third person and a screen's entity (`DrawContext::entity`, `gui_entity.rs:314`) all agree with their model.
- Existing layers that do not call it are not changed.
- Tests, the modding book (`docs/modding/src/how-to/client/entity-layers.md`, the hook notes in
  `horizon-mod-vocab/src/hooks/register_entity_layers.rs:12-71`), and a row "to send upstream" in
  `craftorio-launcher/docs/horizon-fork.md` that replaces the put-off row "an entity layer's pose stack is vanilla's
  layer frame" (`horizon-fork.md:62`).

### Curios

- The layer calls `draw.model_frame()` once, before the renderers (`src/game/render.rs:25-32`).
- `src/game/frame.rs` and `src/tests/frame_tests.rs` are deleted. Java's Curios adds nothing on top of the layer
  stack, so nothing of the frame stays in Curios.
- The frame that a `CurioRenderer` gets is now vanilla's model frame, as Java's renderers get it: +y down, the front
  towards -z, the origin at the model's root (24 texels above the feet), the model scale in. The posed parts
  (`PosedParts`) are in this frame, so a renderer draws `model_part` at once. This changes the axes that renderers
  get. The API doc (`src/api/registry.rs:48`, `src/api/mod.rs`) and the guide for mod authors (`README.md:52-53`)
  say so.
- `layer-frame` is superseded: its requirement is replaced here (spec delta), and its proposal gets a line that
  points to this change.

### Paper Curios (its own commit)

- `draw_tree` loses its own flip and offset (`horizon-papercurios/src/render.rs:44-51`): it draws `model_part` in
  the frame it gets.

## Non-goals

- `model_frame` in other draws: the render hook pair (`render_living_pre/post`, `render_player_pre/post`), entity
  renderers (`register_entity_renderers`) and block entities. In Java only a layer gets this stack. A later
  change can add it there.
- A change of the default frame of existing layers. Upstream mods depend on it.
- More fields in `LivingRenderState` (the swim amount, the fall flying time). See design.md, D1, option B.
- First-person drawing (`renderFirstPersonHand`): `curios-more`.
- Knockout's whole-entity copy (`../horizon-knockout/openspec/changes/whole-entity-copy`, not built). This change
  only states what it must keep (design.md, D4).

## Rejected: a swim ease counter in the mod

An uncommitted try is kept in `git stash` of this repository ("swim-ease counter", 2026-11-30). It counts the swim
amount and the fall flying time in Curios, per entity id, each client tick, and feeds them to `frame.rs`. It is
rejected:

- It copies engine logic (`SwimAnimation`, `mobs.rs:5215-5238`; the fall flying ticks, `mobs.rs:5249-5253`) and
  can drift from it: an entity that comes into view mid-swim, a skipped tick, a pause, a screen's copy.
- It still misses the turn in flight (`flyingYRot`), the frozen shake, the riptide with an elytra and every other
  `setupRotations` of other entity types (the layer goes on all living types in `curios-shown`).
- Every renderer ported later would depend on Curios' copy of the frame, not on the game's.

The stash is dropped when this change is done.

## Horizon changes

1. **Needed: `BlockEntityDrawContext::model_frame`** (design.md, D1-D3). No mod-side way gives the eased swim
   amount, the fall flying time and turn, or the shake: the render state does not have them, and a mod cannot read
   the engine's pose matrix. The stashed mod-side counter is the only workaround, and it is rejected above.
   One commit in a worktree under `../horizon-work/`, then our fork; a row "to send upstream" in
   `craftorio-launcher/docs/horizon-fork.md`, replacing the put-off row.

## Impact

- Horizon: `horizon-mod-vocab/src/host/draw.rs`, `horizon-client/src/game/host/draw.rs` (beside `set_glint`,
  `:365-366`), `horizon-client/src/game/modding/native_block_entity_draw.rs` (a field on `BlockEntityDraw`,
  `:211-239`), `native_entity_layers.rs` (`registered_layer_geometry`), a new test file next to
  `native_entity_layers_tests.rs`, the modding book.
- Curios: `src/game/render.rs`, `src/game/mod.rs`, `src/tests/mod.rs`, `src/api/registry.rs`, `src/api/mod.rs`,
  `README.md`, `ROADMAP.md`, `HORIZON_COMMIT` and `[native] horizon` in `horizon-mod.toml`; `frame.rs` and
  `frame_tests.rs` deleted.
- Paper Curios: `src/render.rs` and its Horizon pin.
- `curios-shown`: its `api::draw_worn` (`openspec/changes/curios-shown/proposal.md`, "A client call to draw for an
  entity") would also draw in the model frame. See open question 2.
- The other native mods move to the new Horizon commit when the main session ships, as with each Horizon commit.

## Open questions for the owner

**Answered (the owner, 2026-11-30):** every question below as recommended ("по всем рекомендациям да").


1. **The form of the API.** A method on the draw, `draw.model_frame()`, that a layer calls when it wants vanilla's
   frame; or an option when the layer is added (`EntityLayers::add` with a frame choice). *Recommended: the method.*
   It is one additive method in the style of `set_glint` (which was added for layers too), needs no change of the
   layer registry or of `EntityRenderLayer`, and a wasm mod gets it as any other draw method (design.md, D1).
2. **`curios-shown`'s `api::draw_worn`.** Knockout's `whole-entity-copy` no longer needs it: Curios' layer runs
   inside the whole-entity draw. *Recommended: drop `draw_worn` from `curios-shown`.* If it stays, it draws in a
   model frame that the caller gives, and the caller must make that frame itself.
