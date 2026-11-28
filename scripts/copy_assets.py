"""Copy the assets and data of Curios API (branch 26.x) that curios-core uses into the mod repository, and write
scripts/copied.json (the list for NOTICE.md; scripts/notice_table.py prints its table).

Usage: python3 -I scripts/copy_assets.py <curios clone> <git ref> <mod repository>
It reads files with `git show <ref>:<path>`, so the clone needs no checkout of that ref. The lang files get the keys
of scripts/lang-extra.json (the keys that the original does not have).
"""
import json
import os
import subprocess
import sys

SRC, REF, DST = sys.argv[1], sys.argv[2], sys.argv[3]
MAIN = "src/main/resources/"
SLOTS = ["back", "belt", "body", "bracelet", "charm", "curio", "feet", "hands", "head", "necklace", "ring"]
GUI = ["button", "button_highlighted", "button_small", "button_small_highlighted", "cosmetic_off",
       "cosmetic_off_highlighted", "cosmetic_on", "cosmetic_on_highlighted", "inventory"]
LANGS = ["en_us", "ru_ru", "uk_ua"]
copied = []  # (from, to, change)


def show(path):
    return subprocess.run(["git", "-C", SRC, "show", f"{REF}:{path}"], check=True, capture_output=True).stdout


def write(rel, data):
    path = os.path.join(DST, rel)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)


def copy(src, dst, change="none"):
    write(dst, show(MAIN + src))
    copied.append((MAIN + src, dst, change))


for slot in SLOTS:
    copy(f"data/curios/curios/slots/{slot}.json", f"data/curios/curios/slots/{slot}.json")
copy("data/curios/tags/entity_type/player_like.json", "data/curios/tags/entity_type/player_like.json")
for slot in SLOTS + ["cosmetic"]:
    name = f"textures/slot/empty_{slot}_slot.png"
    copy(f"assets/curios/{name}", f"assets/curios/{name}")
    # Horizon's GUI drawing reads only textures/gui/, so the icon is there too
    copy(f"assets/curios/{name}", f"assets/curios/textures/gui/slot/empty_{slot}_slot.png", "a second copy under gui/")
for name in GUI:
    copy(f"assets/curios/textures/gui/curios/{name}.png", f"assets/curios/textures/gui/curios/{name}.png")
copy("assets/minecraft/atlases/gui.json", "assets/minecraft/atlases/gui.json")
copy("curios_icon.png", "assets/curios/icon.png", "moved")

extra = json.load(open(os.path.join(DST, "scripts/lang-extra.json"), encoding="utf-8"))
for lang in LANGS:
    src = f"assets/curios/lang/{lang}.json"
    value = json.loads(show(MAIN + src))
    value.pop("neoforge.screen.mods.info.description.curios", None)
    added = extra.get(lang, {})
    value.update(added)
    # Horizon's translation takes %s and %1$s, not Java's %d: the command texts get %s.
    for key in value:
        if key.startswith("commands."):
            value[key] = value[key].replace("%d", "%s")
    data = (json.dumps(value, indent=2, ensure_ascii=False) + "\n").encode()
    write(src, data)
    change = f"added {len(added)} keys (scripts/lang-extra.json)" if added else "none"
    change += "; %d is %s in the command texts"
    if lang == "uk_ua":
        change += "; removed the NeoForge mod list text"
    copied.append((MAIN + src, src, change))

with open(os.path.join(DST, "scripts/copied.json"), "w") as f:
    json.dump(copied, f, indent=1)
print(f"copied {len(copied)} files")
