//! The channel from the client to the server, `curios:c2s` (the original's client packets): open the Curios screen,
//! go back to the inventory, turn a page, flip a render switch. Optional, so a client without the mod can join. A
//! message is JSON in one string.

use crate::doll::Page;
use mod_api::{
    ClientHost, IPayloadContext, PayloadBytes, PayloadCodec, PayloadDecodeError, PayloadId, PayloadReader,
    PayloadWriter, Registrar, ServerHost,
};
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

pub const C2S: &str = "curios:c2s";
/// From the server: the page of the Curios screen, sent just before the menu opens (`menu_screen` cannot read the
/// menu's extra data yet).
pub const S2C: &str = "curios:s2c";
const MAX_BYTES: usize = 16 * 1024;

/// A message of a client.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToServer {
    /// Open the Curios screen (`CPacketOpenCurios`).
    Open,
    /// Go back to the inventory screen (`CPacketOpenVanilla`).
    Back,
    /// Close the Curios screen (its key).
    Close,
    /// The next page or the one before (`CPacketPage`).
    Page { next: bool },
    /// Flip the render switch of the curio slot at container slot `slot` (4 to 23) of the open menu
    /// (`CPacketToggleRender`).
    Render { slot: usize },
}

#[derive(Debug, PartialEq)]
pub struct Packet {
    pub json: String,
}

impl PayloadCodec for Packet {
    fn encode(&self, out: &mut PayloadWriter) {
        out.str_within(&self.json, MAX_BYTES);
    }
    fn decode(input: &mut PayloadReader<'_>) -> Result<Self, PayloadDecodeError> {
        Ok(Packet {
            json: input.str_within(MAX_BYTES)?.to_owned(),
        })
    }
    fn schema(_: &mut Vec<std::any::TypeId>) -> u64 {
        mod_api::payload_schema_leaf("curios:packet/1")
    }
}

fn received(packet: Packet, cx: &mut dyn IPayloadContext) -> Result<(), String> {
    let player = cx.player().map_err(|e| format!("{e:?}"))?.uuid();
    let Ok(message) = serde_json::from_str::<ToServer>(&packet.json) else {
        eprintln!("curios: a bad message from a client is dropped");
        return Ok(());
    };
    let host = cx.server_host().map_err(|e| format!("{e:?}"))?;
    super::menu::received(host, player, message);
    Ok(())
}

static TO_CLIENT: OnceLock<mod_api::ToClient<Packet>> = OnceLock::new();

fn from_server(packet: Packet, _cx: &mut dyn IPayloadContext) -> Result<(), String> {
    match serde_json::from_str::<Page>(&packet.json) {
        Ok(page) => super::screen::set_page(page),
        Err(e) => eprintln!("curios: a bad page from the server is dropped: {e}"),
    }
    Ok(())
}

pub fn register(r: &mut dyn Registrar) {
    let mut payloads = r.payload_handlers();
    let mut view = payloads.registrar("1").optional();
    let to_client = view.play_to_client_typed::<Packet>(PayloadId(S2C.into()), from_server);
    let _ = TO_CLIENT.set(to_client);
    let _ = view.play_to_server_typed::<Packet>(PayloadId(C2S.into()), received);
}

/// Sends the page of the Curios screen to `player`. False when it could not go (a client without the mod).
pub fn send_page(host: &mut dyn ServerHost, player: u128, page: &Page) -> bool {
    let (Ok(json), Some(handle), Some(token)) = (serde_json::to_string(page), host.player(player), TO_CLIENT.get())
    else {
        return false;
    };
    token.send(host, handle, &Packet { json }).is_ok()
}

/// Sends a message to the server.
pub fn send(host: &dyn ClientHost, message: &ToServer) {
    let Ok(json) = serde_json::to_string(message) else {
        return;
    };
    match mod_api::encode_payload(&Packet { json }, MAX_BYTES + 64) {
        Ok(bytes) => {
            if let Err(e) = host.queue_payload_to_server(&PayloadId(C2S.into()), PayloadBytes(bytes)) {
                eprintln!("curios: a message to the server was not sent: {e:?}");
            }
        }
        Err(e) => eprintln!("curios: a message to the server was not encoded: {e:?}"),
    }
}
