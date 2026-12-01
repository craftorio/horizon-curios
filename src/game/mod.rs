//! The hooks' way to the logic: the registration and the parts of the server and the client.

pub mod clicks;
pub mod client;
pub mod commands;
pub mod cursor;
pub mod data;
pub mod death;
pub mod doll_screen;
pub mod equip;
pub mod events;
pub mod menu;
pub mod modifiers;
pub mod net;
pub mod places;
pub mod render;
pub mod rules;
pub mod screen;
pub mod shown;
pub mod store;
pub mod sync;
pub mod tooltip;

use mod_api::Registrar;

/// The item places, the carrier's handler, the menu type's screen, the channel and the key.
pub fn register(r: &mut dyn Registrar) {
    places::register(r);
    r.menu_part(menu::MENU, screen::CuriosMenu);
    net::register(r);
    sync::register(r);
    client::register(r);
}
