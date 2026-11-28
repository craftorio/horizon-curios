//! What happens to a curio stack when its player dies (`CuriosCommonEvents.playerDrops`), and the server setting
//! `keep_curios` (the original's `keepCurios`). No engine types.

use crate::slot::DropRule;

/// The server setting `keep_curios`: `on` keeps every curio, `off` drops them, `default` follows `keepInventory`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeepCurios {
    On,
    #[default]
    Default,
    Off,
}

/// What happens to one stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fate {
    /// It stays in its slot.
    Keep,
    /// It leaves the slot and goes into the death drops.
    Drop,
    /// It leaves the slot and is gone.
    Destroy,
}

/// The fate of a stack with drop rule `rule`. `vanishing`: it has Curse of Vanishing.
pub fn fate(rule: DropRule, keep: KeepCurios, keep_inventory: bool, vanishing: bool) -> Fate {
    let kept = match rule {
        DropRule::AlwaysKeep => true,
        DropRule::Default => match keep {
            KeepCurios::On => true,
            KeepCurios::Off => false,
            KeepCurios::Default => keep_inventory,
        },
        DropRule::AlwaysDrop | DropRule::Destroy => false,
    };
    if kept {
        Fate::Keep
    } else if rule == DropRule::Destroy || vanishing {
        Fate::Destroy
    } else {
        Fate::Drop
    }
}

/// The default text of the server settings file `config/curios-server.toml`.
pub const DEFAULT_CONFIG: &str = "# Curios: the server settings.\n\
# keep_curios: what happens to curios when a player dies. \"on\" keeps them, \"off\" drops them, \"default\" follows\n\
# the game rule keepInventory.\n\
keep_curios = \"default\"\n";

/// Reads `keep_curios` from the settings text; a missing or unknown value is `default`.
pub fn parse_keep(text: &str) -> KeepCurios {
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        if key.trim() != "keep_curios" {
            continue;
        }
        return match value.trim().trim_matches('"').to_ascii_lowercase().as_str() {
            "on" => KeepCurios::On,
            "off" => KeepCurios::Off,
            _ => KeepCurios::Default,
        };
    }
    KeepCurios::Default
}
