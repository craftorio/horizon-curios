//! The saved and synced form of an inventory: `{Curios: [{Identifier, BaseSize, Size, Stacks, Cosmetics, Renders,
//! ActiveStates, Cosmetic, Visible, ToggleRender, DropRule, PermanentModifiers}]}`, the keys of the original, and
//! `Order` and `Icon` for the client. An empty slot is an empty compound. Transient modifiers are not saved.

use super::{Handler, Inventory, ModifierOp, SizeModifier};
use crate::slot::DropRule;
use mod_api::{Compound, Tag};
use std::collections::BTreeMap;

fn s(text: &str) -> Tag {
    Tag::String(text.into())
}

fn get<'a>(c: &'a Compound, key: &str) -> Option<&'a Tag> {
    c.get(&key.into())
}

fn text(c: &Compound, key: &str) -> Option<String> {
    match get(c, key)? {
        Tag::String(v) => Some(v.to_string_lossy()),
        _ => None,
    }
}

fn int(c: &Compound, key: &str) -> Option<i32> {
    match get(c, key)? {
        Tag::Int(v) => Some(*v),
        Tag::Byte(v) => Some(i32::from(*v)),
        Tag::Short(v) => Some(i32::from(*v)),
        _ => None,
    }
}

fn flag(c: &Compound, key: &str, default: bool) -> bool {
    int(c, key).map_or(default, |v| v != 0)
}

fn list<'a>(c: &'a Compound, key: &str) -> &'a [Tag] {
    match get(c, key) {
        Some(Tag::List(v)) => v,
        _ => &[],
    }
}

fn stacks(list: &[Option<Compound>]) -> Tag {
    Tag::List(
        list.iter()
            .map(|s| Tag::Compound(s.clone().unwrap_or_default()))
            .collect(),
    )
}

fn read_stacks(tags: &[Tag], size: usize) -> Vec<Option<Compound>> {
    let mut out: Vec<Option<Compound>> = tags
        .iter()
        .map(|t| match t {
            Tag::Compound(c) if !c.is_empty() => Some(c.clone()),
            _ => None,
        })
        .collect();
    out.resize(size, None);
    out
}

fn flags(list: &[bool]) -> Tag {
    Tag::List(list.iter().map(|b| Tag::Byte(i8::from(*b))).collect())
}

fn read_flags(tags: &[Tag], size: usize) -> Vec<bool> {
    let mut out: Vec<bool> = tags.iter().map(|t| !matches!(t, Tag::Byte(0))).collect();
    out.resize(size, true);
    out
}

fn modifier(m: &SizeModifier) -> Tag {
    let c: Compound = [
        ("id".into(), s(&m.id)),
        ("amount".into(), Tag::Double(m.amount.to_bits())),
        ("operation".into(), s(m.op.name())),
    ]
    .into();
    Tag::Compound(c)
}

fn read_modifier(t: &Tag) -> Option<SizeModifier> {
    let Tag::Compound(c) = t else { return None };
    let amount = match get(c, "amount")? {
        Tag::Double(bits) => f64::from_bits(*bits),
        Tag::Int(v) => f64::from(*v),
        _ => return None,
    };
    Some(SizeModifier {
        id: text(c, "id")?,
        amount,
        op: ModifierOp::parse(&text(c, "operation")?)?,
    })
}

fn handler(h: &Handler) -> Tag {
    let c: Compound = [
        ("Identifier".into(), s(&h.id)),
        ("Order".into(), Tag::Int(h.order)),
        ("Icon".into(), s(&h.icon)),
        ("BaseSize".into(), Tag::Int(h.base_size as i32)),
        ("Size".into(), Tag::Int(h.size() as i32)),
        ("Stacks".into(), stacks(&h.stacks)),
        ("Cosmetics".into(), stacks(&h.cosmetics)),
        ("Renders".into(), flags(&h.renders)),
        ("ActiveStates".into(), flags(&h.active)),
        ("Cosmetic".into(), Tag::Byte(i8::from(h.cosmetic))),
        ("Visible".into(), Tag::Byte(i8::from(h.visible))),
        ("ToggleRender".into(), Tag::Byte(i8::from(h.toggle_render))),
        ("DropRule".into(), s(h.drop_rule.name())),
        (
            "PermanentModifiers".into(),
            Tag::List(h.permanent.values().map(modifier).collect()),
        ),
    ]
    .into();
    Tag::Compound(c)
}

fn read_handler(t: &Tag) -> Option<Handler> {
    let Tag::Compound(c) = t else { return None };
    let size = usize::try_from(int(c, "Size")?).ok()?;
    let permanent: BTreeMap<String, SizeModifier> = list(c, "PermanentModifiers")
        .iter()
        .filter_map(read_modifier)
        .map(|m| (m.id.clone(), m))
        .collect();
    Some(Handler {
        id: text(c, "Identifier")?,
        order: int(c, "Order").unwrap_or(1000),
        icon: text(c, "Icon").unwrap_or_else(|| crate::slot::DEFAULT_ICON.to_owned()),
        base_size: u32::try_from(int(c, "BaseSize").unwrap_or(1)).unwrap_or(0),
        stacks: read_stacks(list(c, "Stacks"), size),
        cosmetics: read_stacks(list(c, "Cosmetics"), size),
        renders: read_flags(list(c, "Renders"), size),
        active: read_flags(list(c, "ActiveStates"), size),
        visible: flag(c, "Visible", true),
        cosmetic: flag(c, "Cosmetic", false),
        toggle_render: flag(c, "ToggleRender", true),
        drop_rule: text(c, "DropRule")
            .and_then(|r| DropRule::parse(&r))
            .unwrap_or_default(),
        permanent,
        transient: BTreeMap::new(),
    })
}

/// The compound of an inventory.
pub fn encode(inventory: &Inventory) -> Compound {
    [
        (
            "Curios".into(),
            Tag::List(inventory.handlers.iter().map(handler).collect()),
        ),
        ("EntityId".into(), Tag::Int(inventory.entity)),
    ]
    .into()
}

/// The inventory of a compound. A handler that cannot be read is left out.
pub fn decode(c: &Compound) -> Inventory {
    Inventory {
        handlers: list(c, "Curios").iter().filter_map(read_handler).collect(),
        entity: int(c, "EntityId").unwrap_or(-1),
    }
}
