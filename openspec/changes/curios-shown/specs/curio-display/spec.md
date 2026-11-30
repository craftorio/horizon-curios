## ADDED Requirements

### Requirement: A mod shows worn items on an entity

The API SHALL let a mod give a non-player entity a shown set: stacks, each with a slot context and a render switch.
Curios SHALL draw the shown set on the entity with the renderers that mods registered, with the same rules as for a
player. The shown set SHALL be saved with the entity and synced to every client that sees it. It SHALL NOT tick, give
modifiers, or drop.

#### Scenario: A shown ring on a mannequin

- **WHEN** a mod sets a shown set with a Paper Curios ring in `ring` index 0 on a mannequin
- **THEN** every client near the mannequin draws the ring on its hand, also after a restart of the server

#### Scenario: The set changes

- **WHEN** the mod sets the shown set again without the ring
- **THEN** the ring is no longer drawn

#### Scenario: Render switch off

- **WHEN** a shown stack has its render switch off
- **THEN** it is not drawn

### Requirement: The layer draws on every living entity type

The Curios layer SHALL go on the player models and on every living entity type that takes layers, as in the original.

#### Scenario: A skeleton with a shown set

- **WHEN** a mod sets a shown set on a skeleton
- **THEN** the skeleton draws it

### Requirement: A mod draws the worn items of an entity in its own frame

The client API SHALL draw, for an entity id, what the layer would draw for it, in the frame and with the posed parts
that the caller gives.

#### Scenario: A copy in the arms

- **WHEN** a mod draws a copy of a hidden player and calls the draw for the player's entity id
- **THEN** the player's worn items show on the copy

### Requirement: The death record

On a player's death, Curios SHALL keep a record of the curios it put into the drops: each stack with its slot context
and render switch. A later listener of the same event SHALL be able to read it. Curios SHALL clear it at the next
server tick.

#### Scenario: Read in a later listener

- **WHEN** a player with a ring and a belt dies, and a listener with a lower priority reads the record
- **THEN** it gets the ring and the belt with their slots

### Requirement: The death rules without a drops event

The API SHALL apply the death rules to a player's curios on request, empty the slots, and return the dropped stacks.

#### Scenario: keep_curios on

- **WHEN** `keep_curios` is `on` and a mod asks for the death rules
- **THEN** no stack comes back and the slots keep their items

### Requirement: A checked equip

The API SHALL put a stack into a player's curio slot only when the slot exists, is active and empty, and the stack is
valid there; else it SHALL give the stack back.

#### Scenario: A ring into a full ring slot

- **WHEN** a mod tries to equip a ring into a ring slot that holds a ring
- **THEN** the call gives the ring back and the slot does not change
