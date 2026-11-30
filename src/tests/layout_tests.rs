use crate::doll::{ARMOUR_SLOTS, MENU_SLOTS, PLACES, STRIP_FIRST, STRIP_SLOTS, UNUSED_FROM};
use crate::layout::{INVENTORY_PART, Kind, Layout, MODEL, PITCH, UNUSED, inside};

fn layout(kind: Kind, strip: bool) -> Layout {
    Layout {
        kind,
        strip,
        pages: strip,
    }
}

const ALL: [(Kind, bool); 4] = [
    (Kind::Tall, false),
    (Kind::Tall, true),
    (Kind::Side, false),
    (Kind::Side, true),
];

/// Every slot that shows: the menu's slots, the inventory and the hotbar.
fn slots(l: &Layout) -> Vec<[f32; 2]> {
    let mut out: Vec<[f32; 2]> = l
        .menu_slots(&|_| true)
        .into_iter()
        .flatten()
        .filter(|s| *s != UNUSED)
        .collect();
    let [x, y] = l.inventory();
    for r in 0..3 {
        for c in 0..9 {
            out.push([x + PITCH * c as f32, y + PITCH * r as f32]);
        }
    }
    out.extend((0..9).map(|c| [x + PITCH * c as f32, y + 58.0]));
    out
}

#[test]
fn the_sizes_of_both_layouts() {
    assert_eq!(layout(Kind::Tall, false).size(), [176.0, 214.0]);
    assert_eq!(layout(Kind::Tall, true).size(), [176.0, 248.0]);
    assert_eq!(layout(Kind::Side, false).size(), [356.0, 124.0]);
    assert_eq!(layout(Kind::Side, true).size(), [356.0, 158.0]);
}

#[test]
fn the_choice_by_the_window() {
    let at_scale_4 = Layout::choose(true, true, Some([480.0, 270.0]));
    assert_eq!((at_scale_4.kind, at_scale_4.strip), (Kind::Tall, true));
    assert_eq!(Layout::choose(true, true, Some([426.0, 240.0])).kind, Kind::Side);
    assert_eq!(Layout::choose(false, false, Some([426.0, 240.0])).kind, Kind::Tall);
    assert_eq!(Layout::choose(true, false, None).kind, Kind::Tall, "no size known yet");
}

#[test]
fn every_slot_is_inside_the_size_and_no_two_overlap() {
    for (kind, strip) in ALL {
        let l = layout(kind, strip);
        let [w, h] = l.size();
        let list = slots(&l);
        for s in &list {
            assert!(
                s[0] >= 1.0 && s[1] >= 1.0 && s[0] + 17.0 <= w && s[1] + 17.0 <= h,
                "{kind:?} {strip}: {s:?}"
            );
        }
        for (i, a) in list.iter().enumerate() {
            for b in &list[i + 1..] {
                let apart = (a[0] - b[0]).abs() >= PITCH || (a[1] - b[1]).abs() >= PITCH;
                assert!(apart, "{kind:?} {strip}: {a:?} and {b:?} overlap");
            }
        }
    }
}

#[test]
fn the_model_box_is_clear_of_the_slots() {
    let l = layout(Kind::Tall, true);
    for s in l.menu_slots(&|_| true).into_iter().flatten() {
        let frame = [s[0] - 1.0, s[1] - 1.0, 18.0, 18.0];
        let clear = frame[0] + frame[2] <= MODEL[0]
            || frame[0] >= MODEL[2]
            || frame[1] + frame[3] <= MODEL[1]
            || frame[1] >= MODEL[3];
        assert!(clear, "{s:?}");
    }
}

#[test]
fn the_strip_and_the_hidden_places_go_out_of_the_window() {
    let l = layout(Kind::Tall, false);
    let slots = l.menu_slots(&|c| c != 5);
    assert_eq!(slots.len(), MENU_SLOTS);
    assert!(slots.iter().all(Option::is_some));
    assert_eq!(slots[5], Some(UNUSED), "a hidden place");
    assert_eq!(slots[4], Some(l.place(0)));
    assert!(slots[STRIP_FIRST..].iter().all(|s| *s == Some(UNUSED)), "no strip");
    assert!(
        slots[..ARMOUR_SLOTS].iter().all(|s| *s != Some(UNUSED)),
        "the armour always shows"
    );
    let with = layout(Kind::Tall, true).menu_slots(&|_| true);
    assert_eq!(with[STRIP_FIRST + 8], Some([8.0 + 8.0 * PITCH, 132.0]));
    assert!(with[UNUSED_FROM..].iter().all(|s| *s == Some(UNUSED)));
    assert_eq!(PLACES.len() + STRIP_SLOTS + ARMOUR_SLOTS, UNUSED_FROM);
}

#[test]
fn the_inventory_part_and_the_buttons() {
    let tall = layout(Kind::Tall, true);
    assert_eq!(tall.inventory(), [8.0, 152.0 + 15.0]);
    assert_eq!(tall.inventory_part()[1] + INVENTORY_PART, tall.size()[1]);
    let side = layout(Kind::Side, true);
    assert_eq!(side.inventory(), [188.0, 22.0]);
    for l in [tall, side] {
        let back = l.back_button();
        let [ix, _] = l.inventory();
        assert_eq!(
            back,
            [MODEL[0] + 2.0, MODEL[1] + 2.0, 10.0, 10.0],
            "in the model box's corner"
        );
        assert!(
            l.inventory()[0] == ix && back[0] + back[2] < MODEL[2],
            "inside the model box"
        );
        for b in l.page_buttons() {
            assert!(b[1] + b[3] < l.strip_slot(0)[1] - 1.0, "above the strip");
            assert!(b[0] > l.strip_label()[0] + 60.0, "clear of the label");
        }
    }
    assert!(inside([0.0, 0.0, 10.0, 10.0], [9.0, 0.0]) && !inside([0.0, 0.0, 10.0, 10.0], [10.0, 0.0]));
}
