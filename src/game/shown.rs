//! The shown set of a non-player entity: the entity attachment `curios:shown` (saved with the entity, synced to the
//! players who see it, not copied on death). It only draws: the render layer shows its stacks with the rules of a
//! player's worn stacks. No tick, no modifiers, no drops, no slots. Another mod sets it (`api::show_on`); Knockout
//! shows the curios of a dead player on the body.
//!
//! The saved form: `{Worn: [{Slot, Index, Cosmetic, Shown, Stack}]}`.

use mod_api::{AttachmentCodec, AttachmentType, Compound, Tag};

/// One stack of a shown set: where it would be worn, its render switch, and the stack's saved compound.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Row {
    pub slot: String,
    pub index: usize,
    pub cosmetic: bool,
    pub shown: bool,
    pub stack: Compound,
}

/// The shown set of an entity.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Shown {
    pub rows: Vec<Row>,
}

pub static SHOWN: AttachmentType<Shown> = AttachmentType {
    namespace: "curios",
    name: "shown",
    default: Shown::default,
    codec: Some(AttachmentCodec {
        encode: |shown| Ok(encode(shown)),
        decode: |data: &Compound| Ok(decode(data)),
    }),
    copy_on_death: false,
    sync: true,
};

/// The saved form of `shown`.
pub fn encode(shown: &Shown) -> Compound {
    let rows = shown
        .rows
        .iter()
        .map(|r| {
            let c: Compound = [
                ("Slot".into(), Tag::String(r.slot.as_str().into())),
                ("Index".into(), Tag::Int(r.index as i32)),
                ("Cosmetic".into(), Tag::Byte(i8::from(r.cosmetic))),
                ("Shown".into(), Tag::Byte(i8::from(r.shown))),
                ("Stack".into(), Tag::Compound(r.stack.clone())),
            ]
            .into_iter()
            .collect();
            Tag::Compound(c)
        })
        .collect();
    [("Worn".into(), Tag::List(rows))].into_iter().collect()
}

/// The shown set of a saved form. A row without a slot or a stack is left out.
pub fn decode(data: &Compound) -> Shown {
    let Some(Tag::List(list)) = data.get(&"Worn".into()) else {
        return Shown::default();
    };
    let rows = list
        .iter()
        .filter_map(|tag| {
            let Tag::Compound(c) = tag else { return None };
            let slot = match c.get(&"Slot".into())? {
                Tag::String(s) => s.to_string_lossy(),
                _ => return None,
            };
            let stack = match c.get(&"Stack".into())? {
                Tag::Compound(s) if !s.is_empty() => s.clone(),
                _ => return None,
            };
            let int = |key: &str| match c.get(&key.into()) {
                Some(Tag::Int(v)) => *v,
                Some(Tag::Byte(v)) => i32::from(*v),
                _ => 0,
            };
            Some(Row {
                slot,
                index: usize::try_from(int("Index")).unwrap_or(0),
                cosmetic: int("Cosmetic") != 0,
                shown: c.get(&"Shown".into()).is_none() || int("Shown") != 0,
                stack,
            })
        })
        .collect();
    Shown { rows }
}

/// The rows the layer draws: those with the render switch on, and of a slot with a cosmetic stack only the cosmetic
/// one (as a player's slots are drawn).
pub fn drawn(shown: &Shown) -> Vec<&Row> {
    let has_cosmetic = |r: &Row| {
        shown
            .rows
            .iter()
            .any(|o| o.cosmetic && o.slot == r.slot && o.index == r.index)
    };
    shown
        .rows
        .iter()
        .filter(|r| r.shown && (r.cosmetic || !has_cosmetic(r)))
        .collect()
}
