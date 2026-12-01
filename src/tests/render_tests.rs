use crate::game::render::in_model_frame;
use mod_api::BlockEntityDrawContext;

/// A draw that records the calls the layer makes. `frame` is what `model_frame` answers.
struct Recording {
    frame: bool,
    calls: Vec<String>,
}

impl Recording {
    fn new(frame: bool) -> Self {
        Self {
            frame,
            calls: Vec::new(),
        }
    }
}

impl BlockEntityDrawContext for Recording {
    fn push(&mut self) {
        self.calls.push("push".into());
    }
    fn pop(&mut self) {
        self.calls.push("pop".into());
    }
    fn translate(&mut self, by: [f32; 3]) {
        self.calls.push(format!("translate {by:?}"));
    }
    fn scale(&mut self, by: [f32; 3]) {
        self.calls.push(format!("scale {by:?}"));
    }
    fn model_frame(&mut self) -> bool {
        self.calls.push("model_frame".into());
        self.frame
    }
}

/// Two renderers, as the layer calls them for two worn stacks.
fn two_renderers(draw: &mut dyn BlockEntityDrawContext) {
    for _ in 0..2 {
        draw.push();
        draw.translate([0.0; 3]);
        draw.pop();
    }
}

fn depth(calls: &[String]) -> i32 {
    calls.iter().fold(0, |d, c| match c.as_str() {
        "push" => d + 1,
        "pop" => d - 1,
        _ => d,
    })
}

#[test]
fn the_frame_is_asked_once_before_the_first_renderer() {
    let mut draw = Recording::new(true);
    in_model_frame(&mut draw, two_renderers);
    let calls = draw.calls;
    assert_eq!(&calls[..3], ["push", "model_frame", "push"]);
    assert_eq!(calls.iter().filter(|c| *c == "model_frame").count(), 1);
    assert!(
        !calls.iter().any(|c| c.starts_with("scale")),
        "Curios adds nothing to Horizon's frame"
    );
    assert_eq!(depth(&calls), 0, "push and pop are balanced");
    assert_eq!(calls.last().map(String::as_str), Some("pop"));
}

#[test]
fn without_horizons_frame_the_renderers_get_the_models_axes() {
    let mut draw = Recording::new(false);
    in_model_frame(&mut draw, two_renderers);
    let calls = draw.calls;
    assert_eq!(
        &calls[..5],
        [
            "push",
            "model_frame",
            "scale [1.0, -1.0, -1.0]",
            "translate [0.0, -1.501, 0.0]",
            "push"
        ]
    );
    assert_eq!(depth(&calls), 0, "push and pop are balanced");
}
