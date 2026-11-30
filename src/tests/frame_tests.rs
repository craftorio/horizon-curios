//! The frame of worn items (`game::frame`): where the steps put the points of the body, seen in Horizon's layer frame
//! turned back by the body's turn (the world's axes about the feet).

use crate::game::frame::{self, Body, PLAYER_SCALE, Stance, Step};

/// `p` through `steps`, as the draw context puts a point drawn after them.
fn apply(steps: &[Step], p: [f32; 3]) -> [f32; 3] {
    steps.iter().rev().fold(p, |[x, y, z], step| match *step {
        Step::Translate([a, b, c]) => [x + a, y + b, z + c],
        Step::Scale([a, b, c]) => [x * a, y * b, z * c],
        Step::Rotate(axis, degrees) => {
            let (s, c) = degrees.to_radians().sin_cos();
            match axis {
                [1.0, 0.0, 0.0] => [x, y * c - z * s, y * s + z * c],
                [0.0, 1.0, 0.0] => [x * c + z * s, y, -x * s + z * c],
                [0.0, 0.0, 1.0] => [x * c - y * s, x * s + y * c, z],
                _ => panic!("axis {axis:?}"),
            }
        }
    })
}

/// `p` in the world's axes about the feet: the steps after Horizon's own turn by the body (`rotY(-body)`).
fn world(body: &Body, p: [f32; 3]) -> [f32; 3] {
    let mut steps = vec![Step::Rotate([0.0, 1.0, 0.0], -body.body_rot)];
    steps.extend(frame::steps(body));
    apply(&steps, p)
}

fn near(a: [f32; 3], b: [f32; 3]) -> bool {
    a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-4)
}

fn standing(body_rot: f32) -> Body {
    Body {
        body_rot,
        x_rot: 0.0,
        death_time: 0.0,
        age: 0.0,
        scale: 1.0,
        upside_down: false,
        in_water: false,
        stance: Stance::Standing,
    }
}

/// The body's up (feet to head) in the world's axes, at the model's scale.
fn up(body: &Body) -> [f32; 3] {
    let (feet, head) = (world(body, [0.0; 3]), world(body, [0.0, 1.0, 0.0]));
    [0, 1, 2].map(|i| (head[i] - feet[i]) / PLAYER_SCALE)
}

#[test]
fn a_standing_player_keeps_horizons_frame_at_the_model_scale() {
    for turn in [0.0, 37.0, 180.0, -95.0] {
        let steps = frame::steps(&standing(turn));
        let p = [0.3, 1.2, -0.4];
        assert!(near(apply(&steps, p), p.map(|v| v * PLAYER_SCALE)), "turn {turn}");
    }
    let big = Body {
        scale: 2.0,
        ..standing(10.0)
    };
    assert!(near(
        apply(&frame::steps(&big), [0.0, 1.0, 0.0]),
        [0.0, 2.0 * PLAYER_SCALE, 0.0]
    ));
}

#[test]
fn a_sleeper_lies_with_the_head_to_the_bed_direction() {
    for (direction, head) in [
        (mod_api::Direction::South, [0.0, 0.0, 1.0]),
        (mod_api::Direction::North, [0.0, 0.0, -1.0]),
        (mod_api::Direction::East, [1.0, 0.0, 0.0]),
        (mod_api::Direction::West, [-1.0, 0.0, 0.0]),
    ] {
        let body = Body {
            stance: frame::stance(mod_api::Pose::Sleeping, Some(direction)),
            ..standing(63.0)
        };
        assert!(near(up(&body), head), "{direction:?}: {:?}", up(&body));
        // The feet move 1.52 blocks away from the bed's direction, towards the pillow's other end.
        let feet = world(&body, [0.0; 3]);
        assert!(near(feet, head.map(|v| -v * 1.52)), "{direction:?}: {feet:?}");
    }
}

#[test]
fn a_swimmer_lies_forward_and_follows_the_pitch_in_water() {
    let forward = [0.0, 0.0, 1.0];
    let crawl = Body {
        stance: Stance::Swimming,
        x_rot: 30.0,
        ..standing(0.0)
    };
    // Out of water (a crawl, a Knockout body on the ground), flat whatever the pitch.
    assert!(near(up(&crawl), forward), "{:?}", up(&crawl));
    // In water, the body follows the pitch: looking down 30 degrees tips the head down.
    let swim = Body {
        in_water: true,
        ..crawl
    };
    let (s, c) = 30f32.to_radians().sin_cos();
    assert!(near(up(&swim), [0.0, -s, c]), "{:?}", up(&swim));
    // Turned with the body: a body turned 90 degrees (facing west, -x) swims west.
    let west = Body {
        body_rot: 90.0,
        ..crawl
    };
    assert!(near(up(&west), [-1.0, 0.0, 0.0]), "{:?}", up(&west));
}

#[test]
fn a_flyer_lies_along_the_look_and_a_dead_player_falls_to_the_side() {
    let flying = Body {
        stance: frame::stance(mod_api::Pose::FallFlying, None),
        x_rot: -20.0,
        ..standing(0.0)
    };
    let (s, c) = 20f32.to_radians().sin_cos();
    assert!(near(up(&flying), [0.0, s, c]), "{:?}", up(&flying));
    let dead = Body {
        death_time: 20.0,
        ..standing(0.0)
    };
    let side = up(&dead);
    assert!(side[1].abs() < 1e-4 && (side[0].abs() - 1.0).abs() < 1e-4, "{side:?}");
}

#[test]
fn only_the_named_poses_change_the_stance() {
    assert_eq!(frame::stance(mod_api::Pose::Crouching, None), Stance::Standing);
    assert_eq!(frame::stance(mod_api::Pose::Sleeping, None), Stance::Sleeping(None));
    assert_eq!(frame::bed(mod_api::Direction::Up), None);
}
