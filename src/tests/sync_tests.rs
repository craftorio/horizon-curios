use crate::game::sync::SyncPacket;
use crate::inventory::Inventory;
use crate::slot::{DropRule, SlotType, TAG_VALIDATOR};
use mod_api::{Compound, PayloadCodec, PayloadReader, PayloadWriter, Tag};
use std::collections::BTreeSet;

fn ring() -> SlotType {
    SlotType {
        id: "ring".into(),
        order: 1,
        size: 2,
        use_native_gui: true,
        add_cosmetic: false,
        render_toggle: true,
        icon: "curios:slot/empty_ring_slot".into(),
        drop_rule: DropRule::Default,
        validators: BTreeSet::from([TAG_VALIDATOR.to_owned()]),
    }
}

fn worn_ring() -> Inventory {
    let mut inv = Inventory::default();
    inv.configure(&[&ring()]);
    let item: Compound = [
        ("id".into(), Tag::String("paper_curios:paper_ring".into())),
        ("count".into(), Tag::Int(1)),
    ]
    .into();
    inv.get_mut("ring").unwrap().stacks[1] = Some(item);
    inv
}

#[test]
fn the_message_carries_the_inventory() {
    let inv = worn_ring();
    let packet = SyncPacket::new(42, 0x1234_5678_9abc_def0_1122_3344_5566_7788, &inv).unwrap();
    assert_eq!(packet.inventory(), Some(inv));
}

#[test]
fn the_message_goes_over_the_wire_unchanged() {
    let packet = SyncPacket::new(u32::MAX, u128::MAX - 7, &worn_ring()).unwrap();
    let mut out = PayloadWriter::new(1 << 20);
    packet.encode(&mut out);
    let bytes = out.finish().unwrap();
    let mut input = PayloadReader::new(&bytes);
    let back = SyncPacket::decode(&mut input).unwrap();
    input.finish().unwrap();
    assert_eq!(back, packet);
}

#[test]
fn bad_bytes_are_no_inventory() {
    let packet = SyncPacket {
        entity: 1,
        player: 2,
        nbt: vec![10, 0xff],
    };
    assert_eq!(packet.inventory(), None);
}
