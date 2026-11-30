//! The command `/curios` (`CuriosCommand`), for operators of level 2: `list`, `replace`, `set`, `add`, `remove`,
//! `clear`, `drop` and `reset`. The slot count commands change one permanent modifier `curios:command` of the slot
//! type, as the original does.

use super::{data, events, store};
use crate::api::SlotContext;
use crate::inventory::{ModifierOp, SizeModifier};
use mod_api::{Command, CommandArgumentValue, Flow, ItemStack, PlayerRef, RunModCommandEvent, ServerHost, Text};

/// The id of the modifier that the commands change.
pub const MODIFIER: &str = "curios:command";
const LEVEL: u8 = 2;

/// The usages of `/curios`.
pub fn usages() -> Vec<Command> {
    [
        "curios list",
        "curios replace <slot:word> <index:integer> <player:player> with <item:item> [count:integer]",
        "curios set <slot:word> <player:player> [amount:integer]",
        "curios add <slot:word> <player:player> [amount:integer]",
        "curios remove <slot:word> <player:player> [amount:integer]",
        "curios clear <player:player> [slot:word]",
        "curios drop <player:player> [slot:word]",
        "curios reset <player:player>",
    ]
    .iter()
    .map(|usage| Command::op(usage, LEVEL))
    .collect()
}

fn feedback(host: &mut dyn ServerHost, key: &str, arguments: Vec<Text>) {
    let _ = host.commands().feedback(Text::translate(key, arguments));
}

fn name(host: &dyn ServerHost, player: PlayerRef) -> Text {
    Text::literal(player.name(host).unwrap_or_default())
}

/// `run_mod_command`.
pub fn run(host: &mut dyn ServerHost, event: &mut RunModCommandEvent<'_>) -> Flow {
    let words = &event.command.literals;
    if words.first().map(|w| w.trim_start_matches('/')) != Some("curios") {
        return Flow::Continue;
    }
    let text = |n: &str| match event.command.argument(n) {
        Some(CommandArgumentValue::String(s)) => Some(s.clone()),
        _ => None,
    };
    let int = |n: &str| match event.command.argument(n) {
        Some(CommandArgumentValue::Integer(i)) => Some(*i),
        _ => None,
    };
    let player = match event.command.argument("player") {
        Some(CommandArgumentValue::Player(p)) => Some(*p),
        _ => None,
    };
    let item = match event.command.argument("item") {
        Some(CommandArgumentValue::Item(stack)) => Some(stack.clone()),
        _ => None,
    };
    let slot = text("slot");
    match (words.get(1).map(String::as_str), player) {
        (Some("list"), _) => list(host),
        (Some("replace"), Some(p)) => {
            if let (Some(slot), Some(item)) = (slot, item) {
                let index = usize::try_from(int("index").unwrap_or(0)).unwrap_or(0);
                replace(host, p, &slot, index, item, int("count").unwrap_or(1));
            }
        }
        (Some(word @ ("set" | "add" | "remove")), Some(p)) => {
            if let Some(slot) = slot {
                size(host, p, &slot, word, int("amount").unwrap_or(1));
            }
        }
        (Some(word @ ("clear" | "drop")), Some(p)) => empty(host, p, slot.as_deref(), word == "drop"),
        (Some("reset"), Some(p)) => {
            // The items go back to the player (the original deletes them): an operator command must not
            // silently destroy a player's items.
            let stacks = store::read(host, p.uuid()).all_stacks();
            store::write(host, p.uuid(), Default::default());
            events::fit(host, p.uuid());
            store::give_back(host, p.uuid(), stacks);
            let who = name(host, p);
            feedback(host, "commands.curios.reset.success", vec![who]);
        }
        _ => {}
    }
    event.cancelled = true;
    Flow::Cancel
}

/// The slot types and the namespaces of the files that made them.
fn list(host: &mut dyn ServerHost) {
    let lines: Vec<String> = data::with(|t| {
        t.mods
            .iter()
            .map(|(slot, mods)| format!("{slot} - {}", mods.iter().cloned().collect::<Vec<_>>().join(", ")))
            .collect()
    });
    for line in lines {
        let _ = host.commands().feedback(Text::literal(line));
    }
}

fn replace(host: &mut dyn ServerHost, p: PlayerRef, slot: &str, index: usize, item: ItemStack, count: i32) {
    let count = u32::try_from(count.max(0)).unwrap_or(0);
    let mut stack = item;
    let _ = stack.set_count(count.max(1));
    let label = Text::literal(super::rules::item_id(&*host, &stack).unwrap_or_default());
    let context = SlotContext {
        player: p.uuid(),
        slot: slot.to_owned(),
        index,
        cosmetic: false,
    };
    let stack = (count > 0).then_some(stack);
    if events::write_slot(host, &context, stack, "curios:command") {
        let who = name(host, p);
        let args = vec![Text::literal(slot), who, label];
        feedback(host, "commands.curios.replace.success", args);
    }
}

/// `set`, `add` and `remove`: the modifier `curios:command` of the slot type, so that the count is `amount`, or
/// `amount` more or less.
fn size(host: &mut dyn ServerHost, p: PlayerRef, slot: &str, word: &str, amount: i32) {
    let player = p.uuid();
    let back = store::change(host, player, |inv| {
        let h = inv.get(slot)?;
        let had = h.permanent.get(MODIFIER).map_or(0.0, |m| m.amount);
        let target = match word {
            "set" => f64::from(amount) - h.size() as f64 + had,
            "add" => had + f64::from(amount),
            _ => had - f64::from(amount),
        };
        let modifier = SizeModifier {
            id: MODIFIER.to_owned(),
            amount: target,
            op: ModifierOp::AddValue,
        };
        inv.set_modifier(slot, modifier, true)
    });
    let Some(back) = back else {
        let _ = host
            .commands()
            .feedback(Text::literal(format!("Unknown slot type {slot}")));
        return;
    };
    store::give_back(host, player, back);
    let who = name(host, p);
    let (key, args) = match word {
        "set" => (
            "commands.curios.set.success",
            vec![Text::literal(slot), Text::literal(amount.to_string()), who],
        ),
        "add" => (
            "commands.curios.add.success",
            vec![Text::literal(amount.to_string()), Text::literal(slot), who],
        ),
        _ => (
            "commands.curios.remove.success",
            vec![Text::literal(amount.to_string()), Text::literal(slot), who],
        ),
    };
    feedback(host, key, args);
}

/// `clear` and `drop`: empties one slot type or all; `drop` throws the stacks from the player.
fn empty(host: &mut dyn ServerHost, p: PlayerRef, slot: Option<&str>, drop: bool) {
    let inventory = store::read(host, p.uuid());
    let mut taken = Vec::new();
    for h in inventory.handlers.iter().filter(|h| slot.is_none_or(|s| s == h.id)) {
        for cosmetic in [false, true] {
            for index in 0..h.size() {
                if h.stack(index, cosmetic).is_none() {
                    continue;
                }
                let context = SlotContext {
                    player: p.uuid(),
                    slot: h.id.clone(),
                    index,
                    cosmetic,
                };
                let stack = store::stack_in(&*host, h, index, cosmetic);
                if events::write_slot(host, &context, None, "curios:command") {
                    taken.extend(stack);
                }
            }
        }
    }
    if drop {
        for stack in taken {
            if let Ok(Some(back)) = p.drop_stack(host, stack, true) {
                let _ = p.give_stack(host, back);
            }
        }
    }
    let who = name(host, p);
    let (key, args) = match (slot, drop) {
        (Some(s), true) => ("commands.curios.drop.success", vec![Text::literal(s), who]),
        (None, true) => ("commands.curios.dropAll.success", vec![who]),
        (Some(s), false) => ("commands.curios.clear.success", vec![Text::literal(s), who]),
        (None, false) => ("commands.curios.clearAll.success", vec![who]),
    };
    feedback(host, key, args);
}
