//! The doll of the Curios screen (the change `curios-paperdoll`, design D1 to D3): the container slots of the menu,
//! the fixed place of each slot type on the doll, the extra strip for the other slots, and what the client gets to
//! draw them. No engine types.

use crate::inventory::Inventory;
use serde::{Deserialize, Serialize};

/// The armour slots: container slots 0 to 3 (head, chest, legs, feet).
pub const ARMOUR_SLOTS: usize = 4;
/// The entity slots of the armour in the order of the container slots (head 39 to feet 36).
pub const ARMOUR_ENTITY_SLOTS: [usize; ARMOUR_SLOTS] = [39, 38, 37, 36];
/// The first doll place.
pub const DOLL_FIRST: usize = ARMOUR_SLOTS;
/// The first slot of the extra strip.
pub const STRIP_FIRST: usize = DOLL_FIRST + PLACES.len();
/// The slots of one strip page (the owner's answer to open question 8).
pub const STRIP_SLOTS: usize = 9;
/// The first unused container slot. Nothing backs it, no stack goes in, and it is far outside the window.
pub const UNUSED_FROM: usize = STRIP_FIRST + STRIP_SLOTS;
/// The container slots of the menu type. The engine checks the slots of a mod menu with the rules of a chest of
/// `count / 9` rows, so it is a multiple of 9. `menu::resend` needs one unused slot.
pub const MENU_SLOTS: usize = 27;
const _: () = assert!(MENU_SLOTS.is_multiple_of(9) && MENU_SLOTS > UNUSED_FROM);
/// The slots of the carrier `curios:panel`: the doll places, then the strip page.
pub const CARRIER_SLOTS: usize = PLACES.len() + STRIP_SLOTS;

/// A column of the doll.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Column {
    /// The body: head to feet.
    Left,
    /// The jewellery.
    Right,
}

/// A fixed place on the doll: slot `index` of slot type `slot`, drawn at `row` of `column`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub slot: &'static str,
    pub index: usize,
    pub column: Column,
    pub row: usize,
}

const fn place(slot: &'static str, index: usize, column: Column, row: usize) -> Place {
    Place {
        slot,
        index,
        column,
        row,
    }
}

/// The doll places. Place `k` is container slot `DOLL_FIRST + k`. The order is the `order` of the original's slot
/// files, so a shift-click tries the places as the original tries its slots (design D2).
pub const PLACES: [Place; 11] = [
    place("head", 0, Column::Left, 0),
    place("necklace", 0, Column::Right, 0),
    place("back", 0, Column::Left, 2),
    place("body", 0, Column::Left, 1),
    place("bracelet", 0, Column::Right, 1),
    place("hands", 0, Column::Left, 3),
    place("ring", 0, Column::Right, 2),
    place("ring", 1, Column::Right, 3),
    place("belt", 0, Column::Left, 4),
    place("feet", 0, Column::Left, 5),
    place("charm", 0, Column::Right, 4),
];

/// The state of a doll place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    /// The player has this slot: items go in.
    Open,
    /// The player has no slot of this type, or too few: drawn dimmed with a lock, nothing goes in.
    Locked,
    /// The slot type is not on the screen (`use_native_gui` false) or not in the slot data: not drawn.
    #[default]
    Hidden,
}

/// The state of `place` for `inventory`. `shown` is what the slot data says of the slot type: `Some(use_native_gui)`,
/// or `None` when the slot data does not have it.
pub fn state(inventory: &Inventory, shown: Option<bool>, place: &Place) -> State {
    match inventory.get(place.slot) {
        Some(h) if !h.visible => State::Hidden,
        Some(h) if h.size() > place.index => State::Open,
        Some(_) => State::Locked,
        None if shown == Some(true) => State::Locked,
        None => State::Hidden,
    }
}

/// The number of doll places of slot type `slot` (2 for `ring`).
pub fn doll_count(slot: &str) -> usize {
    PLACES.iter().filter(|p| p.slot == slot).count()
}

/// The visible slots of an inventory, in the order of the screen: (slot type, index), by (`order`, id, index).
pub fn visible(inventory: &Inventory) -> Vec<(String, usize)> {
    inventory
        .handlers
        .iter()
        .filter(|h| h.visible)
        .flat_map(|h| (0..h.size()).map(move |i| (h.id.clone(), i)))
        .collect()
}

/// The extra list: the visible slots that no doll place shows, in the order of `visible`.
pub fn extra(inventory: &Inventory) -> Vec<(String, usize)> {
    visible(inventory)
        .into_iter()
        .filter(|(id, index)| *index >= doll_count(id))
        .collect()
}

/// The strip pages for an extra list of `extra` slots (at least 1).
pub fn pages(extra: usize) -> usize {
    extra.div_ceil(STRIP_SLOTS).max(1)
}

/// The slot behind container slot `container` while strip page `page` is open: (slot type, index). None for an
/// armour slot, an unused slot, a locked or hidden place, and a strip place past the extra list.
pub fn slot_at(inventory: &Inventory, page: usize, container: usize) -> Option<(String, usize)> {
    if (DOLL_FIRST..STRIP_FIRST).contains(&container) {
        let p = &PLACES[container - DOLL_FIRST];
        let h = inventory.get(p.slot)?;
        return (h.visible && h.size() > p.index).then(|| (p.slot.to_owned(), p.index));
    }
    if (STRIP_FIRST..UNUSED_FROM).contains(&container) {
        return extra(inventory)
            .into_iter()
            .nth(page * STRIP_SLOTS + container - STRIP_FIRST);
    }
    None
}

/// Where a slot is on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    /// On the doll, at container slot `container`, on every strip page.
    Doll { container: usize },
    /// In the strip, at container slot `container` of strip page `page`.
    Strip { container: usize, page: usize },
}

/// Where slot `index` of slot type `slot` is. None when the screen does not show it.
pub fn spot_of(inventory: &Inventory, slot: &str, index: usize) -> Option<Spot> {
    let h = inventory.get(slot)?;
    if !h.visible || index >= h.size() {
        return None;
    }
    if let Some(k) = PLACES.iter().position(|p| p.slot == slot && p.index == index) {
        return Some(Spot::Doll {
            container: DOLL_FIRST + k,
        });
    }
    let i = extra(inventory).iter().position(|(id, n)| id == slot && *n == index)?;
    Some(Spot::Strip {
        container: STRIP_FIRST + i % STRIP_SLOTS,
        page: i / STRIP_SLOTS,
    })
}

/// One curio slot of the strip, as the server tells the client.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PageSlot {
    /// The slot type.
    pub id: String,
    pub index: usize,
    /// The icon of an empty slot, a texture path (`curios:slot/empty_ring_slot`).
    pub icon: String,
    /// Whether the slot type has a render switch.
    pub toggle: bool,
    /// Whether the item of the slot is drawn on the player.
    pub render: bool,
    pub active: bool,
}

/// One doll place, as the server tells the client: its slot type and icon, its state, and for an open place the
/// fields of its slot.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct DollEntry {
    pub id: String,
    pub icon: String,
    pub state: State,
    pub toggle: bool,
    pub render: bool,
    pub active: bool,
}

/// What the client needs to draw the screen: the doll places in the order of `PLACES`, the open strip page, and the
/// number of strip pages.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub doll: Vec<DollEntry>,
    pub strip: Vec<PageSlot>,
    pub page: usize,
    pub pages: usize,
}

impl Page {
    /// Whether the screen has a slot to show (the button and the key work only then, open question 9).
    pub fn has_slots(&self) -> bool {
        !self.strip.is_empty() || self.doll.iter().any(|d| d.state == State::Open)
    }

    /// The state of doll place `k` (hidden when the server sent no entry for it).
    pub fn state(&self, k: usize) -> State {
        self.doll.get(k).map_or(State::Hidden, |d| d.state)
    }

    /// Whether container slot `container` takes items in this page (the client's prediction): an armour slot, an
    /// open doll place, or a strip slot that has a slot behind it.
    pub fn takes(&self, container: usize) -> bool {
        match container {
            c if c < DOLL_FIRST => true,
            c if c < STRIP_FIRST => self.state(c - DOLL_FIRST) == State::Open,
            c if c < UNUSED_FROM => c - STRIP_FIRST < self.strip.len(),
            _ => false,
        }
    }
}

fn page_slot(inventory: &Inventory, id: &str, index: usize) -> Option<PageSlot> {
    let h = inventory.get(id)?;
    Some(PageSlot {
        id: id.to_owned(),
        index,
        icon: h.icon.clone(),
        toggle: h.toggle_render,
        render: h.renders.get(index).copied().unwrap_or(true),
        active: h.is_active(index),
    })
}

/// The page that the client draws for strip page `page` of `inventory` (clamped to the last page). `table` gives a
/// slot type of the slot data: (`use_native_gui`, icon); a locked place takes its icon from there.
pub fn page(inventory: &Inventory, page: usize, table: &dyn Fn(&str) -> Option<(bool, String)>) -> Page {
    let extra = extra(inventory);
    let pages = pages(extra.len());
    let page = page.min(pages - 1);
    let doll = PLACES
        .iter()
        .map(|p| {
            let data = table(p.slot);
            let state = state(inventory, data.as_ref().map(|d| d.0), p);
            match page_slot(inventory, p.slot, p.index) {
                Some(s) if state == State::Open => DollEntry {
                    id: s.id,
                    icon: s.icon,
                    state,
                    toggle: s.toggle,
                    render: s.render,
                    active: s.active,
                },
                _ => DollEntry {
                    id: p.slot.to_owned(),
                    icon: data.map(|d| d.1).unwrap_or_default(),
                    state,
                    ..DollEntry::default()
                },
            }
        })
        .collect();
    let strip = extra
        .iter()
        .skip(page * STRIP_SLOTS)
        .take(STRIP_SLOTS)
        .filter_map(|(id, index)| page_slot(inventory, id, *index))
        .collect();
    Page {
        doll,
        strip,
        page,
        pages,
    }
}
