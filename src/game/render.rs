//! The render layer of Curios (`CuriosLayer`): over each player model, every worn stack with its render switch on is
//! drawn by the renderer that a mod registered for its item (`api::register_renderer`). A stack with no renderer is
//! not drawn, as in the original. Each renderer draws in vanilla's layer frame of the player (`frame`): it lies with
//! a sleeping, swimming or flying body, at the player model's scale.

use super::{client, frame};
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
        draw.push();
        for step in frame_steps(entity) {
            match step {
                frame::Step::Translate(by) => draw.translate(by),
                frame::Step::Rotate(axis, degrees) => draw.rotate_about(axis, degrees, [0.0; 3]),
                frame::Step::Scale(by) => draw.scale(by),
            }
        }
        for worn in worn {
            if let Some(renderer) = api::renderer(&worn.item) {
                draw.push();
                renderer.render(&worn.stack, &worn.context, parts, draw);
                draw.pop();
            }
        }
        draw.pop();
        Ok(())
    }
}

/// The frame steps of `entity`: from its living state, or only the player model's scale without one.
fn frame_steps(entity: &EntityRenderState) -> Vec<frame::Step> {
    let Some(living) = entity.living else {
        return vec![frame::Step::Scale([frame::PLAYER_SCALE; 3])];
    };
    frame::steps(&frame::Body {
        body_rot: living.body_rot,
        x_rot: living.x_rot,
        death_time: living.death_time,
        age: entity.age,
        scale: living.scale,
        upside_down: living.is_upside_down,
        in_water: living.is_in_water,
        stance: frame::stance(living.pose, living.bed_orientation),
    })
}

/// `register_entity_layers`: the layer goes on every player model.
pub fn register_layers(_context: &RegistrationContext, event: &mut RegisterEntityLayersEvent<'_>) {
    for model in event.layers.player_models() {
        let _ = event.layers.add(LayerTarget::Player(model), Arc::new(CuriosLayer));
    }
}
