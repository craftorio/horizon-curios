# Curios for Horizon

Curios (mod id `curios`) is a mod for [Horizon](https://playhorizon.dev) (Minecraft Java Edition 26.3 in Rust, our
fork `craftorio/horizon`). It is a port of the Java mod [Curios API](https://github.com/TheIllusiveC4/Curios) by
TheIllusiveC4, for Craftorio's Horizon server.

**Status: a skeleton.** The plan is the OpenSpec change `openspec/changes/curios-core/`. It waits for the owner's
approval. The next change, `openspec/changes/curios-more/`, adds the rest of the original.

## What it will give

- Accessory slots for players: a ring, a necklace, a belt, a charm, a head slot and more. The slot types, their
  order and their icons are those of Curios API.
- A screen with these slots. A button on the inventory screen and a key open it.
- Accessories on the player model, with a switch to hide them.
- An API for other mods: slot types and slots in data files (the format of Curios API), item tags `curios:<slot>`,
  and Rust functions that other native mods call (equip, find, events, attribute modifiers).

## License and credits

This mod is licensed as a whole under the GNU General Public License, version 3 only (`GPL-3.0-only`, `LICENSE`)
(the owner's decision, 2026-11-29). It is a derivative work of Curios API, which is LGPL-3.0-or-later; the LGPL lets
us convey it under the GPL. Its code follows the original's logic, and it will carry the original's assets.

- Curios API: https://github.com/TheIllusiveC4/Curios, by TheIllusiveC4 (C4) and its contributors.
- `NOTICE.md` names the source commit and every file taken from Curios API.

## Building and testing

`make check`: the line limit (no Rust file longer than 400 lines), the license copies, `cargo fmt --check`,
`cargo clippy --all-targets -- -D warnings` and `cargo test`. See `AGENTS.md`.
