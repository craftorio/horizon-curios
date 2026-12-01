# Curios: worn items lie with the body

Superseded by `vanilla-layer-frame`.

## Why

A worn item stays upright when the player sleeps, swims, crawls, flies with an elytra or lies in a Knockout fall
(found with Paper Curios, 2026-11-30: `../horizon-work/screenshots/32-paper-curios/12-*`, `13-*`; design D9 of
`horizon-papercurios/openspec/changes/paper-curios`). Horizon gives an entity layer only the player's place and body
turn. Vanilla gives a layer more: the bed offset, the entity scale, `setupRotations` (sleep, death, the riptide spin,
upside down), `AvatarRenderer.setupRotations` (fall flying, swimming) and `AvatarRenderer.scale` (15/16). The
original Curios gets all of this from the game. Paper Curios added the 15/16 scale itself.

The owner agreed (2026-11-30) to make the frame in Curios' layer, which has the render state, so that every renderer
gets the right frame.

## What changes

- `src/game/frame.rs`: the steps from Horizon's layer frame to vanilla's, from the render state (`pose`,
  `bed_orientation`, `death_time`, `x_rot`, `scale`, `is_upside_down`, `is_in_water`, `body_rot`, `age`). The frame
  keeps Horizon's axes (+y up, +z to the front), so a renderer still turns it into the model's frame.
- `src/game/render.rs`: the layer applies the steps once, then calls the renderers.
- Paper Curios removes its own 15/16 scale (its own commit).

## What Horizon does not give (open)

The render state has no swim amount, no fall flying time, no `flyingYRot` and no frozen shake. So:

- the swimming pose turns the items fully at once; vanilla turns the body over a few ticks when a swim starts or
  stops, and the items jump there;
- a flyer's items are turned as if fully flying from the first tick, and do not roll with a turn in flight;
- a frozen player's shake is not followed.

The Horizon change for this is already in `craftorio-launcher/docs/horizon-fork.md` ("Needed, put off": the layer
frame, or `swimAmount` in `LivingRenderState`).

## Impact

- Curios: two files and tests. No change to the API types; the frame that a `CurioRenderer` gets is now vanilla's.
- Paper Curios: `src/render.rs` loses its scale.
