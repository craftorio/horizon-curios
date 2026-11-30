# Curios: the paperdoll screen

## Why

The Curios screen of `curios-core` is the original's column of slots next to the inventory. It does not show where an
item is worn, and the armour is on another screen. The owner wants a "paperdoll" screen, as in Diablo and Path of
Exile: the player model in the centre, the armour next to it, and each kind of curio at its own fixed place around it
(the owner's decision, 2026-11-30).

This change builds on `curios-core` (approved 2026-11-29, not archived yet). It changes only the screen. The slot
data, the inventory, the rules, the drops, the commands and the API stay as they are.

## What changes

- **The layout** (the owner's decision, 2026-11-30). One window, 176 pixels wide:
  - the top part, "the doll": the player model in the centre; the four armour slots in a column beside it; the curio
    places of the body in a column on the left (head, body, back, hands, belt, feet); the jewellery places in a
    column on the right (necklace, bracelet, two rings, charm);
  - under the doll, "the extra strip": one row of 9 slots with pages, for every curio slot that has no place on the
    doll (more rings, the generic `curio` slots, the slot types of other mods). The strip shows only when the player
    has such a slot;
  - at the bottom, the player's inventory (3 × 9) and the hotbar, as now.
- **Real armour slots.** The armour slots are the player's own armour (`MenuSlotPlace::EntityItems`, slots 36 to 39),
  as spike 1.2 of `curios-core` showed. The game's rules apply: a helmet goes only on the head.
- **Locked places.** A doll place whose slot type the player has no slot of is still drawn, dimmed, with a lock. No
  item goes in. Its tooltip names the slot type and says that the player has no slot of it.
- **The player model** is drawn again, as before commit `24a18fa`. It follows the mouse, as in vanilla. Worn curios
  show on it through the render layer of `curios-core`.
- **Shift-click order** (the owner's decision, 2026-11-30): an armour item goes to its armour slot first, then a curio
  goes to the doll place of its slot type, then to the extra strip.
- **Pages** only turn the extra strip. The doll is always the same.
- **A side layout** for small windows (the owner's decision, 2026-11-30): when the tall screen does not fit the
  window's height, the inventory and the hotbar go to the right of the doll, as Iron Chests does.
- **New text** in en, ru and uk: the label of the extra strip and the tooltip of a locked place.
- **Unchanged:** the button on the survival inventory screen, the button back to the inventory, the key G, the render
  switches, the empty slot icons of the original (`assets/curios/textures/slot/`), the clicks of `curios-core`
  (drag, number keys, double click, throw, the off-hand key).

## Non-goals

- No off-hand slot: in game it drew as a plain grey square (the owner's decision, 2026-11-30).
- No 2 × 2 crafting grid: a mod menu cannot show it (spike 1.2 of `curios-core`).
- No cosmetic slots. `curios-more` gives them. This change only notes how they can fit the doll (design.md, D9).
- No data file that gives a doll place to the slot type of another mod. Such a slot type goes into the extra strip
  (open question 4).
- No change to `../horizon` was planned. The game showed a gap of the model (design.md D8); the owner decided
  (2026-11-30) on one small Horizon change for it, commit `a7745a707f` of our fork.
- No change to the slot data, the inventory model, the rules, the drops, the commands or the API.

## Effect on other changes

- `curios-core`: the screen requirements "A Curios screen" and "Pages, icons and render switches" change (the spec
  delta of this change). `curios-core` should be archived first, so that the delta applies to its specs. Its open
  task 4.4 (shift-click into a full page goes to a page with room) now only affects the extra strip.
- `curios-more`: the cosmetic panel and the settings `menu.minimumColumns` and `menu.maxSlotsPerPage` were written for
  the column screen. They must be planned again for the doll when that change starts (design.md, D9).
- `ROADMAP.md`: a line for the paperdoll screen.

## Open questions for the owner

**Answered (the owner, 2026-11-30):** all ten as recommended below; we change them later if the game shows a need.

Each question has a recommended answer. The design uses the recommended answers.

1. **The place of each slot type.** *Recommended:* left column, top to bottom, from the head to the feet: head, body,
   back, hands, belt, feet. Right column: necklace, bracelet, ring, ring, charm (the last row stays free). This is
   the owner's sketch with `body` and `feet` added on the body side, in the order of the body.
2. **The armour slots.** *Recommended:* one column between the left curio column and the model, head at the top, as in
   the vanilla inventory. The other way, two armour slots on each side of the model, makes the columns wider and the
   screen less familiar.
3. **The extra strip when the player has no extra slot.** *Recommended:* hidden, so the screen is 34 pixels shorter.
   The default player has no extra slot (all seven default slot types and both rings are on the doll).
4. **Slot types of other mods.** *Recommended:* always in the extra strip, in the order of the slot data (`order`,
   then the id). A data file that gives a slot type of another mod a doll place can come later, when a mod needs it.
5. **The lock.** *Recommended:* the slot type's icon, dimmed by a dark fill, and our own small lock sprite (8 × 8) at
   the bottom right of the place. The original has no lock sprite. If vanilla 26.3 has a small lock sprite in its GUI
   atlas, we use that one instead and add no asset.
6. **The text of a locked place.** *Recommended:* the slot name, then "No slot of this type" (ru "Нет слота этого
   типа", uk "Немає слота цього типу"), then in grey "Items or data packs can add one" (ru "Его могут добавить
   предметы или наборы данных", uk "Його можуть додати предмети або набори даних").
7. **The label of the extra strip.** *Recommended:* "Other slots" (ru "Другие слоты", uk "Інші слоти").
8. **The size of a strip page.** *Recommended:* 9 slots (one row, the width of the inventory). Two rows make the tall
   screen 266 pixels high: it still fits 270, but with no room left.
9. **The button and the key for a player with no curio slot.** *Recommended:* as now: they show and work only when the
   player has at least one visible curio slot. For the armour alone, the vanilla inventory is enough.
10. **The model.** *Recommended:* it follows the mouse, as in the vanilla inventory and as before commit `24a18fa`.
