use crate::game::modifiers::{Entry, entries};
use crate::inventory::ModifierOp;
use mod_api::{Compound, Tag};

fn s(v: &str) -> Tag {
    Tag::String(v.into())
}

fn entry(kind: &str, slot: Tag) -> Tag {
    let c: Compound = [
        ("type".into(), s(kind)),
        ("id".into(), s("curios:test")),
        ("amount".into(), Tag::Double(4.0f64.to_bits())),
        ("operation".into(), s("add_value")),
        ("slot".into(), slot),
    ]
    .into();
    Tag::Compound(c)
}

#[test]
fn the_component_of_the_original_docs_is_read() {
    let value: Compound = [(
        "modifiers".into(),
        Tag::List(vec![
            entry("minecraft:max_health", s("ring")),
            entry("curios:ring", Tag::List(vec![s("ring"), s("necklace")])),
        ]),
    )]
    .into();
    let list = entries(&Tag::Compound(value));
    assert_eq!(
        list[0],
        Entry {
            kind: "minecraft:max_health".into(),
            id: "curios:test".into(),
            amount: 4.0,
            op: ModifierOp::AddValue,
            slots: vec!["ring".into()],
        }
    );
    assert_eq!(list[1].kind, "curios:ring");
    assert_eq!(list[1].slots, vec!["ring".to_owned(), "necklace".to_owned()]);
}

#[test]
fn an_entry_without_an_operation_is_left_out() {
    let mut bad = entry("minecraft:armor", s("ring"));
    if let Tag::Compound(c) = &mut bad {
        c.remove(&"operation".into());
    }
    assert!(entries(&Tag::List(vec![bad])).is_empty());
}
