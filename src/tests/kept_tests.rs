use crate::kept::{KEEP_TICKS, Kept, MISSING_TICKS, Sent};

#[test]
fn a_drawn_entity_is_read_on_the_next_tick() {
    let mut kept = Kept::default();
    assert!(kept.tick([]).is_empty());
    assert_eq!(kept.tick([7, 3]), [3, 7]);
}

#[test]
fn a_tick_with_no_frame_keeps_the_entities() {
    let mut kept = Kept::default();
    kept.tick([5]);
    // a hitch: two ticks with no frame between them
    assert_eq!(kept.tick([]), [5]);
    assert_eq!(kept.tick([]), [5]);
}

#[test]
fn an_entity_leaves_after_keep_ticks_with_no_frame() {
    let mut kept = Kept::default();
    kept.tick([5]);
    for _ in 0..KEEP_TICKS {
        assert_eq!(kept.tick([]), [5]);
    }
    assert!(kept.tick([]).is_empty());
}

#[test]
fn a_new_frame_starts_the_count_again() {
    let mut kept = Kept::default();
    kept.tick([5]);
    for _ in 0..KEEP_TICKS {
        kept.tick([]);
    }
    assert_eq!(kept.tick([5]), [5]);
    for _ in 0..KEEP_TICKS {
        assert_eq!(kept.tick([]), [5]);
    }
}

#[test]
fn a_gone_entity_leaves_at_once() {
    let mut kept = Kept::default();
    kept.tick([5, 6]);
    kept.forget(5);
    assert_eq!(kept.tick([]), [6]);
}

#[test]
fn a_sent_value_waits_for_its_entity() {
    let mut sent = Sent::default();
    sent.insert(9, "ring");
    // the copy came before the entity
    for _ in 0..MISSING_TICKS {
        sent.tick(|_| false);
    }
    assert_eq!(sent.get(9), Some("ring"));
    sent.tick(|id| id == 9);
    for _ in 0..MISSING_TICKS {
        sent.tick(|_| false);
    }
    assert_eq!(sent.get(9), Some("ring"));
    sent.tick(|_| false);
    assert_eq!(sent.get(9), None);
}

#[test]
fn a_new_copy_replaces_the_old_one() {
    let mut sent = Sent::default();
    sent.insert(9, "ring");
    sent.insert(9, "hat");
    assert_eq!(sent.get(9), Some("hat"));
    sent.clear();
    assert_eq!(sent.get(9), None);
}
