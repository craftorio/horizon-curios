## ADDED Requirements

### Requirement: A Rust API for other native mods

The root crate SHALL be a library that another native mod uses after it declares `curios = "^0.1"` in its
`horizon-mod.toml`. The API SHALL give: the slot types of an entity; the equipped stacks and a search for them; a
write to a slot; slot count modifiers; the registries of item behaviour, validators and renderers. Each public item
SHALL have a doc comment. State that two mods share SHALL live in the engine (the attachment, tags, components).

#### Scenario: Another mod finds a worn item

- **WHEN** a mod that depends on Curios asks whether a player wears an item in the tag `curios:ring`
- **THEN** it gets the slot and the stack of each such item
