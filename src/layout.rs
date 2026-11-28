//! The Curios screen (`CuriosMenu`, `CuriosScreen`): the curio panel on the left, then a copy of the survival
//! inventory without its crafting grid (spike 1.2). All places are GUI pixels from the screen's top left, which is
//! the panel's left edge. No engine types.

use serde::{Deserialize, Serialize};

/// Curio slots on one page (the original's `maxSlotsPerPage`).
pub const PAGE_SLOTS: usize = 48;
/// The container slots of the menu type: a page of curio slots, the armour (feet to head), the off hand and one
/// unused slot. The curio slots come first, so that a shift-click from the inventory tries them first, as the
/// original does for curios. The count must be a multiple of 9: the engine checks the slots of a mod menu with the
/// rules of a chest of `count / 9` rows, and with 53 slots it refused every hotbar slot but the first.
pub const MENU_SLOTS: usize = 54;
/// The unused slot that makes `MENU_SLOTS` a multiple of 9. Nothing backs it, and it is far outside the window.
pub const PAD: usize = PAGE_SLOTS + 5;
/// The first curio slot in the menu.
pub const CURIOS: usize = 0;
/// The first armour slot in the menu (the feet); the off hand is `ARMOUR + 4`.
pub const ARMOUR: usize = PAGE_SLOTS;
/// The off hand in the menu.
pub const OFF_HAND: usize = PAGE_SLOTS + 4;
/// The original's `minimumColumns`.
pub const MIN_COLUMNS: usize = 1;
/// Where an unused slot goes: far outside the window.
pub const UNUSED: [f32; 2] = [-10000.0, -10000.0];
/// The vanilla inventory window.
pub const INVENTORY_SIZE: [f32; 2] = [176.0, 166.0];

/// One curio slot of the page, as the server tells the client in the menu's extra data.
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

/// What the client needs to draw the screen: the page and its slots.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub page: usize,
    pub pages: usize,
    pub slots: Vec<PageSlot>,
}

/// The columns of a page of `n` slots: `clamp(ceil(n / 8), min(n, MIN_COLUMNS), 8)`.
pub fn columns(n: usize) -> usize {
    n.div_ceil(8).clamp(n.min(MIN_COLUMNS), 8)
}

/// The number of pages for `visible` slots (at least 1).
pub fn pages(visible: usize) -> usize {
    visible.div_ceil(PAGE_SLOTS).max(1)
}

/// The places of a page with `n` slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub n: usize,
    pub columns: usize,
    pub several_pages: bool,
}

impl Layout {
    pub fn new(n: usize, pages: usize) -> Layout {
        Layout {
            n,
            columns: columns(n),
            several_pages: pages > 1,
        }
    }

    /// The panel's width: `14 + 18 × columns` (the original's `panelWidth`), 0 with no slots.
    pub fn panel_width(&self) -> f32 {
        if self.n == 0 {
            0.0
        } else {
            14.0 + 18.0 * self.columns as f32
        }
    }

    /// Where the vanilla inventory window starts (the original's `leftPos`).
    pub fn left(&self) -> f32 {
        if self.n == 0 { 0.0 } else { self.panel_width() + 1.0 }
    }

    /// The first row's y: 8, and 8 more when there are page buttons.
    pub fn top(&self) -> f32 {
        if self.several_pages { 16.0 } else { 8.0 }
    }

    /// The rows of the panel.
    pub fn rows(&self) -> usize {
        if self.columns == 0 {
            0
        } else {
            self.n.div_ceil(self.columns)
        }
    }

    /// Curio slot `i` of the page: its item's top left. Row by row, as the original.
    pub fn slot(&self, i: usize) -> [f32; 2] {
        let (c, r) = (i % self.columns.max(1), i / self.columns.max(1));
        [8.0 + 18.0 * c as f32, self.top() + 18.0 * r as f32]
    }

    /// The panel's height, with its bottom edge: `7 + rows × 18` (8 more with pages) and 7.
    pub fn panel_height(&self) -> f32 {
        if self.n == 0 {
            return 0.0;
        }
        7.0 + 18.0 * self.rows() as f32 + if self.several_pages { 8.0 } else { 0.0 } + 7.0
    }

    pub fn size(&self) -> [f32; 2] {
        [
            self.left() + INVENTORY_SIZE[0],
            INVENTORY_SIZE[1].max(self.panel_height()),
        ]
    }

    /// Armour slot `k` of the menu (0 is the feet, 3 the head), as vanilla's: head at the top.
    pub fn armour(&self, k: usize) -> [f32; 2] {
        [self.left() + 8.0, 8.0 + 18.0 * (3 - k.min(3)) as f32]
    }

    pub fn off_hand(&self) -> [f32; 2] {
        [self.left() + 77.0, 62.0]
    }

    /// The first slot of the player's inventory (the hotbar is 58 lower).
    pub fn inventory(&self) -> [f32; 2] {
        [self.left() + 8.0, 84.0]
    }

    /// The render switch of curio slot `i`: 8 × 8 at the slot's `x + 12, y − 1`.
    pub fn render_switch(&self, i: usize) -> [f32; 4] {
        let [x, y] = self.slot(i);
        [x + 12.0, y - 1.0, 8.0, 8.0]
    }

    /// The page buttons (11 × 12): the previous one and the next one, at the original's `leftPos − 28` and
    /// `leftPos − 17`, `topPos + 2`.
    pub fn page_buttons(&self) -> [[f32; 4]; 2] {
        let l = self.left();
        [[l - 28.0, 2.0, 11.0, 12.0], [l - 17.0, 2.0, 11.0, 12.0]]
    }

    /// The Curios button of this screen, which goes back to the inventory: the original's place on the survival
    /// inventory (top left corner of the player model), 10 × 10.
    pub fn back_button(&self) -> [f32; 4] {
        [self.left() + 28.0, 10.0, 10.0, 10.0]
    }

    /// Every slot of the menu type, in its order: the page, the armour (feet to head), the off hand. The engine wants
    /// a place for every slot; the curio slots that the page does not use go far outside the window.
    pub fn menu_slots(&self) -> Vec<Option<[f32; 2]>> {
        let mut out: Vec<Option<[f32; 2]>> = (0..PAGE_SLOTS)
            .map(|i| Some(if i < self.n { self.slot(i) } else { UNUSED }))
            .collect();
        out.extend((0..4).map(|k| Some(self.armour(k))));
        out.push(Some(self.off_hand()));
        out.push(Some(UNUSED));
        out
    }
}

/// The Curios button on the survival inventory screen: 10 × 10 at the original's default corner (top left of the
/// player model), from the inventory window's top left.
pub const INVENTORY_BUTTON: [f32; 4] = [28.0, 10.0, 10.0, 10.0];

/// Whether `[x, y]` is in `rect`.
pub fn inside(rect: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x >= rect[0] && y >= rect[1] && x < rect[0] + rect[2] && y < rect[1] + rect[3]
}
