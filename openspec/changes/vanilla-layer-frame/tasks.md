# Tasks: worn items in vanilla's model frame, from Horizon

Do these after the owner agrees. Files of our repositories at most 400 lines. Long shell work goes into a script file
in the scratchpad, run with a short `bash <file>`. "In game" means a scratch home under `../horizon-work/`, a client
built with craftorio-launcher's `scripts/horizon-native-client.sh` with CUI, JEA, Knockout, Curios and Paper Curios,
all on the new Horizon commit, and `horizon-ctl screen` after each launch and join (on `"missing-mods"`: the same
build on both sides, or a fresh world; AGENTS.md). Screenshots: `../horizon-work/screenshots/<NN>-vanilla-layer-frame/`.

## 1. Horizon (worktree in `../horizon-work/`, from `373b3b43c0`, one commit)

- [ ] 1.1 `horizon-mod-vocab/src/host/draw.rs`: `BlockEntityDrawContext::model_frame(&mut self) -> bool`, beside
      `set_glint`, with a doc in the style of the file (what it does, where it is true, call it once at the start, the
      axes of the model frame). Check: `cargo check -p horizon-mod-vocab`; the generated wasm side builds
      (`cargo check` of the wasm crates).
- [ ] 1.2 `native_block_entity_draw.rs`: a field `model_frame: Option<Mat4>` on `BlockEntityDraw` and a setter;
      `native_draw_model_frame` multiplies the top pose by it. `game/host/draw.rs`: the host method. Check: unit test
      that a draw with no step returns false and keeps its pose.
- [ ] 1.3 `native_entity_layers.rs`, `registered_layer_geometry`: compute `mob_pose⁻¹ · base_transform(mob, partial,
      camera)` once for the entity and give it to each layer's draw (`guarded_entity_draw` takes it). Check: the
      existing tests of `native_entity_layers_tests.rs` pass unchanged (a layer that does not ask is not changed).
- [ ] 1.4 Tests in a new file next to `native_entity_layers_tests.rs`: a standing player, a sleeping player, a
      swimming player at swim amount 0.5 (half the tilt, matches `base_transform`), a flyer at a few fall flying
      ticks, an upside-down mob, a scaled player: in each, a point at the model root after `model_frame()` equals
      `base_transform`'s; a clone of a swimming mob with its swim cleared gives the standing frame (design.md, D4);
      a screen's draw (`gui_entity_geometry_at`) and the world draw of the same mob give the same frame relative to
      the model. Check: `cargo test -p horizon-client` for these tests.
- [ ] 1.5 Docs: `docs/modding/src/how-to/client/entity-layers.md` (a section "Vanilla's model frame" with a short
      example that draws a posed part), the notes of `hooks/register_entity_layers.rs`, and the doc of
      `EntityRenderLayer::submit`. Check: the book builds (`mdbook build docs/modding` or the repo's docs check).
- [ ] 1.6 The repo's checks for the touched crates (fmt, clippy, the API generator's check if it has one). One
      commit, message in the style of `373b3b43c0`.
- [ ] 1.7 `craftorio-launcher/docs/horizon-fork.md`: a row in "In the fork, to send upstream" for the commit
      (`model_frame`; files; why: Curios' worn items follow the eased swim tilt and every turn of the body); delete
      the put-off row "An entity layer's pose stack is vanilla's layer frame" (line 62). Check: the table renders
      (one row per change).

## 2. Curios

- [ ] 2.1 `HORIZON_COMMIT` and `[native] horizon` in `horizon-mod.toml`: the new commit. Check: `make check`
      builds against it.
- [ ] 2.2 `src/game/render.rs`: push, `model_frame()` (fallback when false: `scale([1, -1, -1])`,
      `translate([0, -1.501, 0])`), the renderers, pop. Delete `src/game/frame.rs`, `src/tests/frame_tests.rs` and
      their `mod` lines. Check: a test with a recording draw context: `model_frame` once, before the first renderer;
      the fallback when it is false; push and pop balanced.
- [ ] 2.3 The API doc of `CurioRenderer` (`src/api/registry.rs:48`, `src/api/mod.rs`) and the guide
      (`README.md`, "Rust API": the frame is the model's, +y down, the front to -z, the posed parts in it; a short
      example with `model_part`). `ROADMAP.md`: the line of `layer-frame` points to this change. Check: read the text
      against design.md, D5.
- [ ] 2.4 `openspec/changes/layer-frame/proposal.md`: one line at the top, "Superseded by `vanilla-layer-frame`".
      Check: `openspec validate --all --strict`.
- [ ] 2.5 Drop the stash "swim-ease counter" (`git stash list`). Check: `git stash list` no longer shows it.

## 3. Paper Curios (its own commit in `../horizon-papercurios`)

- [ ] 3.1 The Horizon pin in `horizon-mod.toml`; `src/render.rs`, `draw_tree`: only `model_part` (no flip, no
      offset); its comment says the frame is the model's. Check: `make check` there.

## 4. In game

- [ ] 4.1 Paper Curios set worn, third person and a second client (LAN guest), screenshots of each:
      swim in water and stop to walk (items on the body in every frame of the turn; a short video or a burst of
      screenshots); crawl under a trapdoor and stand up; elytra take-off, a turn in flight, landing; lie in a bed and
      wake; a Knockout fall and the downed crawl (still the swim pose) and a rescue; death; riptide in rain; a player
      named Dinnerbone (name tag); standing in powder snow until frozen (the shake); `/attribute @s minecraft:scale
      base set 0.5` and `2`. Each: the items stay on the body, also in each change between poses.
- [ ] 4.2 The paperdoll screen: the model and the items look as before (compare with a screenshot from before the
      change).
- [ ] 4.3 Knockout without Curios and Curios without Paper Curios load and run (each mod works alone). Check: a
      launch of each set and `horizon-ctl screen`.
- [ ] 4.4 Stop the test game and server.

## 5. Checks and shipping

- [ ] 5.1 `make check` of Curios and Paper Curios; `openspec validate --strict vanilla-layer-frame`. Archive order:
      `curios-core` and `layer-frame` first, then this change (its MODIFIED delta needs their `curio-rendering`).
- [ ] 5.2 The main session ships: the Horizon commit into our fork, the native client, the pins of all native mods,
      the dev server. Then on the dev server: swim and walk with Paper Curios items; the items do not jump. Say who
      checked it.
- [ ] 5.3 When Knockout's `whole-entity-copy` is built, its tests show the layers' frame of a neutral copy
      (design.md, D4). The main session adds this rule to that change's design (D1) before its code starts.
