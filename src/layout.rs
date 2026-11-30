//! The places of the Curios screen (the change `curios-paperdoll`, design D6), in GUI pixels from the screen's top
//! left. Two layouts: tall (the inventory under the doll) and side (the inventory to the right of the doll), chosen
//! by the window's GUI height. "Slot" is the top left of the item; its frame is 1 pixel around it. No engine types.

use crate::doll::{ARMOUR_SLOTS, Column, DOLL_FIRST, MENU_SLOTS, PLACES, STRIP_FIRST, STRIP_SLOTS};

/// The slot pitch.
pub const PITCH: f32 = 18.0;
/// The width of the doll window and of the inventory window (vanilla's).
pub const WIDTH: f32 = 176.0;
/// The doll part: from the top to the end of the model box.
pub const DOLL_HEIGHT: f32 = 118.0;
/// The extra strip under the doll: its label, the page buttons and one row of slots.
pub const STRIP_HEIGHT: f32 = 34.0;
/// The player part of vanilla's chest window (`generic_54`, from v = 126): the label, 3 rows and the hotbar.
pub const INVENTORY_PART: f32 = 96.0;
/// The top edge of vanilla's chest window, over the inventory part in the side layout.
pub const TOP_EDGE: f32 = 7.0;
/// The bottom edge of the doll window in the side layout.
pub const BOTTOM_EDGE: f32 = 6.0;
/// The room between the two windows of the side layout.
pub const GAP: f32 = 4.0;
/// Where an unused or hidden slot goes: far outside the window.
pub const UNUSED: [f32; 2] = [-10000.0, -10000.0];
/// The column of the body places, of the armour, and of the jewellery places.
const LEFT_X: f32 = 8.0;
const ARMOUR_X: f32 = 30.0;
const RIGHT_X: f32 = 152.0;
/// The model's box (x0, y0, x1, y1).
pub const MODEL: [f32; 4] = [50.0, 8.0, 148.0, 116.0];
/// GUI pixels per block of the model: the player is about 85 pixels high (vanilla's 30 makes about 60).
pub const MODEL_SCALE: f32 = 45.0;

/// The two layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Tall,
    Side,
}

/// The places of a screen: the kind, whether the extra strip shows, whether it has page buttons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    pub kind: Kind,
    pub strip: bool,
    pub pages: bool,
}

impl Layout {
    /// The layout for a window of `gui` GUI pixels: tall where it fits, else side. Tall when the size is not known.
    pub fn choose(strip: bool, pages: bool, gui: Option<[f32; 2]>) -> Layout {
        let tall = Layout {
            kind: Kind::Tall,
            strip,
            pages,
        };
        let [w, h] = tall.size();
        match gui {
            Some([gw, gh]) if w > gw || h > gh => Layout {
                kind: Kind::Side,
                ..tall
            },
            _ => tall,
        }
    }

    /// The height of the doll and the strip.
    pub fn top_height(&self) -> f32 {
        DOLL_HEIGHT + if self.strip { STRIP_HEIGHT } else { 0.0 }
    }

    pub fn size(&self) -> [f32; 2] {
        match self.kind {
            Kind::Tall => [WIDTH, self.top_height() + INVENTORY_PART],
            Kind::Side => [
                WIDTH + GAP + WIDTH,
                (self.top_height() + BOTTOM_EDGE).max(TOP_EDGE + INVENTORY_PART),
            ],
        }
    }

    /// The doll window (with the strip): `[x, y, w, h]`. In the tall layout it is the whole screen; the inventory
    /// part is drawn over its bottom.
    pub fn doll_window(&self) -> [f32; 4] {
        match self.kind {
            Kind::Tall => [0.0, 0.0, WIDTH, self.size()[1]],
            Kind::Side => [0.0, 0.0, WIDTH, self.top_height() + BOTTOM_EDGE],
        }
    }

    /// The top left of the inventory part (vanilla's player part of `generic_54`).
    pub fn inventory_part(&self) -> [f32; 2] {
        match self.kind {
            Kind::Tall => [0.0, self.top_height()],
            Kind::Side => [WIDTH + GAP, TOP_EDGE],
        }
    }

    /// The first slot of the player's inventory (the hotbar is 58 lower).
    pub fn inventory(&self) -> [f32; 2] {
        let [x, y] = self.inventory_part();
        [x + 8.0, y + 15.0]
    }

    /// The label "Inventory".
    pub fn inventory_label(&self) -> [f32; 2] {
        let [x, y] = self.inventory_part();
        [x + 8.0, y + 3.0]
    }

    /// The Curios button of this screen, which goes back to the inventory, 10 × 10: 2 pixels inside the top left
    /// corner of the model box, where vanilla's inventory has it (`INVENTORY_BUTTON` is 2 pixels inside the corner
    /// of vanilla's preview box), so the button does not jump when the screens switch. Same in both layouts.
    pub fn back_button(&self) -> [f32; 4] {
        [MODEL[0] + 2.0, MODEL[1] + 2.0, 10.0, 10.0]
    }

    /// Armour slot `k` (0 head to 3 feet).
    pub fn armour(&self, k: usize) -> [f32; 2] {
        [ARMOUR_X, 8.0 + PITCH * k as f32]
    }

    /// Doll place `k` (`PLACES[k]`).
    pub fn place(&self, k: usize) -> [f32; 2] {
        let p = &PLACES[k];
        let x = match p.column {
            Column::Left => LEFT_X,
            Column::Right => RIGHT_X,
        };
        [x, 8.0 + PITCH * p.row as f32]
    }

    /// Strip slot `i`.
    pub fn strip_slot(&self, i: usize) -> [f32; 2] {
        [8.0 + PITCH * i as f32, DOLL_HEIGHT + 14.0]
    }

    /// The label "Other slots".
    pub fn strip_label(&self) -> [f32; 2] {
        [8.0, DOLL_HEIGHT + 3.0]
    }

    /// The page buttons (11 × 12): the previous one and the next one, at the right end of the strip's label row.
    pub fn page_buttons(&self) -> [[f32; 4]; 2] {
        let y = DOLL_HEIGHT;
        [[146.0, y, 11.0, 12.0], [157.0, y, 11.0, 12.0]]
    }

    /// The render switch of a slot at `at`: 8 × 8 at its `x + 12, y − 1`.
    pub fn render_switch(at: [f32; 2]) -> [f32; 4] {
        [at[0] + 12.0, at[1] - 1.0, 8.0, 8.0]
    }

    /// The place of container slot `c`, whether or not it shows.
    pub fn container(&self, c: usize) -> [f32; 2] {
        match c {
            c if c < DOLL_FIRST => self.armour(c),
            c if c < STRIP_FIRST => self.place(c - DOLL_FIRST),
            c if c < STRIP_FIRST + STRIP_SLOTS => self.strip_slot(c - STRIP_FIRST),
            _ => UNUSED,
        }
    }

    /// Every slot of the menu type, in its order. `shown(c)` says whether container slot `c` shows; the engine wants
    /// a place for every slot, so the others go far outside the window.
    pub fn menu_slots(&self, shown: &dyn Fn(usize) -> bool) -> Vec<Option<[f32; 2]>> {
        (0..MENU_SLOTS)
            .map(|c| {
                let strip = (STRIP_FIRST..STRIP_FIRST + STRIP_SLOTS).contains(&c);
                let on = c < ARMOUR_SLOTS || (shown(c) && (!strip || self.strip));
                Some(if on { self.container(c) } else { UNUSED })
            })
            .collect()
    }
}

/// The Curios button on the survival inventory screen: 10 × 10 at the original's default corner (top left of the
/// player model), from the inventory window's top left.
pub const INVENTORY_BUTTON: [f32; 4] = [28.0, 10.0, 10.0, 10.0];

/// Whether `[x, y]` is in `rect`.
pub fn inside(rect: [f32; 4], [x, y]: [f32; 2]) -> bool {
    x >= rect[0] && y >= rect[1] && x < rect[0] + rect[2] && y < rect[1] + rect[3]
}
