//! Slot types: the data of `data/<ns>/curios/slots/` and `data/<ns>/curios/entities/`, merged with the rules of
//! Curios API 17.0.2 (`SlotType.Builder`, `CuriosSlotResources.populateData`). No engine types here.

pub mod file;
pub mod load;

pub use file::{DropRule, EntitiesEntry, EntitySlot, Operation, SlotEntry};
use std::collections::BTreeSet;

/// The validator that takes the items of the tag `curios:<slot>` and `curios:curio`.
pub const TAG_VALIDATOR: &str = "curios:tag";
/// The icon of a slot type with no icon. The original names a file that does not exist; we use the icon of `curio`.
pub const DEFAULT_ICON: &str = "curios:slot/empty_curio_slot";

/// A slot type, as the files made it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotType {
    pub id: String,
    pub order: i32,
    /// The base number of slots, at least 0.
    pub size: u32,
    /// Whether the Curios screen shows the slots.
    pub use_native_gui: bool,
    pub add_cosmetic: bool,
    pub render_toggle: bool,
    pub icon: String,
    pub drop_rule: DropRule,
    pub validators: BTreeSet<String>,
}

/// A slot type while the files are read (`SlotType.Builder`).
#[derive(Clone, Debug, Default)]
pub struct Builder {
    id: String,
    order: Option<i32>,
    size: Option<i32>,
    size_change: i32,
    use_native_gui: Option<bool>,
    add_cosmetic: Option<bool>,
    render_toggle: Option<bool>,
    icon: Option<String>,
    drop_rule: Option<DropRule>,
    validators: Option<BTreeSet<String>>,
}

fn merged(replace: bool, old: Option<bool>, new: Option<bool>, join: fn(bool, bool) -> bool) -> Option<bool> {
    match (new, old) {
        (None, old) => old,
        (Some(n), Some(o)) if !replace => Some(join(o, n)),
        (Some(n), _) => Some(n),
    }
}

impl Builder {
    pub fn new(id: &str) -> Builder {
        Builder {
            id: id.to_owned(),
            ..Builder::default()
        }
    }

    /// Applies one file. `replace` makes it win over the files before it, field by field, as in the original.
    pub fn apply(&mut self, entry: &SlotEntry) {
        let replace = entry.replace;
        if let Some(order) = entry.order {
            self.order = Some(match self.order {
                Some(old) if !replace => old.min(order),
                _ => order,
            });
        }
        let size = entry.size.unwrap_or(1);
        match Operation::parse(entry.operation.as_deref().unwrap_or("set")) {
            Operation::Remove => self.size_change = if replace { -size } else { self.size_change - size },
            Operation::Add => self.size_change = if replace { size } else { self.size_change + size },
            Operation::Set => {
                self.size = Some(match self.size {
                    Some(old) if !replace => old.max(size),
                    _ => size,
                });
                if replace {
                    self.size_change = 0;
                }
            }
        }
        self.use_native_gui = merged(replace, self.use_native_gui, entry.use_native_gui, |a, b| a && b);
        self.render_toggle = merged(replace, self.render_toggle, entry.render_toggle, |a, b| a && b);
        self.add_cosmetic = merged(replace, self.add_cosmetic, entry.add_cosmetic, |a, b| a || b);
        if entry.icon.is_some() {
            self.icon.clone_from(&entry.icon);
        }
        if entry.drop_rule.is_some() {
            self.drop_rule = entry.drop_rule;
        }
        let validators = self.validators.get_or_insert_with(BTreeSet::new);
        match &entry.validators {
            Some(list) => {
                if replace {
                    validators.clear();
                }
                validators.extend(list.iter().cloned());
            }
            None if !replace => {
                validators.insert(TAG_VALIDATOR.to_owned());
            }
            None => {}
        }
    }

    pub fn build(&self) -> SlotType {
        let size = self.size.unwrap_or(1).saturating_add(self.size_change).max(0);
        SlotType {
            id: self.id.clone(),
            order: self.order.unwrap_or(1000),
            size: u32::try_from(size).unwrap_or(0),
            use_native_gui: self.use_native_gui.unwrap_or(true),
            add_cosmetic: self.add_cosmetic.unwrap_or(false),
            render_toggle: self.render_toggle.unwrap_or(true),
            icon: self.icon.clone().unwrap_or_else(|| DEFAULT_ICON.to_owned()),
            drop_rule: self.drop_rule.unwrap_or_default(),
            validators: self
                .validators
                .clone()
                .unwrap_or_else(|| BTreeSet::from([TAG_VALIDATOR.to_owned()])),
        }
    }
}
