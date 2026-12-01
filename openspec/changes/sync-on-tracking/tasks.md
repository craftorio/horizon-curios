## 1. Sync at the start of tracking

- [x] 1.1 `src/game/sync.rs`: the channel `curios:sync` (`SyncPacket`: entity id, UUID, the inventory as network NBT),
      sent at `player_start_tracking` of a player. Check: tests of the message (`src/tests/sync_tests.rs`).
- [x] 1.2 The client keeps the copies by entity id (`kept::Sent`) and reads another player by UUID, else the copy,
      else the query. Check: tests of `Sent` (`src/tests/kept_tests.rs`); `make check`.
- [x] 1.3 No row in `../craftorio-launcher/docs/horizon-fork.md`: the control run (3.1) showed no engine bug.

## 2. The hitch

- [x] 2.1 `kept::Kept`: the client cache keeps a drawn player for 20 ticks, or until the entity is gone. Check: tests
      of `Kept`.

## 3. In game

- [x] 3.1 Three clients on a local dedicated server; screenshots in `horizon-work/screenshots/45-curios-sync/`: join
      order (A wears items, B and C join later; then C wears items and B, A see them); view range (go away over the
      view distance and come back); respawn; a change of dimension; a forced stall with no missing frame.
      Done 2026-12-01 on Horizon `56fa65f86d` (the mods' pins rewritten only in a copy of the build script), with
      Paper Curios, Storage Core and Backpacks; Host wore a hat, a necklace, a belt and a backpack, Third a hat, a
      cape and shoes. With this change: 01-02 (a player who joined later sees the others, and the others see him), 03
      (Host sees Third), 04 (back into view range), 05 (after a respawn), 06 (back from the Nether); the log showed a
      `curios:sync` message at each start of tracking. Stall: the client stopped for 0.4 s (SIGSTOP, SIGCONT), then
      the next frame taken: with this change 30 of 30 frames have every item and the backpack (07-*, 17-*); before
      it (control build) 1 of 24 frames had none (11-before-fix-stall-8). Control build for bug 1: not seen (10, 12 to
      15). "Mods are missing" never showed.
      Also checked: a kill -9 of a client in game, a SIGTERM and a server restart keep the vanilla inventory and the
      curios (08, 09). The loss seen earlier came only with clients that never drew a frame (a locked screen).
- [x] 3.2 Stop the test game and server; remove the test home.
