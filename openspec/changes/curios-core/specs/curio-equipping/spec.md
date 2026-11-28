## ADDED Requirements

### Requirement: Which item goes into which slot

A stack SHALL go into a slot only when the slot is active and one of its validators allows it: `curios:tag` (the
item is in the item tag `curios:<slot>` or `curios:curio`), `curios:all`, `curios:none` (never), or a validator that
another mod registers. The slot `curio` SHALL also take an item that fits another slot of the player and is not in
`curios:generic_exclusions`.

#### Scenario: The tag decides

- **WHEN** a player clicks an item in the tag `curios:belt` onto a belt slot and onto a ring slot
- **THEN** the belt slot takes it and the ring slot does not

### Requirement: Refusals and Curse of Binding

The item's behaviour and the listeners of `mod_slot_will_change` SHALL be able to refuse a change of a slot. A stack
with Curse of Binding SHALL NOT leave a slot, except for a player in creative mode.

#### Scenario: Curse of Binding

- **WHEN** a player in survival mode tries to take a ring with Curse of Binding out of a slot
- **THEN** the ring stays in the slot

### Requirement: Behaviour of worn items

Another mod SHALL be able to give an item behaviour: a tick in an active slot, equip and unequip calls, "can equip"
and "can unequip", a drop rule, default attribute modifiers, equip from use with a sound, and tooltip changes. The
server SHALL call equip and unequip when a slot's item changes, and SHALL then send `mod_slot_changed`.

#### Scenario: Equip from use

- **WHEN** a player right-clicks with an item whose behaviour allows equip from use, and the player has a free slot
  that takes it
- **THEN** the item goes into that slot and the equip sound plays
