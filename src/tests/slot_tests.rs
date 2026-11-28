use crate::slot::load::{DataFile, load};
use crate::slot::{DropRule, TAG_VALIDATOR};

fn file(namespace: &str, path: &str, text: &str) -> DataFile {
    DataFile {
        namespace: namespace.into(),
        path: path.into(),
        text: text.into(),
    }
}

fn players(e: &str) -> Vec<String> {
    match e {
        "#curios:player_like" => vec!["minecraft:player".into(), "minecraft:armor_stand".into()],
        other => vec![other.into()],
    }
}

#[test]
fn a_file_with_only_an_order_has_the_defaults() {
    let (t, errors) = load(&[file("curios", "slots/ring", r#"{"order": 5}"#)], &players);
    assert!(errors.is_empty());
    let ring = &t.types["ring"];
    assert_eq!((ring.order, ring.size), (5, 1));
    assert!(ring.use_native_gui && ring.render_toggle && !ring.add_cosmetic);
    assert_eq!(ring.drop_rule, DropRule::Default);
    assert_eq!(ring.icon, "curios:slot/empty_curio_slot");
    assert!(ring.validators.contains(TAG_VALIDATOR));
}

#[test]
fn sizes_set_and_add_and_remove() {
    let files = [
        file("a", "slots/ring", r#"{"size": 3}"#),
        file("b", "slots/ring", r#"{"size": 2}"#),
        file("c", "slots/ring", r#"{"size": 2, "operation": "ADD"}"#),
        file("d", "slots/ring", r#"{"size": 1, "operation": "remove"}"#),
    ];
    let (t, _) = load(&files, &players);
    assert_eq!(t.types["ring"].size, 4, "max(3, 2) + 2 - 1");
}

#[test]
fn a_size_never_goes_below_zero() {
    let files = [file("a", "slots/ring", r#"{"size": 5, "operation": "remove"}"#)];
    assert_eq!(load(&files, &players).0.types["ring"].size, 0);
}

#[test]
fn replace_wins_over_the_files_before() {
    let files = [
        file(
            "curios",
            "slots/ring",
            r#"{"order": 160, "validators": ["curios:tag"]}"#,
        ),
        file(
            "a",
            "slots/ring",
            r#"{"size": 2, "operation": "add", "add_cosmetic": true}"#,
        ),
        file(
            "b",
            "slots/ring",
            r#"{"replace": true, "size": 3, "order": 999, "validators": ["curios:all"]}"#,
        ),
    ];
    let ring = &load(&files, &players).0.types["ring"];
    assert_eq!(
        (ring.size, ring.order),
        (3, 999),
        "replace sets the size and clears the additions"
    );
    assert_eq!(ring.validators.iter().collect::<Vec<_>>(), ["curios:all"]);
    assert!(ring.add_cosmetic, "a field that the replacing file does not have stays");
}

#[test]
fn the_flags_merge_with_and_and_or() {
    let files = [
        file(
            "a",
            "slots/x",
            r#"{"render_toggle": false, "add_cosmetic": false, "use_native_gui": true}"#,
        ),
        file(
            "b",
            "slots/x",
            r#"{"render_toggle": true, "add_cosmetic": true, "use_native_gui": false}"#,
        ),
    ];
    let x = &load(&files, &players).0.types["x"];
    assert!(!x.render_toggle && x.add_cosmetic && !x.use_native_gui);
}

#[test]
fn the_lowest_order_and_the_last_icon_and_drop_rule_win() {
    let files = [
        file(
            "a",
            "slots/x",
            r#"{"order": 50, "icon": "a:i", "drop_rule": "ALWAYS_KEEP"}"#,
        ),
        file(
            "b",
            "slots/x",
            r#"{"order": 70, "icon": "b:i", "drop_rule": "destroy"}"#,
        ),
    ];
    let x = &load(&files, &players).0.types["x"];
    assert_eq!((x.order, x.icon.as_str(), x.drop_rule), (50, "b:i", DropRule::Destroy));
}

#[test]
fn the_namespace_curios_comes_first() {
    // "a" sorts before "curios", but the original reads curios first, so the later file "a" sets the icon.
    let files = [
        file("a", "slots/x", r#"{"icon": "a:i"}"#),
        file("curios", "slots/x", r#"{"icon": "c:i"}"#),
    ];
    assert_eq!(load(&files, &players).0.types["x"].icon, "a:i");
}

#[test]
fn a_bad_file_is_named_and_the_rest_counts() {
    let files = [file("a", "slots/x", "{"), file("a", "slots/y", "{}")];
    let (t, errors) = load(&files, &players);
    assert_eq!(errors.len(), 1);
    assert!(errors[0].starts_with("a:curios/slots/x.json"));
    assert!(t.types.contains_key("y"));
}

#[test]
fn slot_files_with_entities_give_slots() {
    let files = [file("a", "slots/x", r##"{"entities": ["#curios:player_like"]}"##)];
    let t = load(&files, &players).0;
    assert_eq!(t.entities["minecraft:player"], ["x"]);
    assert_eq!(t.entities["minecraft:armor_stand"], ["x"]);
}

#[test]
fn entities_files_create_and_reference_slots() {
    let files = [
        file("curios", "slots/ring", r#"{"order": 160}"#),
        file("curios", "slots/head", r#"{"order": 40}"#),
        file(
            "a",
            "entities/p",
            r#"{"entities": ["minecraft:player"], "slots": ["ring", "head", {"slot": {"id": "wings", "order": 1}},
                {"create": false, "slot": {"id": "nothing"}}]}"#,
        ),
    ];
    let t = load(&files, &players).0;
    let ids: Vec<&str> = t.of_entity("minecraft:player").iter().map(|s| s.id.as_str()).collect();
    assert_eq!(ids, ["wings", "head", "ring"]);
    assert!(!t.types.contains_key("nothing"));
}

#[test]
fn an_entities_entry_does_not_change_a_slot_type_that_exists() {
    let files = [
        file("curios", "slots/ring", "{}"),
        file(
            "a",
            "entities/p",
            r#"{"entities": ["minecraft:player"], "slots": [{"slot": {"id": "ring", "size": 2}}]}"#,
        ),
    ];
    assert_eq!(load(&files, &players).0.types["ring"].size, 1);
}

#[test]
fn replace_in_an_entities_file_works_for_a_new_entity() {
    let files = [
        file(
            "a",
            "entities/a",
            r#"{"entities": ["minecraft:player"], "slots": ["ring"]}"#,
        ),
        file(
            "b",
            "entities/b",
            r#"{"replace": true, "entities": ["minecraft:player", "minecraft:zombie"], "slots": ["belt"]}"#,
        ),
    ];
    let t = load(&files, &players).0;
    assert_eq!(t.entities["minecraft:player"], ["belt"]);
    assert_eq!(t.entities["minecraft:zombie"], ["belt"]);
}

/// The data files of this repository under `data/<ns>/curios/`.
fn repo_files() -> Vec<DataFile> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("data");
    let mut out = Vec::new();
    for ns in std::fs::read_dir(&root).unwrap().flatten() {
        let namespace = ns.file_name().to_string_lossy().into_owned();
        for kind in ["slots", "entities"] {
            let dir = ns.path().join("curios").join(kind);
            for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let name = f.file_name().to_string_lossy().trim_end_matches(".json").to_owned();
                let text = std::fs::read_to_string(f.path()).unwrap();
                out.push(file(&namespace, &format!("{kind}/{name}"), &text));
            }
        }
    }
    out
}

#[test]
fn the_shipped_data_has_the_presets_and_the_default_player_slots() {
    let (t, errors) = load(&repo_files(), &players);
    assert!(errors.is_empty(), "{errors:?}");
    for p in crate::preset::PRESETS {
        let s = &t.types[p.id];
        assert_eq!((s.order, s.icon.clone()), (p.order, p.icon()), "{}", p.id);
    }
    let slots: Vec<(&str, u32)> = t
        .of_entity("minecraft:player")
        .iter()
        .map(|s| (s.id.as_str(), s.size))
        .collect();
    assert_eq!(
        slots,
        [
            ("head", 1),
            ("necklace", 1),
            ("back", 1),
            ("bracelet", 1),
            ("ring", 2),
            ("belt", 1),
            ("charm", 1)
        ]
    );
}
