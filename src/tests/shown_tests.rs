use crate::game::shown::{Row, Shown, decode, drawn, encode};
use mod_api::{Compound, Tag};

fn stack(id: &str) -> Compound {
    [("id".into(), Tag::String(id.into())), ("count".into(), Tag::Int(1))]
        .into_iter()
        .collect()
}

fn row(slot: &str, index: usize, cosmetic: bool, shown: bool) -> Row {
    Row {
        slot: slot.into(),
        index,
        cosmetic,
        shown,
        stack: stack(&format!("test:{slot}{index}{cosmetic}")),
    }
}

#[test]
fn a_shown_set_comes_back_from_its_saved_form() {
    let shown = Shown {
        rows: vec![row("ring", 1, false, true), row("necklace", 0, true, false)],
    };
    assert_eq!(decode(&encode(&shown)), shown);
    assert_eq!(decode(&Compound::default()), Shown::default());
}

#[test]
fn a_row_without_a_stack_is_left_out() {
    let mut saved = encode(&Shown {
        rows: vec![row("ring", 0, false, true)],
    });
    if let Some(Tag::List(rows)) = saved.get_mut(&"Worn".into())
        && let Some(Tag::Compound(r)) = rows.first_mut()
    {
        r.insert("Stack".into(), Tag::Compound(Compound::default()));
    }
    assert!(decode(&saved).rows.is_empty());
}

#[test]
fn the_layer_draws_the_shown_rows_and_a_cosmetic_in_place_of_the_normal_stack() {
    let shown = Shown {
        rows: vec![
            row("ring", 0, false, true),
            row("ring", 0, true, true),
            row("ring", 1, false, true),
            row("belt", 0, false, false),
        ],
    };
    let drawn: Vec<(&str, usize, bool)> = drawn(&shown)
        .iter()
        .map(|r| (r.slot.as_str(), r.index, r.cosmetic))
        .collect();
    assert_eq!(drawn, vec![("ring", 0, true), ("ring", 1, false)]);
}
