## ADDED Requirements

### Requirement: An entity layer can ask for vanilla's model frame

Horizon SHALL give `BlockEntityDrawContext::model_frame()`. In a mod's entity layer, it SHALL multiply the current
pose by the step from the layer's start frame to the frame in which the engine drew the entity's model: the result
of `base_transform` for the same entity, partial tick and camera. It SHALL return true then. In any other draw it
SHALL change nothing and return false. This is our fork's change, to send upstream; our fork has no OpenSpec, so the
requirement is kept here.

#### Scenario: A swimming player at half the swim amount

- **WHEN** a layer calls `model_frame()` on a player whose swim amount is 0.5
- **THEN** a point drawn at the model's root lands where the engine's model root is, tipped halfway forward

#### Scenario: A layer that does not ask

- **WHEN** a layer does not call `model_frame()`
- **THEN** it draws from the feet, turned with the body, as before this change

#### Scenario: Not in a layer

- **WHEN** a block entity renderer or a render hook calls `model_frame()`
- **THEN** it returns false and the pose stays as it was

### Requirement: The model frame agrees with the model in every draw

The step SHALL come from the same mob, partial tick and camera as the model of that draw: in the world, for the own
player in third person, and for an entity that a screen draws (`DrawContext::entity`). A whole-entity copy drawn by
a mod SHALL give its layers the frame of the copy as the copy is drawn.

#### Scenario: The paperdoll screen

- **WHEN** a screen draws a standing player with a layer that calls `model_frame()`
- **THEN** the layer's geometry lies on the screen's model as it lies on the player in the world

#### Scenario: A copy with the swim cleared

- **WHEN** the engine draws a copy of a swimming player whose swim amount and pose are cleared
- **THEN** the layer's frame is the frame of a standing player
