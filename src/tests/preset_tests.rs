use crate::preset::{PRESETS, find};

#[test]
fn presets_are_in_order() {
    assert!(PRESETS.windows(2).all(|w| w[0].order < w[1].order));
}

#[test]
fn ring_has_its_icon_and_tag() {
    let ring = find("ring").expect("ring is a preset");
    assert_eq!(ring.icon(), "curios:slot/empty_ring_slot");
    assert!(ring.by_tag);
    assert!(!find("curio").expect("curio is a preset").by_tag);
    assert!(find("wings").is_none());
}
