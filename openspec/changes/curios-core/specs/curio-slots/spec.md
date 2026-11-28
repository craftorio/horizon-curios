## ADDED Requirements

### Requirement: Slot types from data files in the format of Curios API

The mod SHALL read slot types from `data/<ns>/curios/slots/<id>.json` of all namespaces, the `curios` namespace first
and then the others in the order of their ids. It SHALL merge several files for one slot type with the rules of
Curios API 17.0.2. It SHALL read the data again on `/reload`.

#### Scenario: Two mods add to one slot type

- **WHEN** mod A has `ring.json` with `{"size": 1}` and mod B has `ring.json` with `{"size": 1, "operation": "add"}`
- **THEN** the slot type `ring` has 2 slots

#### Scenario: A file replaces another

- **WHEN** a later file for `ring` has `"replace": true` and `"size": 3`
- **THEN** the slot type `ring` has 3 slots and only that file's validators

### Requirement: The fields of a slot file

A slot file SHALL have the fields of Curios API: `replace`, `order` (default 1000), `size` (default 1), `operation`
(`set`, `add` or `remove`; default `set`), `use_native_gui` (default true), `add_cosmetic` (default false),
`render_toggle` (default true), `icon`, `drop_rule` (default `default`), `validators` (default `["curios:tag"]`) and
`entities`.

#### Scenario: A file with only an order

- **WHEN** a slot file has only `{"order": 5}`
- **THEN** the slot type has 1 slot, the validator `curios:tag`, a render switch and no cosmetic slot

### Requirement: The slot types of the original

The mod SHALL ship the eleven slot types of Curios API with their orders and icons: `curio` (20), `head` (40),
`necklace` (60), `back` (80), `body` (100), `bracelet` (120), `hands` (140), `ring` (160), `belt` (180), `feet` (190)
and `charm` (200), each with the icon `curios:slot/empty_<id>_slot`. It SHALL ship the entity tag
`curios:player_like` with `minecraft:player` and `minecraft:armor_stand`.

#### Scenario: The presets load

- **WHEN** the server loads the data of Curios
- **THEN** it has the eleven slot types with their orders and icons

### Requirement: Default slots for players

The mod SHALL give players, through its data file `data/curios/curios/entities/players.json`, the slots `head`,
`necklace`, `back`, `belt`, `bracelet`, `charm` and two `ring` slots. A data pack SHALL be able to change this.

#### Scenario: A new player has the default slots

- **WHEN** a player joins a world with only Curios
- **THEN** the player has 8 curio slots: head, necklace, back, bracelet, two rings, belt and charm, in this order,
  and the inventory screen shows the Curios button

### Requirement: Entity slots from entities files

The mod SHALL read `data/<ns>/curios/entities/*.json` with the fields `replace`, `entities` (ids or `#tags`) and
`slots` (a slot id, or `{"create": bool, "slot": {…}}`), and give each listed entity type these slots. A slot id
that names no slot type SHALL create one with the defaults, unless `create` is false. An entities file with
`replace: true` SHALL work also for an entity type that has no slots yet. In this change only players get slots.

#### Scenario: A mod gives players two ring slots

- **WHEN** a data pack has an entities file for `minecraft:player` with the slots `ring` and `necklace`, and a slot
  file `ring.json` with `"size": 2`
- **THEN** each player has two ring slots and one necklace slot, in the order ring after necklace
