//! The slot data of the server: a reload listener reads `data/<ns>/curios/` (slot files and entities files) of all
//! namespaces at world open and at `/reload`, and keeps the table. Players get their slots from it at login and
//! after each reload.

use crate::slot::SlotType;
use crate::slot::load::{DataFile, SlotTable, load};
use mod_api::{
    AddServerReloadListenersEvent, FileToIdConverter, Identifier, ReloadApply, ReloadResourceError, ServerHost,
    ServerReloadContext, ServerReloadListener,
};
use std::sync::{Arc, Mutex};

/// The table of the last reload, and a count that goes up with each reload.
static TABLE: Mutex<(SlotTable, u64)> = Mutex::new((
    SlotTable {
        types: std::collections::BTreeMap::new(),
        entities: std::collections::BTreeMap::new(),
        mods: std::collections::BTreeMap::new(),
    },
    0,
));

pub fn with<R>(f: impl FnOnce(&SlotTable) -> R) -> R {
    f(&TABLE.lock().unwrap_or_else(|p| p.into_inner()).0)
}

/// The count of reloads (the players' inventories are fitted again when it changes).
pub fn generation() -> u64 {
    TABLE.lock().unwrap_or_else(|p| p.into_inner()).1
}

struct Listener;

impl ServerReloadListener for Listener {
    fn prepare(&self, context: &ServerReloadContext) -> Result<Box<dyn ReloadApply>, ReloadResourceError> {
        let files: Vec<DataFile> = context
            .list()
            .filter_map(|id| {
                let text = String::from_utf8_lossy(context.read(id)?).into_owned();
                Some(DataFile {
                    namespace: id.namespace().to_owned(),
                    path: id.path().to_owned(),
                    text,
                })
            })
            .collect();
        // Entity ids and tags stay as they are; `player_slots` resolves them for players.
        let (table, errors) = load(&files, &|e: &str| vec![e.to_owned()]);
        for e in errors {
            eprintln!("curios: a data file was not read: {e}");
        }
        Ok(<dyn ReloadApply>::new(move || {
            let mut t = TABLE.lock().unwrap_or_else(|p| p.into_inner());
            t.0 = table;
            t.1 += 1;
        }))
    }
}

pub fn add_listener(event: &mut AddServerReloadListenersEvent<'_>) {
    let (Ok(id), Ok(converter)) = (Identifier::parse("curios:slots"), FileToIdConverter::json("curios")) else {
        return;
    };
    if let Err(e) = event.listeners.add_listener(id, converter, Arc::new(Listener)) {
        eprintln!("curios: the reload listener was not added: {e:?}");
    }
}

/// The slot types of players, in the order of the screen.
pub fn player_slots(host: &dyn ServerHost) -> Vec<SlotType> {
    with(|table| {
        let mut ids: Vec<&String> = Vec::new();
        for (entity, slots) in &table.entities {
            let fits = match entity.strip_prefix('#') {
                Some(tag) => host.entity_type_in_tag("minecraft:player", tag),
                None => entity == "minecraft:player",
            };
            if fits {
                ids.extend(slots.iter().filter(|s| !ids.contains(s)).collect::<Vec<_>>());
            }
        }
        let mut list: Vec<SlotType> = ids.iter().filter_map(|id| table.types.get(*id).cloned()).collect();
        list.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        list
    })
}

/// A slot type of the table.
pub fn slot_type(id: &str) -> Option<SlotType> {
    with(|t| t.types.get(id).cloned())
}
