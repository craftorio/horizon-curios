use crate::drops::{DEFAULT_CONFIG, Fate, KeepCurios, fate, parse_keep};
use crate::slot::DropRule;

#[test]
fn the_rules_of_the_original() {
    use DropRule::*;
    use KeepCurios as K;
    assert_eq!(fate(Default, K::Default, false, false), Fate::Drop);
    assert_eq!(fate(Default, K::Default, true, false), Fate::Keep);
    assert_eq!(fate(Default, K::On, false, false), Fate::Keep);
    assert_eq!(fate(Default, K::Off, true, false), Fate::Drop);
    assert_eq!(fate(AlwaysKeep, K::Off, false, true), Fate::Keep);
    assert_eq!(fate(AlwaysDrop, K::On, true, false), Fate::Drop);
    assert_eq!(fate(Destroy, K::Default, false, false), Fate::Destroy);
    assert_eq!(
        fate(Default, K::Default, false, true),
        Fate::Destroy,
        "Curse of Vanishing"
    );
    assert_eq!(
        fate(Default, K::Default, true, true),
        Fate::Keep,
        "kept items keep their curse"
    );
}

#[test]
fn the_setting() {
    assert_eq!(parse_keep(DEFAULT_CONFIG), KeepCurios::Default);
    assert_eq!(parse_keep("keep_curios = \"ON\""), KeepCurios::On);
    assert_eq!(parse_keep("keep_curios=off"), KeepCurios::Off);
    assert_eq!(parse_keep(""), KeepCurios::Default);
}
