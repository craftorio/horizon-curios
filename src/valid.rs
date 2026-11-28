//! The slot validators of a slot type (`CuriosSlotTypes` predicates `curios:tag`, `curios:all`, `curios:none` and the
//! ones that mods register), without engine types: the item tags and the mods' validators come in as functions.

/// Whether one of `validators` of slot type `slot` takes an item. `in_tag(tag)`: the item is in item tag `tag`.
/// `custom(id)`: what a mod's validator `id` says, or None when no mod registered it (it takes nothing).
pub fn takes<'a>(
    validators: impl IntoIterator<Item = &'a str>,
    slot: &str,
    in_tag: &dyn Fn(&str) -> bool,
    custom: &dyn Fn(&str) -> Option<bool>,
) -> bool {
    validators.into_iter().any(|v| match v {
        "curios:all" => true,
        "curios:none" => false,
        "curios:tag" => in_tag(&format!("curios:{slot}")) || in_tag("curios:curio"),
        other => custom(other).unwrap_or(false),
    })
}
