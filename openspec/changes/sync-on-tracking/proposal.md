# Curios: the items of other players reach every client, and a hitch does not hide them

## Why

Two bugs from the in-game test of 2026-12-01 (`vanilla-layer-frame`, task 4.1, notes (a) and (c); screenshots in
`horizon-work/screenshots/44-layer-frame/`):

1. On a dedicated server, a client did not draw the worn items of a player who joined after it. The other clients
   did.
2. The worn items vanish for one frame after a hitch. The client cache (`client::worn_by`) keeps only the players
   that the layer drew since the last client tick. When two client ticks come with no frame between them (a stall
   over 50 ms, a 4K screenshot), the second tick empties the cache, and the next frame draws nothing.

The cause of bug 1 is not found, and the bug did not come back. Curios keeps the inventory in the synced player
attachment `curios:inventory` and reads it on the client with a query of the synced attachments. Horizon sends a
player's synced attachments whole to a client that starts to see the player
(`horizon/crates/horizon-client/src/game/modding/attachment_sync.rs:100-152`, the snapshots that
`hub.rs:336-360` queues at the start of tracking). One place in the client can lose a copy: it links the copy of a
player to the player's entity only when that entity is already known (`attachment_sync.rs:264-301`,
`bind_remote_attachment`: `remote.player_entity(uuid)` is `None` before the player's `AddEntity`), and it does not try
again, so the query never finds that copy. That is a race; it was not seen.

A control run on 2026-12-01 with the code from before this change (Curios `1cd155f`, Backpacks `c6f2aa8`) on Horizon
`56fa65f86d`, three clients on a local dedicated server: a player who joined later, who rejoined four times, who came
back into view range and who came back from the Nether was drawn with all items by the other clients
(`horizon-work/screenshots/45-curios-sync/10-*`, `12-*` to `15-*`). The test of 2026-11-30 was on `3e55f2f929`.

So the message below is a safety net, as in the original: on `PlayerEvent.StartTracking` it sends the tracked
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

## Non-goals

- No Horizon change: no engine bug was shown.
- Changes to a worn item while a client sees the player still go by the attachment's own sync (deltas), which work.
  The copy of `curios:sync` is only for the start of tracking.
- Craftorio Backpacks reads its synced back slot the same way. In the runs above its backpack was always drawn, so it
  gets no such message. Its bug 2 is fixed in its own change `layer-cache`.
