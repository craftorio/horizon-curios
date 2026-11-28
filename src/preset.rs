//! The slot types that Curios ships in `data/curios/curios/slots/`. Each has an order (the place on the screen,
//! low first) and an icon. All except `curio` accept only items in the item tag `curios:<id>`.
//! A slot type gives an entity no slots by itself: an entities file (`data/<ns>/curios/entities/`) does that.

/// One slot type of the original.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset {
    /// The id, without the namespace: `ring` is the slot type `ring` and the item tag `curios:ring`.
    pub id: &'static str,
    /// The place on the screen. A lower order comes first.
    pub order: i32,
    /// True when only items in the tag `curios:<id>` go into the slot (the validator `curios:tag`).
    pub by_tag: bool,
}

impl Preset {
    /// The icon of an empty slot, as a sprite id: `curios:slot/empty_<id>_slot`.
    pub fn icon(&self) -> String {
        format!("curios:slot/empty_{}_slot", self.id)
    }
}

const fn tagged(id: &'static str, order: i32) -> Preset {
    Preset {
        id,
        order,
        by_tag: true,
    }
}

/// The eleven slot types of Curios 17.0.2, in their order.
pub const PRESETS: [Preset; 11] = [
    Preset {
        id: "curio",
        order: 20,
        by_tag: false,
    },
    tagged("head", 40),
    tagged("necklace", 60),
    tagged("back", 80),
    tagged("body", 100),
    tagged("bracelet", 120),
    tagged("hands", 140),
    tagged("ring", 160),
    tagged("belt", 180),
    tagged("feet", 190),
    tagged("charm", 200),
];

/// The preset with this id, if Curios ships one.
pub fn find(id: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.id == id)
}
