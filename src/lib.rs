//! Curios for Horizon: accessory slots for players, a screen for them, and an API that other mods build on.
//! A port of the Java mod Curios API (LGPL-3.0-or-later; this port is GPL-3.0-only).
//!
//! Without the game, and tested in `tests`: `preset` (the slot types that Curios ships), `slot` (the data files),
//! `inventory` (the slots of an entity and their saved form), `layout` (the screen), `drops` (the death rules). `game` is the hooks' way to
//! them, `api` the functions for other mods. `src/lib.rs`: the hooks only.

pub mod api;
pub mod drops;
pub mod game;
pub mod inventory;
pub mod layout;
pub mod preset;
pub mod slot;
#[cfg(test)]
mod tests;

use game::{clicks, client, data, events, menu, screen, tooltip};
use mod_api::{
    AddServerReloadListenersEvent, ClientHost, ComponentTypesEvent, Flow, Hooks, Host, HostSide, ItemTooltipEvent,
    MenuClickedEvent, MenuClosedEvent, PlayerLoggedOutEvent, PlayerRespawnedEvent, PlayerTickPostEvent, Registrar,
    RegistrationContext, ScreenKeyPressedPreEvent, ScreenMouseButtonPressedPreEvent, ScreenRenderBackgroundEvent,
    ScreenRenderPostEvent, ServerHost, ServerTickEvent,
};

#[derive(Default)]
pub struct Mod;

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _context: &RegistrationContext) {
        game::register(registrar);
    }

    fn component_types(&self, _context: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.push(game::modifiers::COMPONENT.to_owned());
    }

    fn add_server_reload_listeners(&self, _host: &dyn Host, event: &mut AddServerReloadListenersEvent<'_>) {
        data::add_listener(event);
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _event: &mut ServerTickEvent<'_>) {
        menu::tick(host);
    }

    fn player_tick_post(&self, host: HostSide, event: &mut PlayerTickPostEvent) {
        if let HostSide::Server(host) = host {
            events::tick(host, event.player.uuid());
        }
    }

    fn player_respawned(&self, _host: &mut dyn ServerHost, event: &mut PlayerRespawnedEvent<'_>) {
        events::respawned(event.player);
    }

    fn player_logged_out(&self, _host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        events::left(event.player);
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        clicks::clicked(host, event);
    }

    fn menu_closed(&self, _host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        menu::closed(event.uuid, event.window);
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut mod_api::ClientTickPostEvent) {
        client::tick(host);
    }

    fn screen_render_background(&self, host: &dyn ClientHost, event: &mut ScreenRenderBackgroundEvent<'_>) {
        screen::background(host, event.draw, event.screen);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        screen::foreground(host, event.draw, event.screen);
        client::draw_button(event.draw, event.screen);
    }

    fn screen_mouse_button_pressed_pre(
        &self,
        host: &dyn ClientHost,
        event: &mut ScreenMouseButtonPressedPreEvent<'_>,
    ) -> Flow {
        if screen::clicked(host, event.screen, event.button) || client::click_button(host, event.screen, event.button) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn screen_key_pressed_pre(&self, host: &dyn ClientHost, event: &mut ScreenKeyPressedPreEvent<'_>) -> Flow {
        if client::key_in_screen(host, event.screen, event.key) {
            event.cancelled = true;
            return Flow::Cancel;
        }
        Flow::Continue
    }

    fn item_tooltip(&self, host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
        tooltip::add(host, event);
    }
}
