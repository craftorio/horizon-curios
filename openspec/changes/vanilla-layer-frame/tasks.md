# Tasks: worn items in vanilla's model frame, from Horizon

Do these after the owner agrees. Files of our repositories at most 400 lines. Long shell work goes into a script file
in the scratchpad, run with a short `bash <file>`. "In game" means a scratch home under `../horizon-work/`, a client
built with craftorio-launcher's `scripts/horizon-native-client.sh` with CUI, JEA, Knockout, Curios and Paper Curios,
all on the new Horizon commit, and `horizon-ctl screen` after each launch and join (on `"missing-mods"`: the same
build on both sides, or a fresh world; AGENTS.md). Screenshots: `../horizon-work/screenshots/<NN>-vanilla-layer-frame/`.

## 1. Horizon (worktree in `../horizon-work/`, from `373b3b43c0`, one commit)

- [x] 1.1 `horizon-mod-vocab/src/host/draw.rs`: `BlockEntityDrawContext::model_frame(&mut self) -> bool`, beside
      `set_glint`, with a doc in the style of the file (what it does, where it is true, call it once at the start, the
      axes of the model frame). Check: `cargo check -p horizon-mod-vocab`; the generated wasm side builds
      (`cargo check` of the wasm crates).
      Done in Horizon `3e55f2f929`. `cargo check` of `horizon-mod-api` for `wasm32-unknown-unknown`: the guest wire (`wire_guest_generated.rs`) has `model_frame`.
- [x] 1.2 `native_block_entity_draw.rs`: a field `model_frame: Option<Mat4>` on `BlockEntityDraw` and a setter;
      `native_draw_model_frame` multiplies the top pose by it. `game/host/draw.rs`: the host method. Check: unit test
      that a draw with no step returns false and keeps its pose.
- [x] 1.3 `native_entity_layers.rs`, `registered_layer_geometry`: compute `mob_pose⁻¹ · base_transform(mob, partial,
      camera)` once for the entity and give it to each layer's draw (`guarded_entity_draw` takes it). Check: the
      existing tests of `native_entity_layers_tests.rs` pass unchanged (a layer that does not ask is not changed).
      `guarded_entity_draw` takes the step (`None` for an entity renderer). The existing layer tests pass, the daily ones too (run with `HORIZON_TEST_RESOURCES`).
- [x] 1.4 Tests in a new file next to `native_entity_layers_tests.rs`: a standing player, a sleeping player, a
      swimming player at swim amount 0.5 (half the tilt, matches `base_transform`), a flyer at a few fall flying
      ticks, an upside-down mob, a scaled player: in each, a point at the model root after `model_frame()` equals
      `base_transform`'s; a clone of a swimming mob with its swim cleared gives the standing frame (design.md, D4);
      a screen's draw (`gui_entity_geometry_at`) and the world draw of the same mob give the same frame relative to
      the model. Check: `cargo test -p horizon-client` for these tests.
      `native_layer_model_frame_tests.rs` (10 tests with the unit test of 1.2); also a daily test in `native_entity_layers_tests.rs`: a layer in the model frame draws from the root of a real skeleton (`tools/ci/ignored-tests/` row).
- [x] 1.5 Docs: `docs/modding/src/how-to/client/entity-layers.md` (a section "Vanilla's model frame" with a short
      example that draws a posed part), the notes of `hooks/register_entity_layers.rs`, and the doc of
      `EntityRenderLayer::submit`. Check: the book builds (`mdbook build docs/modding` or the repo's docs check).
      mdbook is not installed here, so the book was not built; the page is plain Markdown with one `rust,ignore` block.
- [x] 1.6 The repo's checks for the touched crates (fmt, clippy, the API generator's check if it has one). One
      commit, message in the style of `373b3b43c0`.
      fmt (one old diff in `horizon-client-render/src/skins.rs`, not ours), clippy `-D warnings` of `horizon-client` and `horizon-mod-vocab`, the API generator's tests. The commit is on our `main` (not pushed).
- [x] 1.7 `craftorio-launcher/docs/horizon-fork.md`: a row in "In the fork, to send upstream" for the commit
      (`model_frame`; files; why: Curios' worn items follow the eased swim tilt and every turn of the body); delete
      the put-off row "An entity layer's pose stack is vanilla's layer frame" (line 62). Check: the table renders
      (one row per change).

## 2. Curios

- [ ] 2.1 `HORIZON_COMMIT` and `[native] horizon` in `horizon-mod.toml`: the new commit. Check: `make check`
      builds against it.
      Left to the main session (the brief: it pushes Horizon and bumps the pins). `make check` builds against the
      local `../horizon` at `3e55f2f929`; the game build pinned the mods only in its copy of the build script.
- [x] 2.2 `src/game/render.rs`: push, `model_frame()` (fallback when false: `scale([1, -1, -1])`,
      `translate([0, -1.501, 0])`), the renderers, pop. Delete `src/game/frame.rs`, `src/tests/frame_tests.rs` and
      their `mod` lines. Check: a test with a recording draw context: `model_frame` once, before the first renderer;
      the fallback when it is false; push and pop balanced.
- [x] 2.3 The API doc of `CurioRenderer` (`src/api/registry.rs:48`, `src/api/mod.rs`) and the guide
      (`README.md`, "Rust API": the frame is the model's, +y down, the front to -z, the posed parts in it; a short
      example with `model_part`). `ROADMAP.md`: the line of `layer-frame` points to this change. Check: read the text
      against design.md, D5.
- [x] 2.4 `openspec/changes/layer-frame/proposal.md`: one line at the top, "Superseded by `vanilla-layer-frame`".
      Check: `openspec validate --all --strict`.
- [x] 2.5 Drop the stash "swim-ease counter" (`git stash list`). Check: `git stash list` no longer shows it.

## 3. Paper Curios (its own commit in `../horizon-papercurios`)

- [x] 3.1 The Horizon pin in `horizon-mod.toml`; `src/render.rs`, `draw_tree`: only `model_part` (no flip, no
      offset); its comment says the frame is the model's. Check: `make check` there.
      Done but the pin (as 2.1). The README's "Known gaps" line is updated too.

## 4. In game

- [x] 4.1 Paper Curios set worn, third person and a second client (LAN guest), screenshots of each:
      swim in water and stop to walk (items on the body in every frame of the turn; a short video or a burst of
      screenshots); crawl under a trapdoor and stand up; elytra take-off, a turn in flight, landing; lie in a bed and
      wake; a Knockout fall and the downed crawl (still the swim pose) and a rescue; death; riptide in rain; a player
      named Dinnerbone (name tag); standing in powder snow until frozen (the shake); `/attribute @s minecraft:scale
      base set 0.5` and `2`. Each: the items stay on the body, also in each change between poses.
      Done on a local dedicated server with Host and Guest (and a third client, Dinnerbone), the client built from
      `3e55f2f929` with CUI, JEA, Knockout, Curios, Paper Curios, Storage Core and Backpacks (the pins rewritten only in
      the copy of the build script). The Host wore the set (no cape) and a worn backpack. Screenshots in
      `horizon-work/screenshots/44-layer-frame/` (bursts from the Host's third person and the Guest): swim and out onto
      the floor (14-15: mid-ease the tilted body keeps the hat and the backpack, no jump), crawl and stand up (20-21),
      elytra take-off, a rolled turn and the landing (30-33), bed (40-42), Knockout fall, downed crawl, rescue and a death
      by /giveup (50-58), riptide (60), the frozen shake (61), scale 0.5 and 2 (62). In each the items stay on the body.
      Found, not of this change: (a) both mods keep the entities of the last tick that drew them (`client::worn_by`,
      Backpacks' `worn`): two client ticks with no frame between (a 4K screenshot, any hitch over 50 ms) empty the cache,
      and the items are missing for one frame; (b) Horizon does not turn a player named Dinnerbone upside down
      (`anim::upside_down` reads only the custom name), so the upside-down frame is checked by the unit test only; (c) the
      Guest did not draw the items of a player who joined after it (Dinnerbone itself and the Host did).
- [x] 4.2 The paperdoll screen: the model and the items look as before (compare with a screenshot from before the
      change).
      71-paperdoll.png against `screenshots/32-paper-curios/14-paperdoll.png`: the model and the items are the same.
- [x] 4.3 Knockout without Curios and Curios without Paper Curios load and run (each mod works alone). Check: a
      launch of each set and `horizon-ctl screen`.
      80-knockout-alone (CUI, JEA, Knockout) and 81-curios-alone (CUI, Curios): fresh worlds, `screen` "playing"; the
      Curios screen opens.
- [x] 4.4 Stop the test game and server.
      The game, the server and the test home `horizon-work/vlf` are gone.

## 5. Checks and shipping

- [x] 5.1 `make check` of Curios and Paper Curios; `openspec validate --strict vanilla-layer-frame`. Archive order:
      `curios-core` and `layer-frame` first, then this change (its MODIFIED delta needs their `curio-rendering`).
      `make check` of Curios, Paper Curios and Backpacks; `openspec validate --all --strict` (the archive note on
      `curio-rendering` is the known order).
- [ ] 5.2 The main session ships: the Horizon commit into our fork, the native client, the pins of all native mods,
      the dev server. Then on the dev server: swim and walk with Paper Curios items; the items do not jump. Say who
      checked it.
- [ ] 5.3 When Knockout's `whole-entity-copy` is built, its tests show the layers' frame of a neutral copy
      (design.md, D4). The main session adds this rule to that change's design (D1) before its code starts.
