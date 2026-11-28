## ADDED Requirements

### Requirement: Mods draw worn items on the player

Another mod SHALL be able to register a renderer for an item. The client SHALL call it for each worn stack of that
item whose slot's render switch is on, on each player that it draws, with the posed parts of the player model. The
render switch SHALL be saved and synced, so that all players see the same.

#### Scenario: The render switch

- **WHEN** player A turns off the render switch of a slot whose item has a renderer
- **THEN** neither A nor another player sees that item on A
