# Curios: the items of other players reach every client, and a hitch does not hide them

## Why

Two bugs from the in-game test of 2026-12-01 (`vanilla-layer-frame`, task 4.1, notes (a) and (c); screenshots in
`horizon-work/screenshots/44-layer-frame/`):

1. On a dedicated server, a client did not draw the worn items of a player who joined after it. The other clients
   did.
2. The worn items vanish for one frame after a hitch. The client cache (`client::worn_by`) keeps only the players
   that the layer drew since the last client tick. When two client ticks come with no frame between them (a stall
   over 50 ms, a 4K screenshot), the second tick empties the cache, and the next frame draws nothing.

The cause of bug 1 is in Horizon's attachment sync, not in Curios. Curios keeps the inventory in the synced player
attachment `curios:inventory` and reads it on the client with a query of the synced attachments. Horizon sends a
player's synced attachments whole to a client that starts to see the player
(`horizon/crates/horizon-client/src/game/modding/attachment_sync.rs:100-152`, the snapshots that
`hub.rs:336-360` queues at the start of tracking). Two places can lose them:

- The client links the copy of a player to the player's entity only when that entity is already known
  (`attachment_sync.rs:264-301`, `bind_remote_attachment`: `remote.player_entity(uuid)` is `None` before the
  player's `AddEntity`). It does not try again later, so the query never finds that copy.
- In the test of this change the server sent the snapshot and also a Curios message right after the start of
  tracking, and the client had neither of them. In that test the screen of the Mac was locked, so the clients drew
  no frames, and the server stopped the tracking at once (the log has `stops tracking` right after `starts
  tracking`). So that test proves nothing either way.

The original Curios does not trust a generic sync here either: on `PlayerEvent.StartTracking` it sends the tracked
player's curios to the new tracker (`SPacketSyncCurios`, `CuriosCommonEvents.playerStartTracking`,
`horizon-work/sources/curios/src/main/java/top/theillusivec4/curios/common/CuriosCommonEvents.java:314-325`). Horizon's hook `player_start_tracking` says the same: "A mod sends the player what
they need to show it".

## What changes

- A new client-bound channel `curios:sync` (optional, as `curios:s2c`). At `player_start_tracking` of a player, the
  server sends the tracker that player's entity id, UUID and inventory (`src/game/sync.rs`).
- The client keeps these copies by entity id (`kept::Sent`, while the entity is in the level, with a short wait for a
  copy that comes before its entity). For another player it reads the synced attachment by the UUID from the copy
  (a read by UUID does not need the link to the entity), and uses the copy when there is no synced attachment. The
  local player uses its own synced attachment. Other players with no copy are read with the query, as before.
- The client cache keeps a drawn player for `KEEP_TICKS` (20) client ticks after the last frame that drew it, or
  until the entity is gone (`kept::Kept`).
- `docs/horizon-fork.md` of craftorio-launcher: a put-off row for the engine's sync of a player's attachments to a
  new tracker.

## Non-goals

- No Horizon change. The engine fix is put off (the owner's rule: a workaround in the mod first).
- Changes to a worn item while a client sees the player still go by the attachment's own sync (deltas), which work.
  The copy of `curios:sync` is only for the start of tracking.
- Craftorio Backpacks reads its synced back slot the same way, so a backpack can have bug 1 too. That is a separate
  change of Backpacks (its bug 2 is fixed in its own change `layer-cache`).
