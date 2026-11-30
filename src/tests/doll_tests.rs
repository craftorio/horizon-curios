use crate::doll::{
    self, Column, DOLL_FIRST, MENU_SLOTS, PLACES, STRIP_FIRST, STRIP_SLOTS, Spot, State, UNUSED_FROM, doll_count,
    extra, slot_at, spot_of,
};
use crate::inventory::Inventory;
use crate::slot::{DropRule, SlotType, TAG_VALIDATOR};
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

/// The `order` of a slot file of the original (`data/curios/curios/slots/<id>.json`).
fn order_of(id: &str) -> i32 {
    let path = format!("{}/data/curios/curios/slots/{id}.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(path).unwrap();
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    json["order"].as_i64().unwrap() as i32
}

fn inventory(slots: &[SlotType]) -> Inventory {
    let mut inv = Inventory::default();
    inv.configure(&slots.iter().collect::<Vec<_>>());
    inv
}

/// The default player: the seven slot types of `players.json` with two rings.
fn default_player() -> Inventory {
    let ids = ["head", "necklace", "back", "bracelet", "ring", "belt", "charm"];
    let slots: Vec<SlotType> = ids
        .iter()
        .map(|id| slot(id, order_of(id), if *id == "ring" { 2 } else { 1 }))
        .collect();
    inventory(&slots)
}

/// The slot data: every slot file of the original, shown.
fn table(id: &str) -> Option<(bool, String)> {
    let known = [
        "head", "necklace", "back", "body", "bracelet", "hands", "ring", "belt", "feet", "charm", "curio",
    ];
    known
        .contains(&id)
        .then(|| (true, format!("curios:slot/empty_{id}_slot")))
}

fn states(inv: &Inventory, table: &dyn Fn(&str) -> Option<(bool, String)>) -> Vec<(&'static str, usize, State)> {
    PLACES
        .iter()
        .map(|p| (p.slot, p.index, doll::state(inv, table(p.slot).map(|t| t.0), p)))
        .collect()
}

#[test]
fn eleven_places_in_the_order_of_the_original() {
    assert_eq!(PLACES.len(), 11);
    assert_eq!((DOLL_FIRST, STRIP_FIRST), (4, 15));
    let orders: Vec<i32> = PLACES.iter().map(|p| order_of(p.slot)).collect();
    assert!(orders.windows(2).all(|w| w[0] <= w[1]), "by order: {orders:?}");
    let mut seen = BTreeSet::new();
    assert!(
        PLACES.iter().all(|p| seen.insert((p.slot, p.index))),
        "each (type, index) once"
    );
    let mut cells = BTreeSet::new();
    assert!(
        PLACES.iter().all(|p| cells.insert((p.column == Column::Left, p.row))),
        "each cell once"
    );
    assert_eq!((doll_count("ring"), doll_count("head"), doll_count("curio")), (2, 1, 0));
}

#[test]
fn the_menu_has_whole_rows_and_one_unused_slot() {
    assert_eq!(
        MENU_SLOTS % 9,
        0,
        "the engine checks a mod menu as a chest of whole rows"
    );
    const { assert!(MENU_SLOTS > 4 + 11 + STRIP_SLOTS, "one unused slot for resend") };
    assert_eq!(UNUSED_FROM, 24);
}

#[test]
fn the_default_player_has_body_hands_and_feet_locked() {
    let inv = default_player();
    let locked: Vec<&str> = states(&inv, &table)
        .into_iter()
        .filter(|s| s.2 == State::Locked)
        .map(|s| s.0)
        .collect();
    assert_eq!(locked, ["body", "hands", "feet"]);
    assert!(extra(&inv).is_empty(), "no extra strip");
    let page = doll::page(&inv, 0, &table);
    assert!(page.has_slots());
    assert_eq!((page.pages, page.strip.len()), (1, 0));
    assert_eq!(
        page.doll[3].icon, "curios:slot/empty_body_slot",
        "a locked place has the icon of the data"
    );
    assert!(!page.takes(DOLL_FIRST + 3) && page.takes(DOLL_FIRST) && page.takes(0));
}

#[test]
fn one_ring_slot_locks_the_second_ring_place() {
    let inv = inventory(&[slot("ring", 160, 1)]);
    let s = states(&inv, &table);
    assert_eq!((s[6].2, s[7].2), (State::Open, State::Locked));
    assert_eq!(slot_at(&inv, 0, DOLL_FIRST + 6), Some(("ring".into(), 0)));
    assert_eq!(slot_at(&inv, 0, DOLL_FIRST + 7), None);
}

#[test]
fn hidden_places() {
    let mut hidden = slot("necklace", 60, 1);
    hidden.use_native_gui = false;
    let inv = inventory(&[hidden]);
    let no_charm = |id: &str| if id == "charm" { None } else { table(id) };
    let s = states(&inv, &no_charm);
    assert_eq!(s[1].2, State::Hidden, "use_native_gui false");
    assert_eq!(s[10].2, State::Hidden, "not in the slot data");
    assert_eq!(slot_at(&inv, 0, DOLL_FIRST + 1), None);
}

#[test]
fn a_handler_of_size_0_is_locked() {
    let inv = inventory(&[slot("belt", 180, 0)]);
    assert_eq!(states(&inv, &table)[8].2, State::Locked);
}

#[test]
fn twelve_rings_make_two_strip_pages() {
    let inv = inventory(&[slot("ring", 160, 12)]);
    let list = extra(&inv);
    assert_eq!(list.len(), 10);
    assert_eq!(list[0], ("ring".into(), 2));
    assert_eq!(doll::pages(list.len()), 2);
    assert_eq!(
        spot_of(&inv, "ring", 11),
        Some(Spot::Strip {
            container: STRIP_FIRST,
            page: 1
        })
    );
    assert_eq!(
        spot_of(&inv, "ring", 1),
        Some(Spot::Doll {
            container: DOLL_FIRST + 7
        })
    );
    assert_eq!(slot_at(&inv, 1, STRIP_FIRST), Some(("ring".into(), 11)));
    assert_eq!(slot_at(&inv, 1, STRIP_FIRST + 1), None);
    let page = doll::page(&inv, 1, &table);
    assert_eq!((page.page, page.pages, page.strip.len()), (1, 2, 1));
    assert_eq!(doll::page(&inv, 7, &table).page, 1, "clamped to the last page");
}

#[test]
fn curio_slots_and_the_slot_type_of_another_mod_go_into_the_strip_by_order_and_id() {
    let inv = inventory(&[slot("curio", 10, 3), slot("wing", 10, 1), slot("ring", 160, 2)]);
    let list = extra(&inv);
    let want: Vec<(String, usize)> = vec![
        ("curio".into(), 0),
        ("curio".into(), 1),
        ("curio".into(), 2),
        ("wing".into(), 0),
    ];
    assert_eq!(list, want);
    assert_eq!(
        spot_of(&inv, "wing", 0),
        Some(Spot::Strip {
            container: STRIP_FIRST + 3,
            page: 0
        })
    );
    let page = doll::page(&inv, 0, &table);
    assert_eq!(page.strip[3].icon, "curios:slot/empty_wing_slot");
}

#[test]
fn a_doll_type_with_two_slots_has_index_1_in_the_strip() {
    let inv = inventory(&[slot("belt", 180, 2)]);
    assert_eq!(extra(&inv), vec![("belt".to_owned(), 1)]);
    for c in 0..MENU_SLOTS {
        let at = slot_at(&inv, 0, c);
        if let Some((id, index)) = at {
            let back = match spot_of(&inv, &id, index).unwrap() {
                Spot::Doll { container } | Spot::Strip { container, .. } => container,
            };
            assert_eq!(back, c, "the maps go both ways");
        }
    }
}

#[test]
fn a_player_with_no_slot_has_nothing_to_show() {
    let page = doll::page(&Inventory::default(), 0, &table);
    assert!(!page.has_slots());
    assert!(page.doll.iter().all(|d| d.state == State::Locked));
}
