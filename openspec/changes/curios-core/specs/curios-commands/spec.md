## ADDED Requirements

### Requirement: The /curios command

The mod SHALL have the command `/curios` for operators (permission level 2) with the subcommands of Curios API:
`list`; `set`, `add` and `remove <slot> <player> [amount]` (through one permanent modifier `curios:command`);
`replace <slot> <index> <player> with <item> [count]`; `clear <player> [slot]`; `drop <player> [slot]`;
`reset <player>`. The slot argument SHALL suggest the slot types. The messages SHALL use the lang keys of Curios API.

#### Scenario: Add a slot

- **WHEN** an operator runs `/curios add ring Steve 1`, and Steve has one ring slot
- **THEN** Steve has two ring slots, and the operator sees "1 slots of type ring have been added to Steve"

#### Scenario: Not an operator

- **WHEN** a player who is not an operator runs `/curios list`
- **THEN** the command is refused
