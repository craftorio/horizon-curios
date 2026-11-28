//! The render layer of Curios (`CuriosLayer`): over each player model, every worn stack with its render switch on is
//! drawn by the renderer that a mod registered for its item (`api::register_renderer`). A stack with no renderer is
//! not drawn, as in the original.

use super::client;
use crate::api;
use mod_api::{BlockEntityDrawContext, EntityRenderLayer, EntityRenderState, LayerTarget, PosedParts};
use mod_api::{RegisterEntityLayersEvent, RegistrationContext};
use std::sync::Arc;

struct CuriosLayer;

impl EntityRenderLayer for CuriosLayer {
    fn submit(
        &self,
        entity: &EntityRenderState,
        parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    ) -> Result<(), String> {
        for worn in client::worn_by(entity.id) {
            if let Some(renderer) = api::renderer(&worn.item) {
                draw.push();
                renderer.render(&worn.stack, &worn.context, parts, draw);
                draw.pop();
            }
        }
        Ok(())
    }
}

/// `register_entity_layers`: the layer goes on every player model.
pub fn register_layers(_context: &RegistrationContext, event: &mut RegisterEntityLayersEvent<'_>) {
    for model in event.layers.player_models() {
        let _ = event.layers.add(LayerTarget::Player(model), Arc::new(CuriosLayer));
    }
}
