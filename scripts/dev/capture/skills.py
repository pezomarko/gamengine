"""The list behind the tray's menu, from the game's own tables: every weapon a player can hold and the
skills it has. `take.sh tray-install` writes it.

  skills.py CONTENT WORDS      assets/content and assets/words/en.toml; the list on stdout

The rules are the game's:
- a weapon's own (gm-content `worn_of`): the primaries whose `prop` it is, each with the blows
  chained behind it; the second move its item or `secondary_of` names; its `spell_of` and its
  `essence_of`. Left out: a creature's, a retired one, and a gun build's bare hands (`gun_melee`).
- every weapon's: each guard, secondary or active that no weapon and no left hand's item brings.
  A body has these whatever it holds (its skill, a kick, a block or a parry).
"""
import sys
import tomllib
from pathlib import Path

EVERY = "every weapon"
# The menu's order: what is swung in two hands, in one, and what shoots.
HOLDS = ("heavy", "hafted", "spear", "staff", "blade", "dagger", "wand", "bow", "gun", "pistol")
HEAD = f"""\
# The weapons and skills of the tray's menu, as the game's tables had them at the last
# `take.sh tray-install`. The next one writes this file anew: your own lines go into
# my-skills.txt beside it, which is read after this one and which no install touches.
#
#   weapon | skill
#
# A take of a line is named weapon_skill by the words in brackets (greataxe_parry). Every one is a
# take of your whole body with the weapon in your hands.
# "{EVERY}": what a player has whatever is in the hand.
"""


def _load(folder, name):
    return tomllib.loads(Path(folder, f"{name}.toml").read_text())


def listed(content, words):
    """[(weapon, name, [(skill, name)])] and what every weapon has, [(skill, name)]."""
    named = tomllib.loads(Path(words).read_text())
    anims, items = _load(content, "anims"), _load(content, "items")["template"]
    abilities = {a["key"]: a for a in _load(content, "abilities")["ability"]}
    for a in abilities.values():
        a["name"] = named["ability"].get(a["key"], {}).get("name", a["name"])
    players = [a for a in abilities.values() if not any(a.get(k) for k in ("creature", "retired", "gun_melee"))]
    hold_of = {prop: hold for hold, props in anims["holds"].items() for prop in props}
    items = [t for t in items if not t.get("retired")]
    armed = [t for t in items if t["kind"] == "weapon"]
    armed.sort(key=lambda t: HOLDS.index(hold_of[t["model"]]))

    def own(item):
        prop, out = item["model"], []
        blows = [a for a in players if a["slot"] == "primary" and a.get("prop") == prop]
        blows.sort(key=lambda a: a["key"] != prop)
        for a in blows:
            while a and a not in out:
                out.append(a)
                a = abilities.get(a.get("chain", {}).get("next"))
        out += [a for a in players if item.get("secondary") == a["key"]]
        for brought in ("secondary_of", "spell_of", "essence_of"):
            out += [a for a in players if prop in a.get(brought, ())]
        return out

    weapons = [(t["model"], named["item"][t["id"]]["name"], own(t)) for t in armed]
    from_items = {t.get("secondary") for t in items}
    free = [
        a for a in players
        if a["slot"] in ("guard", "secondary", "active") and a["key"] not in from_items
        and not any(a.get(k) for k in ("prop", "secondary_of", "spell_of", "essence_of"))
    ]  # fmt: skip
    free.sort(key=lambda a: ("guard", "secondary", "active").index(a["slot"]))
    mine = [(w, name, [(a["key"], a["name"]) for a in has]) for w, name, has in weapons]
    return mine, [(a["key"], a["name"]) for a in free]


def written(mine, all_have):
    rows = []
    for weapon, name, skills in mine:
        rows += [(f"{name} ({weapon})", f"{skill} ({key})") for key, skill in skills]
        rows.append(None)
    rows += [(EVERY, f"{skill} ({key})") for key, skill in all_have]
    wide = max(len(r[0]) for r in rows if r)
    lines = [f"{r[0]:{wide}} | {r[1]}" if r else "" for r in rows]
    return HEAD + "\n" + "\n".join(lines) + "\n"


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    print(written(*listed(*sys.argv[1:])), end="")
