## MODIFIED Requirements

### Requirement: A Curios screen

The mod SHALL have a paperdoll screen: the player model in the centre, the player's four armour slots in a column
beside it, a fixed place for each of the slot types `head`, `body`, `back`, `hands`, `belt` and `feet` in a column on
the left, and for `necklace`, `bracelet`, `ring` (two places) and `charm` in a column on the right. Under them it SHALL
show the extra strip when the player has a visible curio slot that has no doll place, and at the bottom the player's
inventory and hotbar. The armour slots SHALL be the player's real armour, with the game's rules. The screen SHALL NOT
show the off hand or a crafting grid. The menu SHALL have 27 container slots. The server SHALL check every click.

#### Scenario: The doll of a default player

- **WHEN** a player with the default slots opens the Curios screen
- **THEN** the screen shows the player model, four armour slots, the places head, back, belt, necklace, bracelet,
  two rings and charm as open, the places body, hands and feet as locked, no extra strip, the inventory and hotbar,
  and the button back, and no off-hand slot and no crafting grid

#### Scenario: Armour on the doll

- **WHEN** the player clicks an iron helmet onto the head armour slot
- **THEN** the player wears the helmet, and the vanilla inventory shows it in its head slot
- **WHEN** the player clicks an iron helmet onto the feet armour slot
- **THEN** the helmet stays on the cursor

#### Scenario: A ring goes into a ring place only

- **WHEN** a player with ring slots and a necklace slot clicks a ring onto the necklace place
- **THEN** the ring stays on the cursor
- **WHEN** the player clicks it onto the first ring place
- **THEN** the ring is in ring slot 0

### Requirement: Pages, icons and render switches

The extra strip SHALL hold 9 slots on a page and SHALL have page buttons when the player has more than 9 slots that
have no doll place. The doll places SHALL stay the same on every page. An empty doll place or strip slot SHALL show
its slot type's icon, and an empty armour slot vanilla's armour icon. The tooltip of an empty open place SHALL name the
slot type. A slot type with `render_toggle` SHALL have a render switch on each of its open places and strip slots.

#### Scenario: Many rings

- **WHEN** a player with 12 ring slots opens the screen
- **THEN** rings 0 and 1 are on the doll, and the strip shows "Other slots", rings 2 to 10 and page buttons
- **WHEN** the player clicks the next page button
- **THEN** the strip shows ring 11, and the doll is the same

#### Scenario: A slot type of another mod

- **WHEN** a data pack of another mod adds the slot type `wing` (`data/example/curios/slots/wing.json`) and gives the
  player one slot of it
- **THEN** the slot is in the extra strip, with the icon of its slot type

## ADDED Requirements

### Requirement: Locked doll places

A doll place whose slot type the player has no slot of (no slot of that type, or fewer slots than the index of the
place) SHALL be drawn dimmed with a lock and SHALL take no item. Its tooltip SHALL name the slot type and say that the
player has no slot of it, in en, ru and uk. A doll place whose slot type is not shown on the screen
(`use_native_gui` false) or not in the slot data SHALL not be drawn.

#### Scenario: One ring slot

- **WHEN** a player with one ring slot opens the screen
- **THEN** the first ring place is open and the second ring place is locked
- **WHEN** the player clicks a ring onto the second ring place
- **THEN** the ring stays on the cursor, and the server's inventory does not change

#### Scenario: The tooltip of a locked place

- **WHEN** a player with no `feet` slot points at the feet place, in Russian
- **THEN** the tooltip says the slot name, "Слот неактивен" and the hint line "В игре пока нет вещей для этого слота" (the game has no items for this slot type yet)

#### Scenario: A slot comes later

- **WHEN** a player with one ring slot equips an item that gives one more ring slot, and opens the screen again
- **THEN** the second ring place is open

### Requirement: Shift-click order

A shift-click of a stack from the player's inventory or hotbar SHALL try, in this order: the armour slot that takes
it, the doll places in the order head, necklace, back, body, bracelet, hands, ring, ring, belt, feet, charm, then the
slots of the open strip page. A shift-click from an armour slot, a doll place or a strip slot SHALL move the stack into
the inventory, hotbar end first.

#### Scenario: Armour first

- **WHEN** a player with a free head armour slot and a free `head` curio slot shift-clicks a carved pumpkin that is
  tagged `#curios:head`
- **THEN** the pumpkin goes onto the head armour slot
- **WHEN** the player shift-clicks a second such pumpkin
- **THEN** it goes into the `head` curio place

#### Scenario: Doll before strip

- **WHEN** a player with 3 ring slots, all empty, shift-clicks a stack of 1 ring
- **THEN** the ring goes into ring slot 0 on the doll, not into the strip

### Requirement: The screen fits the window

The screen SHALL use the tall layout (the inventory under the doll) when its height fits the window's GUI height,
and else the side layout (the inventory and the hotbar to the right of the doll). When the window size is not known,
it SHALL use the tall layout. Both layouts SHALL show the same slots. The tall layout SHALL fit a window of
480 × 270 GUI pixels (GUI scale 4 on 1920 × 1080) with and without the extra strip.

#### Scenario: GUI scale 4 on 1080p

- **WHEN** a player with a 1920 × 1080 window at GUI scale 4 and 12 ring slots opens the screen
- **THEN** the tall layout shows, and every slot, the model and the buttons are inside the window

#### Scenario: A small window

- **WHEN** a player with a window of 426 × 240 GUI pixels and 12 ring slots opens the screen
- **THEN** the side layout shows: the inventory and the hotbar are to the right of the doll and the strip, and every
  slot is inside the window
