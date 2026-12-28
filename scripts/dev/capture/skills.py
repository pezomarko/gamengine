"""The list behind the tray's menu, from the game's own tables: every weapon a player can hold, the
skills it has, and the movement of `grips.toml` each of them plays (`film`: none; it plays the
body's own clip, which the importer cannot read from a film yet). `take.sh tray-install` writes it.

  skills.py CONTENT WORDS      assets/content and assets/words/en.toml; the list on stdout

The rules are the game's:
- a weapon's own (gm-content `worn_of`): the primaries whose `prop` it is, each with the blows
  chained behind it; the second move its item or `secondary_of` names; its `spell_of` and its
  `essence_of`. Left out: a creature's, a retired one, and a gun build's bare hands (`gun_melee`).
- every weapon's: each guard, secondary or active that no weapon and no left hand's item brings.
  A body has these whatever it holds (its skill, a kick, a block or a parry).
- the movement (gm-model `ClipSet::plays`): the `path` of the ability's own row of `anims.toml`,
  else of its weapon's hold; for a swing where its first step is a `melee_arc`, else for a cast.
"""
import sys
import tomllib
from pathlib import Path

EVERY = "every weapon"
FILM = "film"
# The menu's order: what is swung in two hands, in one, and what shoots.
HOLDS = ("heavy", "hafted", "spear", "staff", "blade", "dagger", "wand", "bow", "gun", "pistol")
HEAD = f"""\
# The weapons and skills of the tray's menu, as the game's tables had them at the last
# `take.sh tray-install`. The next one writes this file anew: your own lines go into
# my-skills.txt beside it, which is read after this one and which no install touches.
#
#   weapon | skill | movement
#
# A take of a line is named weapon_skill by the words in brackets (greataxe_parry).
# The movement is what the take is laid over in the pose bench: a [blow.NAME] of grips.toml.
# "{FILM}": the game plays the skill by the body's own clip and has no weapon's path for it, so what
# you film is kept as film and no take is made. Give it a movement in my-skills.txt and it is one.
# "{EVERY}": what a player has whatever is in the hand.
"""


def _load(folder, name):
    return tomllib.loads(Path(folder, f"{name}.toml").read_text())


def movement(ability, hold, plays):
    """The [blow.NAME] an ability plays in a hold; None where the clip is the body's alone."""
    guard = ability["slot"] == "guard"
    state = "guard" if guard else "blow" if "melee_arc" in ability["step"][0] else "cast"
    rows = [p for p in plays if p["state"] == state and "model" not in p]
    for its in (
        [p for p in rows if p.get("ability") == ability["key"]],
        [p for p in rows if "ability" not in p and p.get("hold") == hold],
        [p for p in rows if "ability" not in p and p.get("hold", "any") == "any"],
    ):
        if its:
            paths = {p.get("path") for p in its}
            if len(paths) > 1:
                raise ValueError(f"{ability['key']} in the hold {hold} has rows of several movements: {paths}")
            return paths.pop()
    return None


def listed(content, words):
    """[(weapon, name, [(skill, name, movement)])] and what every weapon has, [(skill, name,
    {weapon: movement})]."""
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

    weapons = [(t["model"], named["item"][t["id"]]["name"], hold_of[t["model"]], own(t)) for t in armed]
    from_items = {t.get("secondary") for t in items}
    free = [
        a for a in players
        if a["slot"] in ("guard", "secondary", "active") and a["key"] not in from_items
        and not any(a.get(k) for k in ("prop", "secondary_of", "spell_of", "essence_of"))
    ]  # fmt: skip
    free.sort(key=lambda a: ("guard", "secondary", "active").index(a["slot"]))
    plays = anims["play"]
    mine = [(w, name, [(a["key"], a["name"], movement(a, hold, plays)) for a in has]) for w, name, hold, has in weapons]
    all_have = [(a["key"], a["name"], {w: movement(a, hold, plays) for w, _, hold, _ in weapons}) for a in free]
    return mine, all_have


def written(mine, all_have):
    rows = []
    for weapon, name, skills in mine:
        rows += [(f"{name} ({weapon})", f"{skill} ({key})", blow) for key, skill, blow in skills]
        rows.append(None)
    names = {weapon: name for weapon, name, _ in mine}
    for key, skill, blows in all_have:
        if len(set(blows.values())) == 1:
            rows.append((EVERY, f"{skill} ({key})", next(iter(blows.values()))))
        else:
            rows += [(f"{names[w]} ({w})", f"{skill} ({key})", blow) for w, blow in blows.items()]
    wide = [max(len(r[i]) for r in rows if r) for i in (0, 1)]
    lines = [f"{r[0]:{wide[0]}} | {r[1]:{wide[1]}} | {r[2] or FILM}" if r else "" for r in rows]
    return HEAD + "\n" + "\n".join(lines) + "\n"


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    print(written(*listed(*sys.argv[1:])), end="")
