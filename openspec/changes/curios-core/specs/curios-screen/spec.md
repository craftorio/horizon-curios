## ADDED Requirements

### Requirement: A Curios screen

The mod SHALL have a screen that shows the player's visible curio slots in a panel to the left of the player's
inventory and hotbar, in the order of their slot types, with the layout and the textures of Curios API: a width of
`14 + 18 × columns`, up to 8 columns, up to 48 slots on a page. The screen SHALL NOT show the armour, the off hand,
the player model or a crafting grid. The server SHALL check every click.

#### Scenario: Only the curio slots and the inventory

- **WHEN** a player with curio slots opens the Curios screen
- **THEN** the screen shows the curio panel, the player's inventory and hotbar, and the button back, and no armour
  slots, no off-hand slot, no player model and no crafting grid

#### Scenario: A ring goes into the ring slot only

- **WHEN** a player with a ring slot and a necklace slot clicks a ring onto the necklace slot
- **THEN** the ring stays on the cursor
- **WHEN** the player clicks it onto the ring slot
- **THEN** the ring is in the ring slot

#### Scenario: Shift-click

- **WHEN** a player shift-clicks a ring in the inventory, and the current page is full but another page has a free
  ring slot
- **THEN** the ring goes into the free ring slot on the other page

### Requirement: Pages, icons and render switches

The screen SHALL have page buttons when the player has more slots than a page holds. An empty slot SHALL show its
slot type's icon, and its tooltip SHALL name the slot type. A slot type with `render_toggle` SHALL have a render
switch on each slot.

#### Scenario: Many slots

- **WHEN** a player with 60 visible slots opens the screen
- **THEN** the screen shows 48 slots and the text "Page 1 / 2", and the next page button shows the other 12

### Requirement: Ways to open the screen

The survival inventory screen SHALL show a Curios button (10 × 10, the sprites of Curios API) at the top left of the
player model while the player has a visible slot. The key "Open/Close Curios Inventory" (default G, category
"Curios") SHALL open the screen, and close it when it is open. The Curios screen SHALL have a button that goes back
to the inventory screen, at the right end of the inventory's label row.

#### Scenario: The key opens and closes

- **WHEN** a player with curio slots presses G in the world
- **THEN** the Curios screen opens
- **WHEN** the player presses G again
- **THEN** the screen closes
