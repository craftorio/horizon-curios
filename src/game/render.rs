//! The render layer of Curios (`CuriosLayer`): over each player model and each living entity, every worn or shown
//! stack with its render switch on is drawn by the renderer that a mod registered for its item
//! (`api::register_renderer`). A stack with no renderer is not drawn, as in the original. Each renderer draws in vanilla's model frame of the player, which Horizon gives
//! (`draw.model_frame()`): the pose stack that the original's `CuriosLayer` hands on. It lies with a sleeping,
//! swimming or flying body, eased as the model is, at the model's scale. Curios adds nothing to it.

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
        let worn = client::worn_by(entity.id);
        if worn.is_empty() {
            return Ok(());
        }
        in_model_frame(draw, |draw| {
            for worn in worn {
                if let Some(renderer) = api::renderer(&worn.item) {
                    draw.push();
                    renderer.render(&worn.stack, &worn.context, parts, draw);
                    draw.pop();
                }
            }
        });
        Ok(())
    }
}

/// Runs `render` with `draw` in the model's frame and comes back to the pose before. The frame is Horizon's
/// (`model_frame`); a draw without it (not possible in a layer, but the API allows it) gets the model's axes at the
/// feet, so a renderer always draws with +y down and the front towards -z.
pub fn in_model_frame(draw: &mut dyn BlockEntityDrawContext, render: impl FnOnce(&mut dyn BlockEntityDrawContext)) {
    draw.push();
    if !draw.model_frame() {
        draw.scale([1.0, -1.0, -1.0]);
        draw.translate([0.0, -1.501, 0.0]);
    }
    render(draw);
    draw.pop();
}

/// `register_entity_layers`: the layer goes on every player model and on every living entity type, as in the
/// original (`CuriosClientMod`): a player's worn stacks, and the shown set of another entity (`super::shown`). An
/// entity with nothing to draw costs one lookup a frame. Horizon refuses the types that do not draw as mobs: those
/// are skipped.
pub fn register_layers(_context: &RegistrationContext, event: &mut RegisterEntityLayersEvent<'_>) {
    let layer: Arc<CuriosLayer> = Arc::new(CuriosLayer);
    for model in event.layers.player_models() {
        let _ = event.layers.add(LayerTarget::Player(model), layer.clone());
    }
    for kind in event.layers.entity_types() {
        if kind != "minecraft:player" && event.layers.is_living(&kind) {
            let _ = event.layers.add(LayerTarget::Entity(kind), layer.clone());
        }
    }
}
