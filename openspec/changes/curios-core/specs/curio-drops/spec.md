## ADDED Requirements

### Requirement: Drop rules on death

When a player who is not a spectator dies, the mod SHALL take the rule of each curio stack from the item's behaviour,
else from its slot type's `drop_rule`. `always_keep` SHALL keep the stack in the slot. `default` SHALL keep it when
the server setting `keepCurios` is `on`, or when it is `default` and the game rule `keepInventory` is true. Else the
mod SHALL empty the slot and add the stack to the death drops.

#### Scenario: A ring drops

- **WHEN** a player with a ring in a slot dies and `keepInventory` is false
- **THEN** the ring is in the death drops, and the slot is empty after respawn

#### Scenario: keepInventory

- **WHEN** a player with a ring in a slot dies and `keepInventory` is true
- **THEN** the ring is in the slot after respawn

### Requirement: Stacks that do not drop

A stack whose rule is `destroy`, or that has Curse of Vanishing, SHALL be removed and SHALL NOT drop.

#### Scenario: Curse of Vanishing

- **WHEN** a player with a ring with Curse of Vanishing dies and `keepInventory` is false
- **THEN** the ring is not in the drops and not in the slot after respawn

### Requirement: Knockout takes the drops into the body

The death listener SHALL run before Knockout's, so that Knockout takes the curio stacks into the body. When another
listener cancels the drops, the curio stacks are lost, as in the original.

#### Scenario: A ring goes into the body

- **WHEN** a player with a ring in a slot dies, `keepInventory` is false, and Knockout is installed
- **THEN** the ring is in the player's body

#### Scenario: Cancelled drops

- **WHEN** another mod cancels the death drops of a player with a ring
- **THEN** the ring is neither in the slot after respawn nor on the ground, as in the original
