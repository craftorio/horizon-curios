//! The frame in which a worn item is drawn: vanilla's pose stack of a player's layers, from Horizon's layer frame.
//!
//! Horizon gives a layer only the player's place and body turn: the feet, +y up, +z the way the body faces
//! (`native_entity_layers.rs`, `mob_pose`). Vanilla's layers also get `LivingEntityRenderer.submit`'s bed offset, the
//! entity scale and `setupRotations` (sleep, death, the riptide spin, upside down), `AvatarRenderer.setupRotations`
//! (fall flying, swimming) and `AvatarRenderer.scale` (15/16). [`steps`] gives these as steps of the draw context, so
//! that a sleeping, swimming or flying player's worn items lie with the body. The frame stays Horizon's: +y up and +z
//! to the front, so a renderer still turns it into the model's frame (+y down, the front to -z).
//!
//! Vanilla's frame is `T(feet) · rotY(180 - body) · R`; Horizon's is `T(feet) · rotY(-body)`. So the steps are
//! `rotY(body) · V · rotY(180)`, where `V` is vanilla's part after the feet.
//!
//! What the render state does not have: the swim amount (taken as 1 in the swimming pose, so a player who starts or
//! stops swimming turns at once), the fall flying time (taken as fully flying), the turn of a flying player towards
//! the flight (`flyingYRot`) and the shake of a frozen player.

/// One step of the frame, as the draw context does it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// `translate`, in blocks.
    Translate([f32; 3]),
    /// `rotate_about` the origin: degrees about an axis, counterclockwise seen from its positive end.
    Rotate([f32; 3], f32),
    /// `scale`.
    Scale([f32; 3]),
}

/// The stance of the body, from the render state's pose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stance {
    Standing,
    /// Lying in a bed: its turn (`sleepDirectionToRotation`) and its direction's x and z steps; or lying on no bed.
    Sleeping(Option<(f32, [f32; 2])>),
    Swimming,
    FallFlying,
    SpinAttack,
}

/// What the frame reads of a player's render state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    /// `bodyRot`, degrees.
    pub body_rot: f32,
    /// `xRot`: the head's pitch, degrees.
    pub x_rot: f32,
    /// `deathTime` with the partial tick; 0 while alive.
    pub death_time: f32,
    /// `ageInTicks`.
    pub age: f32,
    /// `scale`: the entity's `minecraft:scale`.
    pub scale: f32,
    pub upside_down: bool,
    pub in_water: bool,
    pub stance: Stance,
}

/// `AvatarRenderer.scale`.
pub const PLAYER_SCALE: f32 = 0.9375;
/// A standing player's eye height (`EntityType.PLAYER`), which `LivingEntityRenderer` reads for the bed offset.
const EYE_HEIGHT: f32 = 1.62;

const X: [f32; 3] = [1.0, 0.0, 0.0];
const Y: [f32; 3] = [0.0, 1.0, 0.0];
const Z: [f32; 3] = [0.0, 0.0, 1.0];

/// The bed's turn and steps for a bed direction (`LivingEntityRenderer.sleepDirectionToRotation`).
pub fn bed(direction: mod_api::Direction) -> Option<(f32, [f32; 2])> {
    use mod_api::Direction as D;
    let angle = match direction {
        D::South => 90.0,
        D::West => 0.0,
        D::North => 270.0,
        D::East => 180.0,
        D::Up | D::Down => return None,
    };
    let [x, _, z] = direction.normal();
    Some((angle, [x as f32, z as f32]))
}

/// The steps from Horizon's layer frame to vanilla's layer frame of `body` (with Horizon's axes).
pub fn steps(body: &Body) -> Vec<Step> {
    let mut out = vec![Step::Rotate(Y, body.body_rot)];
    let sleeping = matches!(body.stance, Stance::Sleeping(_));
    // `LivingEntityRenderer.submit`: a sleeper moves towards the pillow before the scale.
    if let Stance::Sleeping(Some((_, [x, z]))) = body.stance {
        let head = EYE_HEIGHT * body.scale - 0.1;
        out.push(Step::Translate([-x * head, 0.0, -z * head]));
    }
    out.push(Step::Scale([body.scale; 3]));
    // `LivingEntityRenderer.setupRotations`.
    if !sleeping {
        out.push(Step::Rotate(Y, 180.0 - body.body_rot));
    }
    if body.death_time > 0.0 {
        let f = ((body.death_time - 1.0) / 20.0 * 1.6).max(0.0).sqrt().min(1.0);
        out.push(Step::Rotate(Z, f * 90.0));
    } else if body.stance == Stance::SpinAttack {
        out.push(Step::Rotate(X, -90.0 - body.x_rot));
        out.push(Step::Rotate(Y, body.age * -75.0));
    } else if let Stance::Sleeping(bed) = body.stance {
        let turn = bed.map_or(body.body_rot, |(angle, _)| angle);
        out.extend([Step::Rotate(Y, turn), Step::Rotate(Z, 90.0), Step::Rotate(Y, 270.0)]);
    } else if body.upside_down {
        let height = standing_height(body.stance);
        out.push(Step::Translate([0.0, height + 0.1 / body.scale.max(1e-3), 0.0]));
        out.push(Step::Rotate(Z, 180.0));
    }
    // `AvatarRenderer.setupRotations`, after the living entity's.
    match body.stance {
        Stance::FallFlying => out.push(Step::Rotate(X, -90.0 - body.x_rot)),
        Stance::Swimming => {
            let tip = if body.in_water { -90.0 - body.x_rot } else { -90.0 };
            out.push(Step::Rotate(X, tip));
            out.push(Step::Translate([0.0, -1.0, 0.3]));
        }
        _ => {}
    }
    // Back to Horizon's axes (+z to the front), then `AvatarRenderer.scale`.
    out.push(Step::Rotate(Y, 180.0));
    out.push(Step::Scale([PLAYER_SCALE; 3]));
    out
}

/// The height of the player's box in a stance, at scale 1.
fn standing_height(stance: Stance) -> f32 {
    match stance {
        Stance::Standing => 1.8,
        Stance::Sleeping(_) => 0.2,
        Stance::Swimming | Stance::FallFlying | Stance::SpinAttack => 0.6,
    }
}

/// The stance and bed of a render state's pose.
pub fn stance(pose: mod_api::Pose, bed_orientation: Option<mod_api::Direction>) -> Stance {
    match pose {
        mod_api::Pose::Sleeping => Stance::Sleeping(bed_orientation.and_then(bed)),
        mod_api::Pose::Swimming => Stance::Swimming,
        mod_api::Pose::FallFlying => Stance::FallFlying,
        mod_api::Pose::SpinAttack => Stance::SpinAttack,
        _ => Stance::Standing,
    }
}
