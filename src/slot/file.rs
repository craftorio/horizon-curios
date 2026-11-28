//! The JSON of the data files, as Curios API reads it (`CuriosCodecs`): a slot file
//! (`data/<ns>/curios/slots/<id>.json`) and an entities file (`data/<ns>/curios/entities/<name>.json`).

use serde::Deserialize;

/// What happens to a stack of a slot when its entity dies.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DropRule {
    /// Keep it when `keepInventory` (or `keepCurios`) says so, else drop it.
    #[default]
    Default,
    AlwaysDrop,
    AlwaysKeep,
    /// Remove it, and do not drop it.
    Destroy,
}

impl DropRule {
    /// The name in the data files and in the saved data.
    pub fn name(self) -> &'static str {
        match self {
            DropRule::Default => "default",
            DropRule::AlwaysDrop => "always_drop",
            DropRule::AlwaysKeep => "always_keep",
            DropRule::Destroy => "destroy",
        }
    }

    /// The rule of a name, as `name` gives it.
    pub fn parse(name: &str) -> Option<DropRule> {
        let all = [
            DropRule::Default,
            DropRule::AlwaysDrop,
            DropRule::AlwaysKeep,
            DropRule::Destroy,
        ];
        all.into_iter().find(|r| r.name().eq_ignore_ascii_case(name))
    }
}

/// How a slot file changes the size of its slot type.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Operation {
    /// The largest size of the files wins.
    #[default]
    Set,
    /// The size goes up by `size`.
    Add,
    /// The size goes down by `size`.
    Remove,
}

impl Operation {
    /// The operation of a name, in any case; an unknown name is `set`, as in the original.
    pub fn parse(name: &str) -> Operation {
        match name.to_ascii_lowercase().as_str() {
            "add" => Operation::Add,
            "remove" => Operation::Remove,
            _ => Operation::Set,
        }
    }
}

/// One slot file, or the `slot` of an entities file. A field that is not there is `None`.
#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct SlotEntry {
    /// Only in an entities file: the id of the slot type.
    pub id: Option<String>,
    pub replace: bool,
    pub order: Option<i32>,
    pub size: Option<i32>,
    pub operation: Option<String>,
    pub use_native_gui: Option<bool>,
    pub add_cosmetic: Option<bool>,
    pub render_toggle: Option<bool>,
    pub icon: Option<String>,
    #[serde(deserialize_with = "drop_rule")]
    pub drop_rule: Option<DropRule>,
    pub validators: Option<Vec<String>>,
    /// Entity type ids and `#tags`.
    pub entities: Option<Vec<String>>,
}

fn drop_rule<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<DropRule>, D::Error> {
    let name: Option<String> = Option::deserialize(d)?;
    match name {
        None => Ok(None),
        Some(n) => DropRule::parse(&n)
            .map(Some)
            .ok_or_else(|| serde::de::Error::custom(format!("unknown drop rule {n}"))),
    }
}

/// A slot of an entities file: a slot id, or `{"create": bool, "slot": {...}}`.
#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(untagged)]
pub enum EntitySlot {
    Id(String),
    Full {
        #[serde(default = "yes")]
        create: bool,
        slot: SlotEntry,
    },
}

fn yes() -> bool {
    true
}

impl EntitySlot {
    /// Whether the slot type is made when no slot file made it, and the slot's fields for that case.
    pub fn parts(&self) -> (bool, SlotEntry) {
        match self {
            EntitySlot::Id(id) => (
                true,
                SlotEntry {
                    id: Some(id.clone()),
                    ..SlotEntry::default()
                },
            ),
            EntitySlot::Full { create, slot } => (*create, slot.clone()),
        }
    }
}

/// One entities file.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct EntitiesEntry {
    #[serde(default)]
    pub replace: bool,
    /// Entity type ids and `#tags`.
    pub entities: Vec<String>,
    pub slots: Vec<EntitySlot>,
}
