# Tasks: the rest of Curios API

Write `design.md` and the spec deltas before the code. Each task ends with a check, as in `curios-core`.

## 1. Cosmetics and settings

- [ ] 1.1 Cosmetic slots: the switch, the panel, the overlay, drawing the cosmetic item. Check in game.
- [ ] 1.2 The slot config strings. Tests of the parser; check in game that a config slot replaces a data file.
- [ ] 1.3 The client settings of the button and the server menu settings. Check in game for each corner.

## 2. Entities and creative mode

- [ ] 2.1 Curio inventories on non-player entities (attachments on `Holder::Entity`), drops and drawing. Check with
      an armour stand.
- [ ] 2.2 The creative inventory button and the destroy slot (creative only). Check in game.

## 3. API and behaviour

- [ ] 3.1 `on_state_change`, item sync data, the break animation. Tests and a check in game.
- [ ] 3.2 Slot extensions (display stack, slot tooltip).
- [ ] 3.3 The callbacks for modifier changes, drop rule overrides, drops and slot count updates. Tests.

## 4. Game effects

- [ ] 4.1 Fortune, Looting, Mending, Fortune experience. Check in game with test items.
- [ ] 4.2 The ender mask and freeze immunity. Check in game.
- [ ] 4.3 Piglins and powder snow: a native mixin (the owner agreed, 2026-11-29). Check in game.
- [ ] 4.4 `Inventory.contains` and `hasAnyMatching`: a native mixin (the owner agreed, 2026-11-29). Check with a test.

## 5. Data and commands

- [ ] 5.1 The loot function `curios:set_curio_attributes`. Tests of its JSON; check with a loot table.
- [ ] 5.2 The advancement trigger `curios:equip_curio`. Check with a test advancement.
- [ ] 5.3 The selector option and NBT predicates: put off until a data pack needs them (the owner, 2026-11-29).

## 6. Drawing and text

- [ ] 6.1 First-person drawing on the arm and the model helpers. Check in game.
- [ ] 6.2 The 16 other languages of the original; rows in `NOTICE.md`.

## 7. Finish

- [ ] 7.1 `make check` and `openspec validate --all --strict`.
- [ ] 7.2 In game with two players on the dev server, after the owner agrees. Archive this change.
