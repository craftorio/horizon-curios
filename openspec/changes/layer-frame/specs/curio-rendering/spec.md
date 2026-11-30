## ADDED Requirements

### Requirement: Worn items lie with the body

The layer SHALL call each renderer in vanilla's layer frame of the player, in Horizon's axes (+y up, +z to the
front): the bed offset, the entity scale, `LivingEntityRenderer.setupRotations` (sleep, death, the riptide spin,
upside down), `AvatarRenderer.setupRotations` (fall flying, swimming) and the player model's scale 15/16. Where the
render state has no value (the swim amount, the fall flying time, the turn in flight), the layer SHALL take the
pose's full value.

#### Scenario: A sleeping player

- **WHEN** a player who wears a hat lies in a bed
- **THEN** the hat lies on the head, along the bed, as the body does

#### Scenario: A swimming or crawling player

- **WHEN** a player who wears a belt swims in water, or crawls (a Knockout body on the ground)
- **THEN** the belt lies with the body

#### Scenario: A standing player

- **WHEN** a player who wears a hat stands
- **THEN** the hat sits on the head at the model's scale, with no change from before
