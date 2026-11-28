use crate::layout::{ARMOUR, CURIOS, Layout, MENU_SLOTS, PAD, UNUSED, columns, pages};

#[test]
fn columns_and_pages_of_the_original() {
    assert_eq!((columns(1), columns(8), columns(9), columns(48)), (1, 1, 2, 6));
    assert_eq!((pages(0), pages(48), pages(49)), (1, 1, 2));
}

#[test]
fn eight_slots_make_one_column_left_of_the_inventory() {
    let l = Layout::new(8, 1);
    assert_eq!((l.panel_width(), l.left()), (32.0, 33.0));
    assert_eq!((l.slot(0), l.slot(7)), ([8.0, 8.0], [8.0, 134.0]));
    assert_eq!(l.size(), [209.0, 166.0]);
    assert_eq!(l.armour(3), [41.0, 8.0], "the head at the top");
}

#[test]
fn a_page_button_row_moves_the_slots_down() {
    let l = Layout::new(48, 2);
    assert_eq!(l.columns, 6);
    assert_eq!(l.slot(6), [8.0, 34.0]);
    assert_eq!(l.panel_height(), 7.0 + 8.0 * 18.0 + 8.0 + 7.0);
}

#[test]
fn every_menu_slot_has_a_place() {
    let l = Layout::new(9, 1);
    let slots = l.menu_slots();
    assert_eq!(slots.len(), MENU_SLOTS);
    assert!(slots.iter().all(Option::is_some));
    assert_eq!(slots[CURIOS + 8], Some(l.slot(8)));
    assert_eq!(slots[CURIOS + 9], Some(UNUSED));
    assert_eq!(slots[ARMOUR + 3], Some(l.armour(3)));
    assert_eq!(slots[PAD], Some(UNUSED));
    assert_eq!(
        MENU_SLOTS % 9,
        0,
        "the engine checks a mod menu as a chest of whole rows"
    );
}
