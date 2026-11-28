## ADDED Requirements

### Requirement: Each player has a saved and synced curio inventory

Each player SHALL have a curio inventory: for each of their slot types, the stacks, the cosmetic stacks, the render
switches, the active states and the slot count modifiers. The server SHALL save it with the player. The server SHALL
send it to the player and to each player who sees them, after each change. The inventory SHALL go with the player
through death and respawn and through a return from the End.

#### Scenario: Items stay after a restart

- **WHEN** a player puts a ring into a ring slot and the server restarts
- **THEN** the player has the same ring in the same slot

#### Scenario: Another player sees the change

- **WHEN** player A puts an item into a slot while player B looks at A
- **THEN** B's client has A's new stack within one tick

### Requirement: Slot counts follow modifiers

The number of slots of a slot type SHALL be the base size changed by the modifiers of the pseudo attribute
`curios:<slot>`, with the formula of Curios API 17.0.2, and at least 0. When a slot goes, its item (also a cosmetic
item) SHALL go into the player's inventory, or fall on the ground when the inventory is full. No item SHALL be lost.

#### Scenario: A slot goes while it holds an item

- **WHEN** a player has two ring slots with a ring in the second, and a modifier takes one ring slot away
- **THEN** the player has one ring slot and the second ring is in the player's inventory

### Requirement: The slots are item places

Each curio slot SHALL be an item place of the engine (`ItemPlace::Mod` with the provider `curios:slot`). A read or a
write through it SHALL follow the same rules as a click in the screen.

#### Scenario: A mod puts an item into a slot

- **WHEN** another mod inserts a ring into the place of a player's ring slot
- **THEN** the ring is in the slot, and an item that the slot does not take is refused
