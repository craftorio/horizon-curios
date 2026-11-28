//! The data component `curios:attribute_modifiers` (`CurioAttributeModifiers`): while a stack is in an active slot
//! that an entry's slot predicate matches, the player has the entry's attribute modifier, with the id
//! `<id>/<slot>/<index>`. An entry whose type is `curios:<slot>` changes the count of that slot type instead
//! (`SlotAttribute`). The engine applies item modifiers only for vanilla slots, so the mod adds them itself, as
//! transient modifiers (spike result in design D7).

use super::store;
use crate::api::SlotContext;
use crate::inventory::ModifierOp;
use mod_api::{
    AttributeModifier, AttributeOperation, Identifier, ItemStack, LivingRef, ModifierLifetime, ServerHost, Tag,
};

/// The component's id.
pub const COMPONENT: &str = "curios:attribute_modifiers";

/// One entry of the component.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    /// An attribute id, or `curios:<slot>` for a slot count.
    pub kind: String,
    pub id: String,
    pub amount: f64,
    pub op: ModifierOp,
    /// The slot types the entry is for; empty is every slot type.
    pub slots: Vec<String>,
}

fn text(t: &Tag) -> Option<String> {
    match t {
        Tag::String(s) => Some(s.to_string_lossy()),
        _ => None,
    }
}

fn number(t: &Tag) -> Option<f64> {
    Some(match t {
        Tag::Double(b) => f64::from_bits(*b),
        Tag::Float(b) => f64::from(f32::from_bits(*b)),
        Tag::Int(v) => f64::from(*v),
        Tag::Long(v) => *v as f64,
        Tag::Short(v) => f64::from(*v),
        Tag::Byte(v) => f64::from(*v),
        _ => return None,
    })
}

/// The `slot` of an entry: an id, a list of ids, or `{"id": ...}` (the other fields of a slot type predicate are
/// not read yet). Several ids match any of them (the original matches them all, a bug).
fn slots(t: Option<&Tag>) -> Vec<String> {
    match t {
        None => Vec::new(),
        Some(Tag::String(s)) => vec![s.to_string_lossy()],
        Some(Tag::List(list)) => list.iter().filter_map(text).collect(),
        Some(Tag::Compound(c)) => slots(c.get(&"id".into())),
        Some(_) => Vec::new(),
    }
}

/// The entries of a component value: `{modifiers: [...], show_in_tooltip}` or a list.
pub fn entries(value: &Tag) -> Vec<Entry> {
    let list = match value {
        Tag::List(l) => l,
        Tag::Compound(c) => match c.get(&"modifiers".into()) {
            Some(Tag::List(l)) => l,
            _ => return Vec::new(),
        },
        _ => return Vec::new(),
    };
    list.iter()
        .filter_map(|e| {
            let Tag::Compound(c) = e else { return None };
            let get = |k: &str| c.get(&k.into());
            Some(Entry {
                kind: text(get("type")?)?,
                id: text(get("id")?)?,
                amount: number(get("amount")?)?,
                op: ModifierOp::parse(&text(get("operation")?)?)?,
                slots: slots(get("slot")),
            })
        })
        .collect()
}

/// The entries of a stack that hold for slot type `slot`.
pub fn of_stack(stack: &ItemStack, slot: &str) -> Vec<Entry> {
    let Some(value) = stack.components().and_then(|c| c.as_nbt().get(&COMPONENT.into())) else {
        return Vec::new();
    };
    entries(value)
        .into_iter()
        .filter(|e| e.slots.is_empty() || e.slots.iter().any(|s| s == slot))
        .collect()
}

fn operation(op: ModifierOp) -> AttributeOperation {
    match op {
        ModifierOp::AddValue => AttributeOperation::AddValue,
        ModifierOp::AddMultipliedBase => AttributeOperation::AddMultipliedBase,
        ModifierOp::AddMultipliedTotal => AttributeOperation::AddMultipliedTotal,
    }
}

/// The id of an entry's modifier in a slot: `<id>/<slot>/<index>`.
fn modifier_id(entry: &Entry, context: &SlotContext) -> Option<Identifier> {
    Identifier::parse(&format!("{}/{}/{}", entry.id, context.slot, context.index)).ok()
}

/// The stack came into a slot: its modifiers go on the player.
pub fn apply(host: &mut dyn ServerHost, context: &SlotContext, stack: &ItemStack) {
    let Some(player) = host.player(context.player) else {
        return;
    };
    let living = LivingRef::new(player.entity());
    let mut back = Vec::new();
    for entry in of_stack(stack, &context.slot) {
        let Some(id) = modifier_id(&entry, context) else {
            continue;
        };
        if let Some(slot) = entry.kind.strip_prefix("curios:") {
            let m = crate::inventory::SizeModifier {
                id: id.to_string(),
                amount: entry.amount,
                op: entry.op,
            };
            back.extend(
                store::change(host, context.player, |inv| inv.set_modifier(slot, m, false)).unwrap_or_default(),
            );
            continue;
        }
        let modifier = AttributeModifier::new(id, entry.amount, operation(entry.op));
        living.replace_attribute_modifier(host, &entry.kind, modifier, ModifierLifetime::Transient);
    }
    store::give_back(host, context.player, back);
}

/// The stack left a slot: its modifiers go.
pub fn remove(host: &mut dyn ServerHost, context: &SlotContext, stack: &ItemStack) {
    let Some(player) = host.player(context.player) else {
        return;
    };
    let living = LivingRef::new(player.entity());
    let mut back = Vec::new();
    for entry in of_stack(stack, &context.slot) {
        let Some(id) = modifier_id(&entry, context) else {
            continue;
        };
        if let Some(slot) = entry.kind.strip_prefix("curios:") {
            let id = id.to_string();
            back.extend(store::change(host, context.player, |inv| inv.remove_modifier(slot, &id)).unwrap_or_default());
            continue;
        }
        living.remove_attribute_modifier(host, &entry.kind, &id);
    }
    store::give_back(host, context.player, back);
}
