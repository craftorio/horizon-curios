# Design: worn items in vanilla's model frame, from Horizon

Horizon is at `373b3b43c0` (`HORIZON_COMMIT`). Paths into Horizon start at `horizon/crates/`.

## Context

- **Java.** `LivingEntityRenderer.submit` does, in order: the feet, the bed offset, `scale(state.scale)`,
  `setupRotations`, `scale(-1, -1, 1)`, the renderer's `scale` (15/16 for a player), `translate(0, -1.501, 0)`; then
  the model and every layer under that stack. Horizon writes the same order down in `base_transform_at`
  (`horizon/crates/horizon-client/src/mobs/render.rs:1206-1337`; the flip, the species scale and the offset at
  `:1334-1336`; the avatar's 15/16 at `render.rs:1414-1420`). Curios' `CuriosLayer.submit` hands the stack on as it
  is (`horizon-work/sources/curios/src/main/java/top/theillusivec4/curios/client/CuriosLayer.java:49-73`).
- **Horizon now.** A mod's layer starts at `mob_pose(feet - camera, body_rot)`: the feet, turned with the body, +z to
  the front, +y up (`horizon/crates/horizon-client/src/game/modding/native_mob_draw.rs:164-166`,
  `native_entity_layers.rs:224-235`). The draw context has `push`, `pop`, `translate`, `rotate_about` and `scale`, but
  no way to set or read a matrix (`horizon/crates/horizon-mod-vocab/src/host/draw.rs:330-351`). A mob's model is
  built in the model's own frame: "+y down, its front towards -z, its feet 24 texels down", reached from the feet
  frame with `scale([1, -1, -1])` and `translate([0, -1.501, 0])` (`draw.rs:539-552`).
- **The posed parts.** `PosedParts` are the parts' poses relative to their parent, in texels, as `setupAnim` left
  them (`horizon/crates/horizon-mod-vocab/src/client/posed_parts.rs:1-5`, `:255-276`). They belong in the model frame.
- **All layer draws go through one function.** The world (`horizon/crates/horizon-client/src/game/mobs/creatures/mod.rs:8362`),
  the own player in third person (`game/interface/perspective.rs:964`) and a screen's entity
  (`game/interface/gui_entity.rs:314`) call `mod_layer_geometry` (`native_mob_draw.rs:306-323`), which calls
  `registered_layer_geometry` (`native_entity_layers.rs:213-237`). Each passes the same `mob`, `partial` and
  `camera` that its model draw used.
- **Curios now.** `src/game/frame.rs:80-122` re-makes `setupRotations` in Horizon's axes; `src/game/render.rs:25-32`
  applies it; renderers then flip into the model frame themselves (`horizon-papercurios/src/render.rs:47-50`).

## D1. The form of the API

- **A. A method on the draw: `draw.model_frame() -> bool` (chosen).** The layer asks for the frame when it wants it.
  Additive: one method on `BlockEntityDrawContext` with a default, one host method, one field on the engine's draw.
  It is the shape of `set_glint`, which came for layers too (commit `4757fdbc17`: `horizon-mod-vocab/src/host/draw.rs`,
  `horizon-client/src/game/host/draw.rs`, `native_block_entity_draw.rs`, `entity-layers.md`). The wasm side comes from
  the vocab, as for `set_glint` (`git grep set_glint` finds no other file). A layer that does not call it is not
  changed.
- **B. More fields in `LivingRenderState`** (the swim amount, the fall flying time, `flyingYRot`, the shake). Each mod
  then re-makes `setupRotations`, as Curios does now, and must follow every vanilla change. The render state is
  `#[non_exhaustive]`, so it is additive, but it keeps the duplicate logic. Rejected.
- **C. An option when the layer is added** (`EntityLayers::add_in(target, layer, LayerFrame::Model)`). Closest to
  Java (the layer always starts in the frame), but it needs a new type and a new registry method on
  `EntityLayers` (`horizon/crates/horizon-mod-vocab/src/client/entity_layers.rs:67-88`), and a layer that serves two
  kinds of target cannot choose per call. Acceptable, not chosen (open question 1).
- **D. A second frame given to `submit`.** Changes the signature of `EntityRenderLayer::submit`
  (`entity_layers.rs:55-60`): breaks every layer. Rejected.

## D2. What `model_frame` does

- It multiplies the current pose by `R = mob_pose⁻¹ · base_transform(mob, partial, camera)`. At the start of a layer
  the current pose is `mob_pose`, so the result is exactly `base_transform`: the model's frame. After a `translate`
  or a `push`, it applies the same step to the pose the layer has (as `PoseStack.mulPose` would).
- `R` is computed once for each entity with layers, in `registered_layer_geometry`, before the first layer, and kept
  in a new field of `BlockEntityDraw` (`native_block_entity_draw.rs:211-239`): `model_frame: Option<Mat4>`. Each
  layer's draw gets the same `R` (`guarded_entity_draw` builds a new draw for each layer,
  `native_entity_renderers.rs:193-236`, so the field is passed in, not left over). The cost is one
  `base_transform` a frame for an entity that has layers; entities with no layer pay nothing
  (`native_entity_layers.rs:184-190`).
- It returns false and changes nothing in a draw with no `R`: block entities, render hooks, entity renderers, a
  nested `block_entity` draw.
- Calling it twice applies `R` twice. The doc says to call it once, at the start.
- `base_transform` already holds the enderman's and the shulker's render offsets (`render.rs:1176-1186`); since `R`
  is relative to `mob_pose`, they come through.

## D3. The frame agrees with the model in every draw

`R` uses the `mob`, `partial` and `camera` that the caller of `mod_layer_geometry` drew the model with. So:

- **The world** and **the own player in third person**: the same values as the model draw
  (`creatures/mod.rs:8205`, `8362`; `perspective.rs:964`).
- **A screen's entity** (`DrawContext::entity`, `gui_entity_geometry_at`, `gui_entity.rs:273-315`): the copy and
  camera of the screen draw. Curios' paperdoll shows a standing player, so its frame gives the same picture as now:
  `frame.rs` for a standing player is `rotY(body) · scale(1) · rotY(180 - body) · rotY(180) · scale(15/16)`
  = `scale(15/16)` in Horizon's axes, which with the renderer's own flip is `base_transform`'s model frame.
- **The illusioner's mirror images** are drawn from a shifted camera (`render.rs:1670-1690`); layers draw once, at
  the real place, as now.

## D4. Knockout's whole-entity copy (not built)

`../horizon-knockout/openspec/changes/whole-entity-copy/design.md` (D1) draws a copy of an entity "by the body of
`gui_entity_geometry_at`" and puts the vertices under the caller's pose (`append_posed`). The layers' `R` is then
computed from the copy, in the copy's own draw, and the caller's pose applies to the model and the layers alike. Two
rules keep them the same, and the Knockout change must keep them:

- `neutral_pose` must change the copy (the swim amount, `fall_flying`, the sleep, the death time, the spin, the crouch)
  before the draw, not only the model's transform. Then `base_transform` gives the neutral frame for the model and
  for the layers.
- The copy must go through `mod_layer_geometry` with the same `mob`, `partial` and `camera` as its model.

A test in this change covers the first rule in general: a cloned mob with its swim cleared gives the standing frame.

## D5. Curios

- `render.rs`: `draw.push()`, `draw.model_frame()`, the renderers, `draw.pop()`. If `model_frame()` is false (not
  possible in a layer, but the API allows it), Curios applies `scale([1, -1, -1])` and `translate([0, -1.501, 0])`,
  so a renderer always gets the model's axes.
- `frame.rs`, `frame_tests.rs` and `PLAYER_SCALE` go. The layer on non-player types (`curios-shown`) gets each type's
  own frame for free (no 15/16 for a skeleton, its own `setupRotations`), where `frame.rs` scales every entity by 15/16.
- A test of the layer with a recording draw context: `model_frame` is called once, before the first renderer; the
  fallback runs when it is false; push and pop are balanced.

## D6. Paper Curios

`draw_tree` (`horizon-papercurios/src/render.rs:47-51`) keeps only `draw.model_part(root, SPRITE, 0xFFFFFF)`. The
model's boxes are already in model texels with the poses of `PosedParts` (`render.rs:29-42`), so nothing else
changes.

## Risks

- A renderer of another mod written for the old frame draws upside down. Only Paper Curios exists; it changes in the
  same step.
- The engine change waits for upstream. Until upstream takes it, our fork carries one more commit
  (`craftorio-launcher/docs/horizon-fork.md`).
