//! The entities that the render layer drew lately. The layer has no host, so the client tick reads what each of them
//! wears and the layer takes it from a cache. An entity stays in the cache for `KEEP_TICKS` client ticks after its
//! last frame, or until it is gone: a hitch can put two ticks between two frames, and the layer must still find it.
//! `Sent` keeps what the server sent for an entity while the entity is in the level.

use std::collections::HashMap;

/// How many client ticks an entity stays after the last frame that drew it (one second).
pub const KEEP_TICKS: u32 = 20;

/// Entity id → the client ticks since a frame drew it.
#[derive(Debug, Default)]
pub struct Kept {
    ages: HashMap<u32, u32>,
}

impl Kept {
    /// A client tick: `drawn` are the entities that frames drew since the last tick. The answer is the entities to
    /// read now, in order of id.
    pub fn tick(&mut self, drawn: impl IntoIterator<Item = u32>) -> Vec<u32> {
        for age in self.ages.values_mut() {
            *age = age.saturating_add(1);
        }
        for id in drawn {
            self.ages.insert(id, 0);
        }
        self.ages.retain(|_, age| *age <= KEEP_TICKS);
        let mut ids: Vec<u32> = self.ages.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// The entity is gone from the level: it leaves at once.
    pub fn forget(&mut self, id: u32) {
        self.ages.remove(&id);
    }
}

/// How many client ticks a copy from the server stays while its entity is not in the level. The copy can come a little
/// before the entity, and entity ids are not used again, so a short wait is safe.
pub const MISSING_TICKS: u32 = 40;

/// Entity id → a value that the server sent for that entity, and the client ticks it was not in the level.
#[derive(Debug)]
pub struct Sent<T> {
    values: HashMap<u32, (T, u32)>,
}

impl<T> Default for Sent<T> {
    fn default() -> Self {
        Sent { values: HashMap::new() }
    }
}

impl<T: Clone> Sent<T> {
    /// The server sent `value` for entity `id`.
    pub fn insert(&mut self, id: u32, value: T) {
        self.values.insert(id, (value, 0));
    }

    /// The value for entity `id`.
    pub fn get(&self, id: u32) -> Option<T> {
        self.values.get(&id).map(|(v, _)| v.clone())
    }

    /// A client tick: `here` says if an entity is in the level. A value whose entity was missing for more than
    /// `MISSING_TICKS` ticks goes.
    pub fn tick(&mut self, here: impl Fn(u32) -> bool) {
        for (id, (_, missing)) in self.values.iter_mut() {
            *missing = if here(*id) { 0 } else { missing.saturating_add(1) };
        }
        self.values.retain(|_, (_, missing)| *missing <= MISSING_TICKS);
    }

    /// The client left the world.
    pub fn clear(&mut self) {
        self.values.clear();
    }
}
