//! All the data files together: the table of slot types and the slots of each entity type
//! (`CuriosSlotResources.populateData`).

use super::{Builder, EntitiesEntry, SlotEntry, SlotType};
use std::collections::{BTreeMap, BTreeSet};

/// A data file under `data/<namespace>/curios/`: its path there without `.json` (`slots/ring`,
/// `entities/players`), and its text.
#[derive(Clone, Debug)]
pub struct DataFile {
    pub namespace: String,
    pub path: String,
    pub text: String,
}

/// The slot types, the slots of each entity type in the order the files gave them, and the namespaces that
/// declared each slot type (for `/curios list`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SlotTable {
    pub types: BTreeMap<String, SlotType>,
    pub entities: BTreeMap<String, Vec<String>>,
    pub mods: BTreeMap<String, BTreeSet<String>>,
}

impl SlotTable {
    /// The slot types of an entity type, sorted by order and then by id, as the screen shows them.
    pub fn of_entity(&self, entity: &str) -> Vec<&SlotType> {
        let mut list: Vec<&SlotType> = self
            .entities
            .get(entity)
            .into_iter()
            .flatten()
            .filter_map(|id| self.types.get(id))
            .collect();
        list.sort_by(|a, b| a.order.cmp(&b.order).then_with(|| a.id.cmp(&b.id)));
        list
    }
}

/// The order of the files: the namespace `curios` first, then by namespace and path.
fn sorted(files: &[DataFile]) -> Vec<&DataFile> {
    let mut list: Vec<&DataFile> = files.iter().collect();
    list.sort_by(|a, b| {
        let key = |f: &DataFile| (f.namespace != "curios", f.namespace.clone(), f.path.clone());
        key(a).cmp(&key(b))
    });
    list
}

fn add(map: &mut BTreeMap<String, Vec<String>>, entity: &str, slot: &str) {
    let list = map.entry(entity.to_owned()).or_default();
    if !list.iter().any(|s| s == slot) {
        list.push(slot.to_owned());
    }
}

/// Reads the files. `entities` turns an entity id or a `#tag` into entity type ids. The errors name each file
/// that could not be read; the other files still count.
pub fn load(files: &[DataFile], entities: &dyn Fn(&str) -> Vec<String>) -> (SlotTable, Vec<String>) {
    let mut builders: BTreeMap<String, Builder> = BTreeMap::new();
    let mut table = SlotTable::default();
    let mut errors = Vec::new();
    let files = sorted(files);
    for file in &files {
        let Some(id) = file.path.strip_prefix("slots/") else {
            continue;
        };
        let entry: SlotEntry = match serde_json::from_str(&file.text) {
            Ok(e) => e,
            Err(e) => {
                errors.push(format!("{}:curios/{}.json: {e}", file.namespace, file.path));
                continue;
            }
        };
        for entity in entry.entities.iter().flatten().flat_map(|e| entities(e)) {
            add(&mut table.entities, &entity, id);
        }
        builders
            .entry(id.to_owned())
            .or_insert_with(|| Builder::new(id))
            .apply(&entry);
        table
            .mods
            .entry(id.to_owned())
            .or_default()
            .insert(file.namespace.clone());
    }
    for file in &files {
        if !file.path.starts_with("entities/") {
            continue;
        }
        let entry: EntitiesEntry = match serde_json::from_str(&file.text) {
            Ok(e) => e,
            Err(e) => {
                errors.push(format!("{}:curios/{}.json: {e}", file.namespace, file.path));
                continue;
            }
        };
        for entity in entry.entities.iter().flat_map(|e| entities(e)) {
            // The original crashes here for an entity with no slots yet; we start an empty list.
            if entry.replace {
                table.entities.insert(entity.clone(), Vec::new());
            }
            for slot in &entry.slots {
                let (create, fields) = slot.parts();
                let Some(key) = fields.id.clone().filter(|k| !k.is_empty()) else {
                    continue;
                };
                if create && !builders.contains_key(&key) {
                    let mut builder = Builder::new(&key);
                    builder.apply(&fields);
                    builders.insert(key.clone(), builder);
                }
                if builders.contains_key(&key) {
                    add(&mut table.entities, &entity, &key);
                }
            }
        }
        table
            .mods
            .entry(file.path.trim_start_matches("entities/").to_owned())
            .or_default()
            .insert(file.namespace.clone());
    }
    table.types = builders.iter().map(|(id, b)| (id.clone(), b.build())).collect();
    (table, errors)
}
