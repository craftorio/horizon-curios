# Notice

This mod is a port of the Java mod **Curios API** to Horizon (Minecraft 26.3 in Rust). It is a derivative work of
Curios API.

- The original: Curios API, https://github.com/TheIllusiveC4/Curios
- The source of this port: the branch `26.x`, commit `103982397af5f622790f3799b72724085d6dbcd0` (2026-11-25, mod
  version 17.0.2+26.3).
- The original author: TheIllusiveC4 (C4), with the contributors of Curios API. The translations of the original
  are by its contributors (the CHANGELOG of the original names them).
- The license of the original: GNU Lesser General Public License, version 3 or (at your option) any later version
  (LGPL-3.0-or-later). The LGPL is the GPL version 3 with additional permissions.

## The license of this mod

This mod is licensed as a whole under the GNU Lesser General Public License, version 3 or (at your option) any later version (LGPL-3.0-or-later). The full text is in `LICENSE`; the GPL text that it builds on is in `LICENSES/GPL-3.0.txt`. This holds for our Rust code and for the files copied from Curios API.

The original is under the same licence, LGPL-3.0-or-later. Until 2026-12-08 this port was GPL-3.0-only (the LGPL lets
a person convey the work under the GPL); it moved back to the original's licence, as the engine and all our mods.

Copyright (c) 2018-2026 C4 (TheIllusiveC4) and the contributors of Curios API.
Copyright (c) 2026 Craftorio (the Horizon port).

## Files copied or changed from Curios API

The paths in Curios API are those of the branch `26.x`, commit `1039823`. `scripts/copy_assets.py` copies them and
writes `scripts/copied.json`, the same list; `scripts/notice_table.py` prints these rows.

| Curios API | Here | Changes |
|---|---|---|
| `COPYING` | `LICENSES/GPL-3.0.txt` | the same GPL-3.0 text; `LICENSE` is the LGPL-3.0 text (the original's `COPYING.LESSER`), the file of our other mods |
| `src/main/resources/data/curios/curios/slots/back.json` | `data/curios/curios/slots/back.json` | none |
| `src/main/resources/data/curios/curios/slots/belt.json` | `data/curios/curios/slots/belt.json` | none |
| `src/main/resources/data/curios/curios/slots/body.json` | `data/curios/curios/slots/body.json` | none |
| `src/main/resources/data/curios/curios/slots/bracelet.json` | `data/curios/curios/slots/bracelet.json` | none |
| `src/main/resources/data/curios/curios/slots/charm.json` | `data/curios/curios/slots/charm.json` | none |
| `src/main/resources/data/curios/curios/slots/curio.json` | `data/curios/curios/slots/curio.json` | none |
| `src/main/resources/data/curios/curios/slots/feet.json` | `data/curios/curios/slots/feet.json` | none |
| `src/main/resources/data/curios/curios/slots/hands.json` | `data/curios/curios/slots/hands.json` | none |
| `src/main/resources/data/curios/curios/slots/head.json` | `data/curios/curios/slots/head.json` | none |
| `src/main/resources/data/curios/curios/slots/necklace.json` | `data/curios/curios/slots/necklace.json` | none |
| `src/main/resources/data/curios/curios/slots/ring.json` | `data/curios/curios/slots/ring.json` | none |
| `src/main/resources/data/curios/tags/entity_type/player_like.json` | `data/curios/tags/entity_type/player_like.json` | none |
| `src/main/resources/assets/curios/textures/slot/empty_back_slot.png` | `assets/curios/textures/slot/empty_back_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_back_slot.png` | `assets/curios/textures/gui/slot/empty_back_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_belt_slot.png` | `assets/curios/textures/slot/empty_belt_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_belt_slot.png` | `assets/curios/textures/gui/slot/empty_belt_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_body_slot.png` | `assets/curios/textures/slot/empty_body_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_body_slot.png` | `assets/curios/textures/gui/slot/empty_body_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_bracelet_slot.png` | `assets/curios/textures/slot/empty_bracelet_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_bracelet_slot.png` | `assets/curios/textures/gui/slot/empty_bracelet_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_charm_slot.png` | `assets/curios/textures/slot/empty_charm_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_charm_slot.png` | `assets/curios/textures/gui/slot/empty_charm_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_curio_slot.png` | `assets/curios/textures/slot/empty_curio_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_curio_slot.png` | `assets/curios/textures/gui/slot/empty_curio_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_feet_slot.png` | `assets/curios/textures/slot/empty_feet_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_feet_slot.png` | `assets/curios/textures/gui/slot/empty_feet_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_hands_slot.png` | `assets/curios/textures/slot/empty_hands_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_hands_slot.png` | `assets/curios/textures/gui/slot/empty_hands_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_head_slot.png` | `assets/curios/textures/slot/empty_head_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_head_slot.png` | `assets/curios/textures/gui/slot/empty_head_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_necklace_slot.png` | `assets/curios/textures/slot/empty_necklace_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_necklace_slot.png` | `assets/curios/textures/gui/slot/empty_necklace_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_ring_slot.png` | `assets/curios/textures/slot/empty_ring_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_ring_slot.png` | `assets/curios/textures/gui/slot/empty_ring_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/slot/empty_cosmetic_slot.png` | `assets/curios/textures/slot/empty_cosmetic_slot.png` | none |
| `src/main/resources/assets/curios/textures/slot/empty_cosmetic_slot.png` | `assets/curios/textures/gui/slot/empty_cosmetic_slot.png` | a second copy under gui/ |
| `src/main/resources/assets/curios/textures/gui/curios/button.png` | `assets/curios/textures/gui/curios/button.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/button_highlighted.png` | `assets/curios/textures/gui/curios/button_highlighted.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/button_small.png` | `assets/curios/textures/gui/curios/button_small.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/button_small_highlighted.png` | `assets/curios/textures/gui/curios/button_small_highlighted.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/cosmetic_off.png` | `assets/curios/textures/gui/curios/cosmetic_off.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/cosmetic_off_highlighted.png` | `assets/curios/textures/gui/curios/cosmetic_off_highlighted.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/cosmetic_on.png` | `assets/curios/textures/gui/curios/cosmetic_on.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/cosmetic_on_highlighted.png` | `assets/curios/textures/gui/curios/cosmetic_on_highlighted.png` | none |
| `src/main/resources/assets/curios/textures/gui/curios/inventory.png` | `assets/curios/textures/gui/curios/inventory.png` | none |
| `src/main/resources/assets/minecraft/atlases/gui.json` | `assets/minecraft/atlases/gui.json` | none |
| `src/main/resources/curios_icon.png` | `assets/curios/icon.png` | moved |
| `src/main/resources/assets/curios/lang/en_us.json` | `assets/curios/lang/en_us.json` | added 4 keys (scripts/lang-extra.json); %d is %s in the command texts |
| `src/main/resources/assets/curios/lang/ru_ru.json` | `assets/curios/lang/ru_ru.json` | added 8 keys (scripts/lang-extra.json); %d is %s in the command texts |
| `src/main/resources/assets/curios/lang/uk_ua.json` | `assets/curios/lang/uk_ua.json` | added 4 keys (scripts/lang-extra.json); removed the NeoForge mod list text; %d is %s in the command texts |

## Files of this mod that follow Curios API

- `data/curios/curios/entities/players.json` and `data/curios_defaults/curios/slots/ring.json`: our own data (the
  original ships no entities file). They give players the default slots (the owner's decision, 2026-11-29).
- `data/curios/tags/item/curio.json`, `generic_exclusions.json`: empty tags with the ids that the original reads.
- The Rust code ports the logic of Curios API: `src/slot/` (`SlotType`, `CuriosSlotResources`), `src/inventory/`
  (`CurioStacksHandler`, `CurioInventory`) and the modules that later tasks add.
