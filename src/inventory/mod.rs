//! The curio inventory of an entity (`CurioInventory`, `CurioStacksHandler`): for each slot type, the stacks, the
//! cosmetic stacks, the render switches, the active states and the modifiers of the slot count. A stack is kept as
//! its NBT compound (`ItemStack::to_nbt`), because the attachment's codec has no host. No engine calls here.

pub mod nbt;

use crate::slot::{DropRule, SlotType};
use mod_api::Compound;
use std::collections::BTreeMap;

/// How a modifier changes the slot count, as an attribute modifier changes an attribute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ModifierOp {
    AddValue,
    AddMultipliedBase,
    AddMultipliedTotal,
}

impl ModifierOp {
    pub fn name(self) -> &'static str {
        match self {
            ModifierOp::AddValue => "add_value",
            ModifierOp::AddMultipliedBase => "add_multiplied_base",
            ModifierOp::AddMultipliedTotal => "add_multiplied_total",
        }
    }

    pub fn parse(name: &str) -> Option<ModifierOp> {
        [
            ModifierOp::AddValue,
            ModifierOp::AddMultipliedBase,
            ModifierOp::AddMultipliedTotal,
        ]
        .into_iter()
        .find(|o| o.name() == name)
    }
}

/// A modifier of a slot count.
#[derive(Clone, Debug, PartialEq)]
pub struct SizeModifier {
    pub id: String,
    pub amount: f64,
    pub op: ModifierOp,
}

/// The slots of one slot type.
#[derive(Clone, Debug, PartialEq)]
pub struct Handler {
    pub id: String,
    pub order: i32,
    pub icon: String,
    pub base_size: u32,
    /// The stacks; `None` is an empty slot. The length is the slot count.
    pub stacks: Vec<Option<Compound>>,
    pub cosmetics: Vec<Option<Compound>>,
    pub renders: Vec<bool>,
    pub active: Vec<bool>,
    /// `use_native_gui`: the Curios screen shows these slots.
    pub visible: bool,
    pub cosmetic: bool,
    pub toggle_render: bool,
    pub drop_rule: DropRule,
    /// Saved modifiers (from commands and the API).
    pub permanent: BTreeMap<String, SizeModifier>,
    /// Modifiers from worn items; the mod sets them again after a load.
    pub transient: BTreeMap<String, SizeModifier>,
}

/// The slot count of `base` with these modifiers, as `CurioStacksHandler.update`: the additions, then the base times
/// each multiplier of the base, then times each total multiplier (by `amount`, not `1 + amount`, as the original).
pub fn size_with<'a>(base: u32, modifiers: impl Iterator<Item = &'a SizeModifier> + Clone) -> u32 {
    let of = |op| {
        modifiers
            .clone()
            .filter(move |m: &&SizeModifier| m.op == op)
            .map(|m| m.amount)
    };
    let base = f64::from(base);
    let mut size = base + of(ModifierOp::AddValue).sum::<f64>();
    size += of(ModifierOp::AddMultipliedBase).map(|a| base * a).sum::<f64>();
    for amount in of(ModifierOp::AddMultipliedTotal) {
        size *= amount;
    }
    // `(int) size` in Java: towards zero, at least 0
    size.max(0.0).min(f64::from(u16::MAX)) as u32
}

impl Handler {
    /// New, empty slots of a slot type.
    pub fn new(slot: &SlotType) -> Handler {
        let n = slot.size as usize;
        Handler {
            id: slot.id.clone(),
            order: slot.order,
            icon: slot.icon.clone(),
            base_size: slot.size,
            stacks: vec![None; n],
            cosmetics: vec![None; n],
            renders: vec![true; n],
            active: vec![true; n],
            visible: slot.use_native_gui,
            cosmetic: slot.add_cosmetic,
            toggle_render: slot.render_toggle,
            drop_rule: slot.drop_rule,
            permanent: BTreeMap::new(),
            transient: BTreeMap::new(),
        }
    }

    pub fn size(&self) -> usize {
        self.stacks.len()
    }

    /// The slot count that the base size and the modifiers give.
    pub fn wanted_size(&self) -> u32 {
        size_with(self.base_size, self.permanent.values().chain(self.transient.values()))
    }

    /// Sets the slot count. The stacks of the slots that go (also the cosmetic ones) come back, so that the caller
    /// gives them to the player; the original deletes the cosmetic ones.
    pub fn resize(&mut self, size: usize) -> Vec<Compound> {
        let mut out = Vec::new();
        if size < self.size() {
            out.extend(self.stacks.drain(size..).flatten());
            out.extend(self.cosmetics.drain(size..).flatten());
            self.renders.truncate(size);
            self.active.truncate(size);
        } else {
            self.stacks.resize(size, None);
            self.cosmetics.resize(size, None);
            self.renders.resize(size, true);
            self.active.resize(size, true);
        }
        out
    }

    /// Sets the slot count from the modifiers; the stacks that no slot holds now come back.
    pub fn update_size(&mut self) -> Vec<Compound> {
        let wanted = self.wanted_size() as usize;
        self.resize(wanted)
    }

    /// Takes the fields of a slot type again (after a reload), with its new base size.
    pub fn configure(&mut self, slot: &SlotType) -> Vec<Compound> {
        self.order = slot.order;
        self.icon.clone_from(&slot.icon);
        self.base_size = slot.size;
        self.visible = slot.use_native_gui;
        self.cosmetic = slot.add_cosmetic;
        self.toggle_render = slot.render_toggle;
        self.drop_rule = slot.drop_rule;
        self.update_size()
    }

    /// The stack at `index`, normal or cosmetic.
    pub fn stack(&self, index: usize, cosmetic: bool) -> Option<&Compound> {
        let list = if cosmetic { &self.cosmetics } else { &self.stacks };
        list.get(index).and_then(Option::as_ref)
    }

    /// Whether slot `index` is active (the original's active states; true by default).
    pub fn is_active(&self, index: usize) -> bool {
        self.active.get(index).copied().unwrap_or(true)
    }
}

/// All the slot types of one entity, sorted by order and then by id.
#[derive(Clone, Debug, PartialEq)]
pub struct Inventory {
    pub handlers: Vec<Handler>,
    /// The entity id of the player (the server writes it, so that a client can find a player's inventory from the
    /// entity it draws); -1 when not known.
    pub entity: i32,
}

impl Default for Inventory {
    fn default() -> Self {
        Inventory {
            handlers: Vec::new(),
            entity: -1,
        }
    }
}

impl Inventory {
    pub fn get(&self, id: &str) -> Option<&Handler> {
        self.handlers.iter().find(|h| h.id == id)
    }

    pub fn get_mut(&mut self, id: &str) -> Option<&mut Handler> {
        self.handlers.iter_mut().find(|h| h.id == id)
    }

    fn sort(&mut self) {
        self.handlers
            .sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
    }

    /// Makes the inventory fit the slot types of its entity (at a login and after a reload): new slot types come,
    /// the others take their new fields, and the slot types that went give back their stacks. The stacks that no
    /// slot holds come back, so that the caller gives them to the player.
    pub fn configure(&mut self, slots: &[&SlotType]) -> Vec<Compound> {
        let mut out = Vec::new();
        self.handlers.retain_mut(|h| {
            let keep = slots.iter().any(|s| s.id == h.id);
            if !keep {
                out.extend(h.resize(0));
            }
            keep
        });
        for slot in slots {
            match self.get_mut(&slot.id) {
                Some(h) => out.extend(h.configure(slot)),
                None => {
                    let mut h = Handler::new(slot);
                    h.update_size();
                    self.handlers.push(h);
                }
            }
        }
        self.sort();
        out
    }

    /// Adds or replaces a modifier of slot type `id` and sets its slot count again; the stacks that went come back.
    /// None for an unknown slot type.
    pub fn set_modifier(&mut self, id: &str, modifier: SizeModifier, permanent: bool) -> Option<Vec<Compound>> {
        let h = self.get_mut(id)?;
        let map = if permanent { &mut h.permanent } else { &mut h.transient };
        map.insert(modifier.id.clone(), modifier);
        Some(h.update_size())
    }

    /// Removes a modifier (permanent or transient) of slot type `id`.
    pub fn remove_modifier(&mut self, id: &str, modifier: &str) -> Option<Vec<Compound>> {
        let h = self.get_mut(id)?;
        h.permanent.remove(modifier);
        h.transient.remove(modifier);
        Some(h.update_size())
    }

    /// A copy of every stack, normal and cosmetic, in all slots (also those past the base count).
    pub fn all_stacks(&self) -> Vec<Compound> {
        self.stacks().map(|(_, _, _, c)| c.clone()).collect()
    }

    /// Each stack with its slot type, index and cosmetic flag.
    pub fn stacks(&self) -> impl Iterator<Item = (&Handler, usize, bool, &Compound)> {
        self.handlers.iter().flat_map(|h| {
            let normal = h
                .stacks
                .iter()
                .enumerate()
                .filter_map(move |(i, s)| Some((h, i, false, s.as_ref()?)));
            let cosmetic = h
                .cosmetics
                .iter()
                .enumerate()
                .filter_map(move |(i, s)| Some((h, i, true, s.as_ref()?)));
            normal.chain(cosmetic)
        })
    }
}
