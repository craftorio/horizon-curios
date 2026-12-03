//! The tooltip lines of items that fit a curio slot (`CuriosClientEvents.onTooltip`): "Slot: Ring, Necklace" at
//! line 1 (gold label, yellow names), and for each slot type with modifiers "When worn as ring:" and the modifier
//! lines. The client has no slot data of its own: it takes the slot types of the local player's synced inventory and
//! the item tags that the server sent (the validator `curios:tag`).

use super::client;
use super::modifiers::{self, Entry};
use super::rules::in_tag;
use crate::inventory::ModifierOp;
use mod_api::{ClientHost, ItemTooltipEvent, Text};

/// The name of a slot type: `curios.identifier.<id>`, else the id with a capital letter.
pub fn slot_name(host: &dyn ClientHost, id: &str) -> String {
    host.translate(&format!("curios.identifier.{id}")).unwrap_or_else(|| {
        let mut c = id.chars();
        c.next()
            .map_or_else(String::new, |f| f.to_uppercase().collect::<String>() + c.as_str())
    })
}

fn tr(host: &dyn ClientHost, key: &str, fallback: &str) -> String {
    host.translate(key).unwrap_or_else(|| fallback.to_owned())
}

/// The slot types of the local player that the stack fits by its tags.
fn slots(host: &dyn ClientHost, event: &ItemTooltipEvent<'_>) -> Vec<String> {
    if in_tag(host, event.stack, "curios:curio") {
        return vec!["curio".to_owned()];
    }
    client::own()
        .handlers
        .iter()
        .filter(|h| h.id != "curio" && in_tag(host, event.stack, &format!("curios:{}", h.id)))
        .map(|h| h.id.clone())
        .collect()
}

/// A modifier line as vanilla writes it: "+4 Max Health" (blue), "-2 Speed" (red), "+10% Speed".
fn line(host: &dyn ClientHost, e: &Entry) -> String {
    let name = match e.kind.strip_prefix("curios:") {
        Some(slot) => slot_name(host, slot),
        None => {
            let key = format!("attribute.name.{}", e.kind.trim_start_matches("minecraft:"));
            host.translate(&key).unwrap_or_else(|| e.kind.clone())
        }
    };
    let value = match e.op {
        ModifierOp::AddValue => e.amount,
        _ => e.amount * 100.0,
    };
    let number = if value.fract() == 0.0 {
        format!("{}", value.abs())
    } else {
        format!("{:.2}", value.abs())
    };
    let percent = if e.op == ModifierOp::AddValue { "" } else { "%" };
    let (sign, colour) = if value < 0.0 { ("-", "§c") } else { ("+", "§9") };
    format!("{colour}{sign}{number}{percent} {name}")
}

/// `item_tooltip`.
pub fn add(host: &dyn ClientHost, event: &mut ItemTooltipEvent<'_>) {
    let list = slots(host, event);
    if list.is_empty() {
        return;
    }
    let names: Vec<String> = list.iter().map(|id| slot_name(host, id)).collect();
    let label = tr(host, "curios.tooltip.slot", "Slot:");
    let first = Text::literal(format!("§6{label} §e{}", names.join("§6, §e")));
    let at = event.lines.len().min(1);
    event.lines.insert(at, (first, u32::MAX));
    for id in &list {
        let entries = modifiers::of_stack(event.stack, id);
        if entries.is_empty() {
            continue;
        }
        event.lines.push((Text::literal(String::new()), u32::MAX));
        // A slot type without its own line (one of another mod) takes the general one.
        let head = host
            .translate(&format!("curios.modifiers.{id}"))
            .unwrap_or_else(|| tr(host, "curios.modifiers.curio", "When worn as curio:"));
        event.lines.push((Text::literal(format!("§6{head}")), u32::MAX));
        for e in entries {
            event.lines.push((Text::literal(line(host, &e)), u32::MAX));
        }
    }
}
