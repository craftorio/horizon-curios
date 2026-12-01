//! The channel `curios:sync` (the original's `SPacketSyncCurios` on `PlayerEvent.StartTracking`): when a client starts
//! to see a player, the server sends it that player's curio inventory and entity id.
//!
//! Why: the attachment `curios:inventory` is synced, but in a test of 2026-11-30 a client did not draw the items of a
//! player who joined later. It did not come back on Horizon `56fa65f86d` (change `sync-on-tracking`); this message is
//! a safety net, as in the original. With it the client knows the player's UUID for the entity id, reads the synced
//! attachment by UUID when there is one (that needs no link to the entity), and uses this copy when there is none.

use crate::inventory::Inventory;
use crate::inventory::nbt::{decode, encode};
use crate::kept::Sent;
use mod_api::{
    IPayloadContext, PayloadCodec, PayloadDecodeError, PayloadId, PayloadReader, PayloadWriter, Registrar, ServerHost,
    Tag,
};
use std::sync::{Mutex, OnceLock};

pub const SYNC: &str = "curios:sync";
/// The most bytes of an inventory in one message.
const MAX_BYTES: usize = 256 * 1024;

/// A player's inventory for a client that starts to see the player.
#[derive(Debug, PartialEq)]
pub struct SyncPacket {
    /// The entity id of the player on the client.
    pub entity: u32,
    /// The player's UUID.
    pub player: u128,
    /// The inventory in its saved form, as network NBT.
    pub nbt: Vec<u8>,
}

impl SyncPacket {
    /// The message for `inventory`; `None` when it cannot be written.
    pub fn new(entity: u32, player: u128, inventory: &Inventory) -> Option<Self> {
        let nbt = Tag::Compound(encode(inventory)).to_network_bytes().ok()?;
        (nbt.len() <= MAX_BYTES).then_some(SyncPacket { entity, player, nbt })
    }

    /// The inventory in the message; `None` when it is not one.
    pub fn inventory(&self) -> Option<Inventory> {
        match Tag::from_network_bytes(&self.nbt, None) {
            Ok((Tag::Compound(c), _)) => Some(decode(&c)),
            _ => None,
        }
    }
}

impl PayloadCodec for SyncPacket {
    fn encode(&self, out: &mut PayloadWriter) {
        out.var_long(self.entity as i64);
        out.bytes(&self.player.to_be_bytes(), 16);
        out.bytes(&self.nbt, MAX_BYTES);
    }
    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        let entity = input.var_long()? as u32;
        let uuid = input.bytes(16)?;
        let player = <[u8; 16]>::try_from(uuid).map(u128::from_be_bytes).unwrap_or(0);
        let nbt = input.bytes(MAX_BYTES)?.to_vec();
        Ok(SyncPacket { entity, player, nbt })
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("curios:sync/1")
    }
}

/// Client: entity id → the player's UUID and the inventory that the server sent when the client started to see them.
static TRACKED: Mutex<Option<Sent<(u128, Inventory)>>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Sent<(u128, Inventory)>) -> R) -> R {
    f(TRACKED
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get_or_insert_with(Sent::default))
}

fn received(packet: SyncPacket, _cx: &mut dyn IPayloadContext) -> Result<(), String> {
    match packet.inventory() {
        Some(inventory) => with(|m| m.insert(packet.entity, (packet.player, inventory))),
        None => return Err("curios: a bad inventory from the server".into()),
    };
    Ok(())
}

static TO_CLIENT: OnceLock<mod_api::ToClient<SyncPacket>> = OnceLock::new();

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1").optional();
    let token = view.play_to_client_typed::<SyncPacket>(PayloadId(SYNC.into()), received);
    let _ = TO_CLIENT.set(token);
}

/// `player_start_tracking`: the client of `tracker` starts to see the player `player` (entity id `entity`), so it
/// gets that player's inventory. Nothing for a player without one, or a client without the mod.
pub fn start_tracking(host: &mut dyn ServerHost, tracker: u128, player: u128, entity: u32) {
    let Some(inventory) = super::store::INVENTORY
        .get_existing(host.attachments(), mod_api::Holder::Player(player))
        .ok()
        .flatten()
    else {
        return;
    };
    let (Some(packet), Some(handle), Some(token)) = (
        SyncPacket::new(entity, player, &inventory),
        host.player(tracker),
        TO_CLIENT.get(),
    ) else {
        return;
    };
    let _ = token.send(host, handle, &packet);
}

/// Client: the UUID and the sent inventory of the player with entity id `entity`.
pub fn tracked(entity: u32) -> Option<(u128, Inventory)> {
    with(|m| m.get(entity))
}

/// Client, each tick: `here` says if an entity is in the level (`Sent::tick`); `None` forgets all (the client left
/// the world).
pub fn tick(here: Option<&dyn Fn(u32) -> bool>) {
    with(|m| match here {
        Some(here) => m.tick(here),
        None => m.clear(),
    });
}
