//! The registries of item behaviour, validators and renderers.

use crate::slot::DropRule;
use mod_api::{BlockEntityDrawContext, Host, ItemStack, PosedParts, ServerHost};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Where a stack is worn: the entity (a player's UUID), the slot type, the slot's index and whether it is cosmetic
/// (the original's `SlotContext`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SlotContext {
    pub player: u128,
    pub slot: String,
    pub index: usize,
    pub cosmetic: bool,
}

/// What an item does in a curio slot. Every method has the original's default.
pub trait CurioItem: Send + Sync {
    /// Each tick on the server, while the stack is in an active slot (`curioTick`).
    fn tick(&self, _host: &mut dyn ServerHost, _context: &SlotContext, _stack: &ItemStack) {}
    /// The stack came into the slot; `previous` was there before (`onEquip`).
    fn on_equip(&self, _host: &mut dyn ServerHost, _context: &SlotContext, _previous: Option<&ItemStack>) {}
    /// The stack left the slot; `next` is there now (`onUnequip`).
    fn on_unequip(&self, _host: &mut dyn ServerHost, _context: &SlotContext, _next: Option<&ItemStack>) {}
    /// Whether the stack may go into the slot (`canEquip`).
    fn can_equip(&self, _host: &dyn Host, _context: &SlotContext, _stack: &ItemStack) -> bool {
        true
    }
    /// Whether the stack may leave the slot (`canUnequip`).
    fn can_unequip(&self, _host: &dyn Host, _context: &SlotContext, _stack: &ItemStack) -> bool {
        true
    }
    /// The drop rule of the stack on death; `None` takes the slot type's (`getDropRule`).
    fn drop_rule(&self, _context: &SlotContext, _stack: &ItemStack) -> Option<DropRule> {
        None
    }
    /// Whether a right-click with the stack puts it into a slot (`canEquipFromUse`).
    fn can_equip_from_use(&self, _context: &SlotContext, _stack: &ItemStack) -> bool {
        false
    }
    /// The sound of an equip from use (`getEquipSound`): a sound event id.
    fn equip_sound(&self, _context: &SlotContext, _stack: &ItemStack) -> String {
        "minecraft:item.armor.equip_generic".to_owned()
    }
}

/// Draws a worn stack on a player (`ICurioRenderer.render`). `draw` is in vanilla's model frame of the player, as the
/// original's renderers get the pose stack: +y down, the front towards -z, the origin at the model's root (24 texels
/// above the feet), in blocks, with the model's scale and every turn of the body in it (Horizon's
/// `draw.model_frame()`). `parts` are the posed parts of the player model, in the same frame: a model tree that takes
/// their poses and is drawn with `draw.model_part` lies on the body with no more steps. Each call has its own
/// `push` and `pop` around it.
pub trait CurioRenderer: Send + Sync {
    fn render(
        &self,
        stack: &ItemStack,
        context: &SlotContext,
        parts: Option<&PosedParts>,
        draw: &mut dyn BlockEntityDrawContext,
    );
}

/// A slot validator: whether the stack may go into the slot (a `curios:...` id in the `validators` of a slot file).
pub type Validator = Arc<dyn Fn(&dyn Host, &SlotContext, &ItemStack) -> bool + Send + Sync>;

#[derive(Default)]
struct Registry {
    items: HashMap<String, Arc<dyn CurioItem>>,
    validators: HashMap<String, Validator>,
    renderers: HashMap<String, Arc<dyn CurioRenderer>>,
}

static REGISTRY: Mutex<Option<Registry>> = Mutex::new(None);

fn with<R>(f: impl FnOnce(&mut Registry) -> R) -> R {
    let mut lock = REGISTRY.lock().unwrap_or_else(|p| p.into_inner());
    f(lock.get_or_insert_with(Registry::default))
}

/// Gives item `item` (`artifacts:bunny_hoppers`) its behaviour in curio slots. A later call replaces it.
pub fn register_item(item: &str, behaviour: Arc<dyn CurioItem>) {
    with(|r| r.items.insert(item.to_owned(), behaviour));
}

/// Adds a validator (`mymod:shiny`) that slot files name in `validators`.
pub fn register_validator(id: &str, validator: Validator) {
    with(|r| r.validators.insert(id.to_owned(), validator));
}

/// Gives item `item` a renderer for the player model (client side).
pub fn register_renderer(item: &str, renderer: Arc<dyn CurioRenderer>) {
    with(|r| r.renderers.insert(item.to_owned(), renderer));
}

/// The behaviour of an item, if a mod registered one.
pub fn item(item: &str) -> Option<Arc<dyn CurioItem>> {
    with(|r| r.items.get(item).cloned())
}

/// A validator that a mod registered.
pub fn validator(id: &str) -> Option<Validator> {
    with(|r| r.validators.get(id).cloned())
}

/// The renderer of an item.
pub fn renderer(item: &str) -> Option<Arc<dyn CurioRenderer>> {
    with(|r| r.renderers.get(item).cloned())
}
