//! Curios for Horizon: accessory slots for players, a screen for them, and an API that other mods build on.
//! A port of the Java mod Curios API (LGPL-3.0-or-later; this port is GPL-3.0-only).
//!
//! Without the game, and tested in `tests`: `preset` (the slot types that Curios ships), `slot` (the data files),
//! `inventory` (the slots of an entity and their saved form), `doll` (the places of the screen and what the client
//! gets), `layout` (the screen), `drops` (the death rules), `kept` (the players the layer drew lately). `game` is the
//! hooks' way to them, `api` the functions for other mods. `src/lib.rs`: the hooks only.

pub mod api;
pub mod doll;
pub mod drops;
pub mod game;
pub mod inventory;
pub mod kept;
pub mod layout;
pub mod preset;
pub mod slot;
#[cfg(test)]
mod tests;
pub mod valid;

use game::{clicks, client, data, death, doll_screen, events, menu, screen, tooltip};
use mod_api::{
    AddServerReloadListenersEvent, ClientHost, ComponentTypesEvent, Config, ConfigKind, ConfigLoadingEvent,
    ConfigReloadingEvent, Flow, Hooks, Host, HostSide, ItemTooltipEvent, LivingDropsEvent, MenuClickedEvent,
    MenuClosedEvent, PlayerLoggedOutEvent, PlayerRespawnedEvent, PlayerStartTrackingEvent, PlayerTickPostEvent,
    RegisterCommandsEvent, RegisterConfigsEvent, RegisterEntityLayersEvent, Registrar, RegistrationContext,
    RenderGuiPostEvent, RightClickItemEvent, RunModCommandEvent, ScreenKeyPressedPreEvent,
    ScreenMouseButtonPressedPreEvent, ScreenRenderBackgroundEvent, ScreenRenderPostEvent, ServerHost, ServerTickEvent,
    ServerTickPhase,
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

    fn register_configs(&self, _host: HostSide, event: &mut RegisterConfigsEvent<'_>) {
        event
            .configs
            .push(Config::new("curios", ConfigKind::Server, drops::DEFAULT_CONFIG).file(death::CONFIG_FILE));
    }

    fn config_loading(&self, _host: HostSide, event: &mut ConfigLoadingEvent<'_>) {
        death::take_config(event.config);
    }

    fn config_reloading(&self, _host: HostSide, event: &mut ConfigReloadingEvent<'_>) {
        death::take_config(event.config);
    }

    fn register_entity_layers(&self, context: &RegistrationContext, event: &mut RegisterEntityLayersEvent<'_>) {
        game::render::register_layers(context, event);
    }

    fn right_click_item(&self, host: HostSide, event: &mut RightClickItemEvent<'_>) -> Flow {
        game::equip::right_click(host, event)
    }

    fn register_commands(&self, _host: &mut dyn ServerHost, event: &mut RegisterCommandsEvent<'_>) {
        event.commands.extend(game::commands::usages());
    }

    fn run_mod_command(&self, host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
        game::commands::run(host, event)
    }

    /// Before Knockout's listener (priority 0), so that the dropped curios go into the body.
    #[listener(priority = 100)]
    fn living_drops(&self, host: &mut dyn ServerHost, event: &mut LivingDropsEvent<'_>) -> Flow {
        death::drops(host, event);
        Flow::Continue
    }

    fn add_server_reload_listeners(&self, _host: &dyn Host, event: &mut AddServerReloadListenersEvent<'_>) {
        data::add_listener(event);
    }

    /// Horizon calls this hook twice a tick, at its start and at its end (NeoForge's `Pre` and `Post`): the work
    /// runs once, at the end, so tick counts are real ticks.
    fn server_tick(&self, host: &mut dyn ServerHost, event: &mut ServerTickEvent<'_>) {
        if !matches!(event.phase, ServerTickPhase::ServerTickEnd { .. }) {
            return;
        }
        death::clear_record();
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

    fn player_start_tracking(&self, host: &mut dyn ServerHost, event: &mut PlayerStartTrackingEvent<'_>) {
        if event.kind == "minecraft:player" {
            game::sync::start_tracking(host, event.player, event.uuid, event.entity);
        }
    }

    fn player_logged_out(&self, host: &mut dyn ServerHost, event: &mut PlayerLoggedOutEvent<'_>) {
        game::cursor::give_back(host, event.player);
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
        doll_screen::background(host, event.draw, event.screen);
    }

    fn screen_render_post(&self, host: &dyn ClientHost, event: &mut ScreenRenderPostEvent<'_>) {
        doll_screen::foreground(host, event.draw, event.screen);
        client::draw_button(event.draw, event.screen);
    }

    /// The window's GUI size, for the layout of the Curios screen.
    fn render_gui_post(&self, _host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
        screen::note_gui(event.draw.size());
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
