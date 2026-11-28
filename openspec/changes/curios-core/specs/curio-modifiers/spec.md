## ADDED Requirements

### Requirement: The component curios:attribute_modifiers

The mod SHALL have the data component `curios:attribute_modifiers` with the JSON of Curios API: a list of entries
(`type`, `id`, `amount`, `operation`, `slot`), or `{"modifiers": […], "show_in_tooltip": bool}`. While a stack is in
an active slot that an entry's `slot` predicate matches, the player SHALL have that entry's attribute modifier, with
the id `<id>/<slot>/<index>`. The player SHALL lose it when the stack leaves the slot.

#### Scenario: A ring gives health

- **WHEN** a player puts on a ring whose component adds 4 to `minecraft:max_health` for the slot `ring`
- **THEN** the player has 4 more maximum health
- **WHEN** the player takes the ring off
- **THEN** the player has the old maximum health

#### Scenario: Modifiers come back after a respawn

- **WHEN** a player with that ring dies with `keepInventory` on and respawns
- **THEN** the player has the 4 more maximum health again

### Requirement: Modifiers that change slot counts

An entry of `curios:attribute_modifiers` with a `type` of `curios:<slot>` SHALL change the count of that slot type,
not an attribute. Such a modifier on vanilla equipment SHALL count too.

#### Scenario: A helmet gives a ring slot

- **WHEN** a player with one ring slot puts on a helmet whose modifiers add 1 to `curios:ring`
- **THEN** the player has two ring slots until the helmet comes off

### Requirement: Tooltips of curio items

The tooltip of an item that fits a curio slot SHALL have the line "Slot:" with the names of its slot types, with the
rules of Curios API. For each slot type with modifiers it SHALL have a line "When worn as …" and the modifier lines.
The text SHALL be in en, ru and uk.

#### Scenario: The slot line

- **WHEN** a player looks at the tooltip of an item in the tag `curios:ring`
- **THEN** the tooltip has the line "Slot: Ring"
