## 1. Sync at the start of tracking

- [x] 1.1 `src/game/sync.rs`: the channel `curios:sync` (`SyncPacket`: entity id, UUID, the inventory as network NBT),
      sent at `player_start_tracking` of a player. Check: tests of the message (`src/tests/sync_tests.rs`).
- [x] 1.2 The client keeps the copies by entity id (`kept::Sent`) and reads another player by UUID, else the copy,
      else the query. Check: tests of `Sent` (`src/tests/kept_tests.rs`); `make check`.
- [x] 1.3 `../craftorio-launcher/docs/horizon-fork.md`, "Needed, put off": the engine's sync of a player's attachments
      to a new tracker. Check: one row with the date.

## 2. The hitch

- [x] 2.1 `kept::Kept`: the client cache keeps a drawn player for 20 ticks, or until the entity is gone. Check: tests
      of `Kept`.

## 3. In game

- [ ] 3.1 Three clients on a local dedicated server; screenshots in `horizon-work/screenshots/45-curios-sync/`: join
      order (A wears items, B and C join later; then C wears items and B, A see them); view range (go away over the
      view distance and come back); respawn; a change of dimension; a forced stall (`horizon-ctl` stall or a 4K
      screenshot) with no missing frame.
      Not done (2026-12-01): the screen of the Mac was locked all the time (since 09:18). The clients drew no
      frames, `horizon-ctl` got no answer, and the server stopped tracking the new player at once. The build, the
      server and the joins worked (no "Mods are missing"); the server log showed the `curios:sync` message queued
      (`Ok(Queued)`) at the start of tracking.
- [x] 3.2 Stop the test game and server; remove the test home.
