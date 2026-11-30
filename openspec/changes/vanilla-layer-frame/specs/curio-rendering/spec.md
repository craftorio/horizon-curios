## MODIFIED Requirements

### Requirement: Worn items lie with the body

The layer SHALL call each renderer in vanilla's model frame of the entity, as Horizon gives it
(`draw.model_frame()`): the pose that `LivingEntityRenderer` draws the model and its layers in, after the bed
offset, the entity scale, `setupRotations`, the flip and the renderer's scale. Curios SHALL NOT compute any part of
this frame itself. The worn items SHALL follow every turn of the body that vanilla's model follows, eased as the
model is eased.

#### Scenario: A sleeping player

- **WHEN** a player who wears a hat lies in a bed
- **THEN** the hat lies on the head, along the bed, as the body does

#### Scenario: A swimming or crawling player

- **WHEN** a player who wears a belt swims in water, or crawls (a Knockout body on the ground)
- **THEN** the belt lies with the body

#### Scenario: From swimming to walking

- **WHEN** a player who wears a belt stops swimming and walks on
- **THEN** the belt stays on the body in each frame while the body turns upright, and it does not jump in the air

#### Scenario: The start of a swim or of a flight

- **WHEN** a player starts to swim, starts to crawl under a trapdoor, falls down in a Knockout fall, or opens an
  elytra
- **THEN** the worn items tip over together with the body, not before it

#### Scenario: Other turns of the body

- **WHEN** a player who wears items dies, spins with a riptide trident, is named Dinnerbone, shakes in powder snow,
  or has a `minecraft:scale` other than 1
- **THEN** the items stay on the body, as vanilla's armour does

#### Scenario: A standing player

- **WHEN** a player who wears a hat stands
- **THEN** the hat sits on the head at the model's scale, with no change from before

## ADDED Requirements

### Requirement: A renderer draws in the model's axes

A `CurioRenderer` SHALL get the draw in the model's own frame, as Java's `ICurioRenderer.render` gets the pose
stack: +y down, the front towards -z, the origin at the model's root, in blocks, with the model scale in. The posed
parts given to it SHALL be in the same frame, so that `draw.model_part` of a tree posed from them lies on the body
with no more steps.

#### Scenario: A box on the body part

- **WHEN** a renderer copies the body's pose from the posed parts onto its own model tree and draws it with
  `model_part`, with no other step
- **THEN** the tree lies on the player's body, also in the paperdoll screen

#### Scenario: Paper Curios in every pose

- **WHEN** a player wears the Paper Curios set and swims, walks, flies with an elytra and lies in a bed
- **THEN** each paper item stays on its body part in each pose and in each change between them
