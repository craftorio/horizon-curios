# Tasks: worn items lie with the body

"In game" means a scratch home under `../horizon-work/`, a client built with craftorio-launcher's
`scripts/horizon-native-client.sh` with CUI, JEA, Knockout, this mod and Paper Curios, and a check for the "Mods are
missing" screen after each launch (AGENTS.md). Screenshots: `../horizon-work/screenshots/33-head-items-and-poses/`.

## 1. The frame

- [x] 1.1 `src/game/frame.rs`: the steps from the render state. Tests (`src/tests/frame_tests.rs`): a standing player
      keeps the frame at 15/16 for any body turn and scale; a sleeper's head points along the bed and the feet move
      1.52 blocks; a swimmer lies forward and follows the pitch only in water; a flyer lies along the look; a dead
      player falls to the side.
- [x] 1.2 `src/game/render.rs`: the layer applies the steps once, before the renderers.
- [x] 1.3 Paper Curios: no own 15/16 scale (`horizon-papercurios/src/render.rs`).

## 2. In game

- [x] 2.1 With Paper Curios: stand (no change), sleep in a bed, swim, crawl, fly with an elytra, a Knockout fall.
      The items lie with the body. Screenshots.
      Done (2026-11-30, single player and a LAN guest, Horizon 373b3b43c0): standing as before (1); the items lie
      along the bed (2); swimming and elytra flight: the hat, sash, belt and cape lie with the body (3, 4); a
      Knockout body on the ground, seen by the guest: the items lie with it (5-guest-*). Open: in the first ticks of
      a Knockout fall (6-fall-tick-2, 4) the pose is already the swimming pose while the body still tips over, so
      the items lie flat before the body does: Horizon gives no swim amount (proposal, "What Horizon does not
      give").

## 3. Checks

- [x] 3.1 `make check` of Curios and Paper Curios, `openspec validate --all --strict`.
