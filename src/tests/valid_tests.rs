use crate::valid::takes;

fn tags(list: &'static [&'static str]) -> impl Fn(&str) -> bool {
    move |t| list.contains(&t)
}

fn none(_: &str) -> Option<bool> {
    None
}

#[test]
fn the_tag_validator_takes_the_slot_tag_and_the_curio_tag() {
    assert!(takes(["curios:tag"], "ring", &tags(&["curios:ring"]), &none));
    assert!(takes(["curios:tag"], "ring", &tags(&["curios:curio"]), &none));
    assert!(!takes(["curios:tag"], "ring", &tags(&["curios:necklace"]), &none));
}

#[test]
fn all_takes_everything_and_none_takes_nothing() {
    assert!(takes(["curios:all"], "ring", &tags(&[]), &none));
    assert!(!takes(["curios:none"], "ring", &tags(&["curios:ring"]), &none));
    assert!(!takes([], "ring", &tags(&["curios:ring"]), &none));
}

#[test]
fn a_mod_validator_answers_and_an_unknown_one_takes_nothing() {
    let custom = |id: &str| (id == "mymod:gold").then_some(true);
    assert!(takes(["mymod:gold"], "ring", &tags(&[]), &custom));
    assert!(!takes(["mymod:other"], "ring", &tags(&[]), &custom));
    assert!(takes(["curios:none", "mymod:gold"], "ring", &tags(&[]), &custom));
}
