# AGENTS.md

Curios (mod id `curios`): a port of the Java mod Curios API (TheIllusiveC4/Curios) for Horizon (Minecraft 26.3 in
Rust, our fork `craftorio/horizon`). Accessory slots for players (a ring, a necklace, a belt, a charm and more), a
screen for them, and an API that other mods build on (a later Artifacts port first).

**Status: in work.** Read `openspec/changes/curios-core/` first (approved, 2026-11-29). `curios-more`
comes after it. Together they cover all of Curios API.

## The plan in short

- A native mod with `side = "both"` (the owner's decision, 2026-11-29). It goes into the server engine and into the
  client that Craftorio builds (craftorio-launcher's `scripts/horizon-native-client.sh`). It gets a line in
  `mods.toml` of `../horizon-server` only when a task says to ship.
- The id is `curios`, the id of the original (the owner's decision, 2026-11-29). So the data files of other mods
  (`data/<ns>/curios/slots/*.json`, `data/<ns>/curios/entities/*.json`) and the item tags `curios:<slot>` work
  without a change.
- It is a library. Other native mods use its root crate through the Cargo alias `curios` (as Knockout uses JEA).
  Shared state lives in the engine (attachments, tags, data components), not in Rust statics.
- It uses CUI (`../horizon-ui`) for the screen and for the button on the inventory screen.
- The mod API is the path `../horizon/crates/horizon-mod-api`, at the commit in `HORIZON_COMMIT`.

## Layout

No Rust file is longer than 400 lines (`scripts/max-lines.sh`, part of `make check`).

- Without the game, tested in `src/tests.rs` (later `src/tests/`): `src/preset.rs` (the slot types that Curios ships). The tasks of
  `curios-core` add the slot data, the inventory model and the rules here.
- `src/game/` (later): the hooks' way to the logic. `src/lib.rs`: the hooks only.
- The files from Curios API: add every one to the table in `NOTICE.md`. `assets/curios/license.txt` and
  `notice.md` are copies of the files at the top, because the native build ships only `src/`, `assets/` and `data/`
  (`scripts/license-copies.sh` checks them).
- The source of the port: `../horizon-work/sources/curios`, branch `26.x`, at the commit in `NOTICE.md`.

## Building and testing

- `make check` with Rust 1.99.1 (the Makefile sets `RUSTUP_TOOLCHAIN`). On a full disk, set `CARGO_INCREMENTAL=0` and
  `CARGO_PROFILE_DEV_DEBUG=0`.
- The client with the mod: craftorio-launcher's `scripts/horizon-native-client.sh <horizon> <work folder>
  <Minecraft folder> ../horizon-ui ../horizon-curios`, in a work folder of our own.
- In game only when the coordinator says that the screen is free.
- Long shell work goes into a script file. Run it with a short `bash <file>`.
- **"Mods are missing" stops a test often.** Check for it after every launch and every join; a script that does
  not check waits forever, and the owner sees the screen.
  - What it is: the world was saved with mods that this build does not load now (a test-only mod, an older or
    patched copy, another mod list). The screen title is "Mods are missing"; `horizon-ctl screen` gives
    `"missing-mods"`, and the list names each mod and the version it was saved with. A join to a server with
    another mod set ends on a disconnect screen instead: a Horizon server lets in only a client with exactly its
    mods.
  - How to see it: `horizon-ctl screen` (or `ui`) after `launch --wait` or a join, and a screenshot.
  - How to fix it, in this order: give the client and the server the same mod set (the same build folder for
    both); or start a fresh world (a new `--world` name or delete the scratch world); or, only for a test-only mod
    that you know of, click "Open Without a Backup". Never open a real world without a backup.
  - In the script: stop with a clear message that names the missing mods, not a silent wait.

## Licenses

- The whole mod is GPL-3.0-only (`LICENSE`) (the owner's decision, 2026-11-29). Curios API is LGPL-3.0-or-later;
  the LGPL lets us convey it under the GPL, version 3 (`NOTICE.md` says how).
- It is a derivative work. We may copy the original's assets and data files and port its logic closely, in Rust.
- Give credit: TheIllusiveC4 (C4) and the contributors of Curios API, in `README.md`, `NOTICE.md` and `credits` of
  `horizon-mod.toml`. Add every file taken from Curios API to the table in `NOTICE.md`.
- `license = "GPL-3.0-only"` in `horizon-mod.toml` and in `Cargo.toml`.

## Rules

- `../horizon` is read only: keep it clean. Do not commit, stash or leave files there. Engine changes are technical
  debt: find a way in the mod first. Do not change the other mod repositories or `../minecraft-bundles`.
- All documentation is in Simplified English (in the spirit of ASD-STE100): `AGENTS.md`, `README.md`, `openspec/`,
  doc comments and comments in code, commit messages. Short sentences, one idea in each. Common words, and one word
  for one thing. Active voice. No idioms.
- Text that players see is in en, ru and uk: `assets/curios/lang/en_us.json`, `ru_ru.json`, `uk_ua.json`.
- No Rust file is longer than 400 lines. The checks before finishing (when there is code): `make check` = the line
  limit, the license copies, `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
- Test in scratch homes (a work folder under `../horizon-work/`), not in the user's game folders and not on the dev
  server, until a task says to ship. Screenshots go to `../horizon-work/screenshots/<NN>-curios/`.
- The server has the authority. The client only draws and predicts. The server checks every click into a slot.
- Commit only when asked. Never add `Co-Authored-By` (or any other AI attribution line) to commit messages.
  `make hooks` once per clone: `commit-msg` rejects such a line.

## Work by OpenSpec

Make changes through [OpenSpec](https://github.com/Fission-AI/OpenSpec) where you can (the owner's rule,
2026-11-27):

- A change of behaviour starts as an OpenSpec change in `openspec/changes/<change-id>/`: `proposal.md` (why, what,
  non-goals), `design.md` when the how needs a decision, `tasks.md`, and the spec deltas (`/opsx:propose`, or
  `openspec change` and the files by hand). Agree the proposal with the owner before the code.
- Do the work by its tasks (`/opsx:apply`), and tick each task when it is done.
- When the change is shipped, archive it (`/opsx:archive`): its spec deltas go into `openspec/specs/`, which says
  what the project does now.
- `openspec validate --strict` before a commit of a change.
- A small fix (a typo, a one-line bug, a version bump) needs no change.
- `openspec/` and `.claude/` (the `/opsx` commands, made by `openspec init --tools claude`) are committed; only
  `.claude/settings.local.json` stays local.

## Agents

`.claude/agents/` has the agents `researcher` (Sonnet), `spec-writer` and `coder` (Opus). They follow
`../craftorio-launcher/docs/agent-rules.md`; craftorio-launcher's `scripts/agents-sync.sh` keeps them the same everywhere.
