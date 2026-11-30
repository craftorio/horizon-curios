use crate::inventory::nbt::{decode, encode};
use crate::inventory::{Inventory, ModifierOp, SizeModifier, size_with};
use crate::slot::{DropRule, SlotType, TAG_VALIDATOR};
use mod_api::{Compound, Tag};
use std::collections::BTreeSet;

fn slot(id: &str, order: i32, size: u32) -> SlotType {
    SlotType {
        id: id.into(),
        order,
        size,
        use_native_gui: true,
        add_cosmetic: false,
        render_toggle: true,
        icon: format!("curios:slot/empty_{id}_slot"),
        drop_rule: DropRule::Default,
        validators: BTreeSet::from([TAG_VALIDATOR.to_owned()]),
    }
}

fn item(id: &str) -> Compound {
    [("id".into(), Tag::String(id.into())), ("count".into(), Tag::Int(1))].into()
}

fn m(id: &str, amount: f64, op: ModifierOp) -> SizeModifier {
    SizeModifier {
        id: id.into(),
        amount,
        op,
    }
}

#[test]
fn the_size_formula_of_the_original() {
    let mods = [
        m("a", 2.0, ModifierOp::AddValue),
        m("b", 0.5, ModifierOp::AddMultipliedBase),
        m("c", 2.0, ModifierOp::AddMultipliedTotal),
    ];
    // (2 + 2 + 2 × 0.5) × 2 = 10
    assert_eq!(size_with(2, mods.iter()), 10);
    assert_eq!(size_with(1, [m("x", -3.0, ModifierOp::AddValue)].iter()), 0);
    assert_eq!(
        size_with(3, [m("x", 0.5, ModifierOp::AddMultipliedTotal)].iter()),
        1,
        "1.5 goes to 1"
    );
}

#[test]
fn configure_sorts_and_sizes() {
    let (ring, head) = (slot("ring", 160, 2), slot("head", 40, 1));
    let mut inv = Inventory::default();
    assert!(inv.configure(&[&ring, &head]).is_empty());
    let ids: Vec<&str> = inv.handlers.iter().map(|h| h.id.as_str()).collect();
    assert_eq!(ids, ["head", "ring"]);
    assert_eq!(inv.get("ring").map(|h| h.size()), Some(2));
}

#[test]
fn a_slot_that_goes_gives_back_its_items_also_cosmetic_ones() {
    let ring = slot("ring", 160, 2);
    let mut inv = Inventory::default();
    inv.configure(&[&ring]);
    let h = inv.get_mut("ring").unwrap();
    h.stacks[1] = Some(item("a:ring"));
    h.cosmetics[1] = Some(item("a:look"));
    let back = inv
        .set_modifier("ring", m("curios:command", -1.0, ModifierOp::AddValue), true)
        .unwrap();
    assert_eq!(back, vec![item("a:ring"), item("a:look")]);
    assert_eq!(inv.get("ring").unwrap().size(), 1);
    assert_eq!(
        inv.remove_modifier("ring", "curios:command").unwrap(),
        Vec::<Compound>::new()
    );
    assert_eq!(inv.get("ring").unwrap().size(), 2);
}

#[test]
fn a_slot_type_that_goes_gives_back_its_items() {
    let (ring, head) = (slot("ring", 160, 1), slot("head", 40, 1));
    let mut inv = Inventory::default();
    inv.configure(&[&ring, &head]);
    inv.get_mut("ring").unwrap().stacks[0] = Some(item("a:ring"));
    assert_eq!(inv.configure(&[&head]), vec![item("a:ring")]);
    assert!(inv.get("ring").is_none());
}

#[test]
fn a_reload_keeps_stacks_and_modifiers() {
    let mut inv = Inventory::default();
    inv.configure(&[&slot("ring", 160, 1)]);
    inv.set_modifier("ring", m("x", 1.0, ModifierOp::AddValue), true);
    inv.get_mut("ring").unwrap().stacks[0] = Some(item("a:ring"));
    let back = inv.configure(&[&slot("ring", 10, 2)]);
    assert!(back.is_empty());
    let h = inv.get("ring").unwrap();
    assert_eq!((h.size(), h.order), (3, 10));
    assert_eq!(h.stacks[0], Some(item("a:ring")));
}

#[test]
fn the_nbt_form_goes_there_and_back() {
    let mut inv = Inventory::default();
    inv.configure(&[&slot("ring", 160, 2), &slot("head", 40, 1)]);
    inv.set_modifier("ring", m("p", 1.0, ModifierOp::AddValue), true);
    inv.set_modifier("ring", m("t", 1.0, ModifierOp::AddValue), false);
    let h = inv.get_mut("ring").unwrap();
    h.stacks[2] = Some(item("a:ring"));
    h.renders[0] = false;
    h.drop_rule = DropRule::AlwaysKeep;
    inv.entity = 42;
    let back = decode(&encode(&inv));
    let mut expected = inv.clone();
    expected.get_mut("ring").unwrap().transient.clear();
    assert_eq!(back, expected, "all but the transient modifiers");
}

#[test]
fn all_stacks_has_every_stack_also_cosmetic_and_past_the_base_count() {
    let ring = slot("ring", 160, 2);
    let mut inv = Inventory::default();
    inv.configure(&[&ring]);
    let h = inv.get_mut("ring").expect("ring");
    h.resize(22);
    h.stacks[0] = Some(item("a"));
    h.stacks[20] = Some(item("b"));
    h.cosmetics[21] = Some(item("c"));
    let all = inv.all_stacks();
    assert_eq!(all.len(), 3);
    for id in ["a", "b", "c"] {
        assert!(all.contains(&item(id)), "{id}");
    }
}
