## ADDED Requirements

### Requirement: A client that starts to see a player gets that player's curios

When a client starts to see a player (the player joins later, comes into view range, respawns, or comes into the
same dimension), the server SHALL send that client the player's curio inventory with the player's entity id and UUID
on the optional channel `curios:sync`. The client SHALL draw that player's worn items from the synced attachment of
the player when it has one, else from this copy.

#### Scenario: A player joins after another

- **WHEN** player A is online and wears a hat, and player B joins later
- **THEN** B's client draws the hat on A, and A's client draws B's worn items

#### Scenario: A player comes back into view range

- **WHEN** player A wears a hat, goes out of B's view range and comes back
- **THEN** B's client draws the hat on A again

#### Scenario: Respawn and a change of dimension

- **WHEN** player A wears a hat, dies and respawns, or goes to the Nether and back, near player B
- **THEN** B's client draws the hat on A after it sees A again

#### Scenario: A client without Curios

- **WHEN** a client without the mod joins a server with Curios
- **THEN** the server sends it nothing on `curios:sync` and it plays as before

### Requirement: A hitch does not hide the worn items

The client cache of the worn items SHALL keep a player for 20 client ticks after the last frame that drew the player,
or until the player's entity is gone, so that two client ticks with no frame between them do not empty it.

#### Scenario: A stall of the client

- **WHEN** the client stalls for more than 50 ms while it draws a player with worn items
- **THEN** the next frame draws the items
