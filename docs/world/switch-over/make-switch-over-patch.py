# G17, 2026-12-27: writes the switch-over's data change (journey.toml, trials.toml, en.toml, the
# fixture mirror in gm-core test_content.rs, the raid lines' test in gm-words raid.rs) into OUT,
# asserting each old text is in the tree exactly once (so it fails loudly when main drifts).
# Usage (from a checkout; then diff OUT against the tree, or copy the files over it):
#   python3 -I docs/world/switch-over/make-switch-over-patch.py CHECKOUT OUT
# Run on 2026-12-27 against main a4d26e88 (CHECKOUT a clean worktree, OUT a scratch folder):
# every old text was found once. The change itself is not on main.
# It prints the length of every new string (WORDS.md limits).
import sys, pathlib
root, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
J = [
 ('place = "Town, the Yard\'s gateway"', 'place = "Monastery Valley, the Gateway"'),
 ('place = "Town, the training ground"', 'place = "Monastery Valley, the Training Yard"'),
 ('key = "rite"\nname = "The Rite"\nplace = "An altar"\nzone = "dungeon"',
  '# The Rite\'s zone is the valley\'s (2026-12-27, the switch-over to the land; the zone\'s id\n'
  '# stays `town`): the tracker leads out of the Dungeon to the altar of the monastery\'s\n'
  '# church, and the Dungeon\'s altar room stays a second altar, not pointed to. Rejected: the\n'
  '# Rite pointed to the altar room as before (the one story beat of the start in a back room).\n'
  'key = "rite"\nname = "The Rite"\nplace = "An altar"\nzone = "town"'),
]
W = [
 ('door_town = "Back to the Town"', 'door_town = "Back to the valley"'),
 ('name = "Town"\nthe = "the Town"\nline = "Where you train, trade and prepare."',
  'name = "Monastery Valley"\nthe = "Monastery Valley"\nline = "A closed valley with a monastery. You arrive here, train and set out."'),
 ('[place.yard]\nname = "The Yard"', '[place.yard]\nname = "Training Yard"'),
 ('line = "The fenced half of the Yard, where the Sparring Master fights you."',
  'line = "Three rings of sand north of the Yard, a Sparring Master in each."'),
 ('line = "The road out of the Square to the Dungeon\'s door."',
  'line = "The road from the Green to the Dungeon\'s door in the Old Quarry."'),
 ('line = "The middle of the Square."', 'line = "The middle of the Green."'),
 ('line = "Holds the Gate behind a shield. Blows from the front do little."',
  'line = "Holds the line behind a shield. Blows from the front do little."'),
 ('line = "Fast and fragile. They come three at a time and throw knives."',
  'line = "Fast and fragile. They come in numbers and throw knives."'),
 ('tip = "Three at once is too many. Stay with your squad and drop them one at a time."',
  'tip = "Several at once are too many. Stay with your squad and drop them one at a time."'),
 ('do = "Begin the Rite at the altar behind the Warden, or in the Town."   # in the Dungeon; elsewhere `away`\n'
  'away = "Begin the Rite at an altar, in the Town or behind the Warden."',
  'do = "Go to the monastery\'s altar and begin the Rite."   # in the valley; in the Dungeon `away`\n'
  'away = "Begin the Rite behind the Warden, or at the monastery\'s altar."'),
 ('do = "The rest is your own. Your Journey map says what there is."',
  'do = "The ways out are open: the West Pass and the Narrows."'),
 ('arena_away = "The Arena is open to you. Its gate is in the Town, and Travel goes there."',
  'arena_away = "The Arena is open to you. Its gate is in the City, down the Narrows."'),
 ('smith_away = "Go to the forge beside the smith, in the Town."',
  'smith_away = "Go to the forge beside the smith, on the Green."'),
 ('route_town_to_dungeon = "Take the Dungeon Road out of the Square."',
  'route_town_to_dungeon = "Take the Dungeon Road north from the Green."'),
 ('route_dungeon_to_town = "The Town is back up the road."',
  'route_dungeon_to_town = "The way out is by the campfire at the entry."'),
 ('up_town = "You get up in the Town."', 'up_town = "You get up at the nearest rest place."'),
 ('town_altar = "The altar in the Town will do as well."', 'town_altar = "The monastery\'s altar will do as well."'),
 ('text = "There is no market here. Stalls stand in the Town\'s Market."',
  'text = "There is no market here. Stalls stand on the Green and in the Great Market."'),
]
T = [
 ('key = "rite"\nname = "The rite"\nmap = "dungeon"',
  '# The rite\'s stage is the valley\'s (2026-12-27, the switch-over): a stage\'s zone is its\n'
  '# trial\'s map (the content\'s rule). The rite is an act at an altar, which the hub takes from\n'
  '# either altar whatever this map says (hub/rite.rs), so the Dungeon\'s altar room still binds.\n'
  'key = "rite"\nname = "The rite"\nmap = "town"'),
]
R = [
 ('        step("rite", "The rite", "dungeon", ""),', '        step("rite", "The rite", "town", ""),'),
]
W.append(('text = "{place} is closed. The altar in {to} serves the Rite as well."', 'text = "{place} is closed. The Rite can be performed in {to} as well."'))
RW = [
 ('the Town.",\n            ),\n            (\n                home(d, t, true),\n                "The Dungeon is closed. The altar in the Town serves the Rite as well.",',
  'Monastery Valley.",\n            ),\n            (\n                home(d, t, true),\n                "The Dungeon is closed. The Rite can be performed in Monastery Valley as well.",'),
]
for old in ('                "The Warden is down. The Dungeon closes in 3 min, and everybody is taken to the Town.",',
            '                "This raid has lasted 1 h. The Dungeon closes in 3 min, and everybody is taken to the Town.",',
            '                "The Dungeon closes in 2 min 41 s, and everybody is taken to the Town.",',
            '                "You have done nothing for a while. In 1 min you are taken to the Town.",',
            '                "You did nothing for 5 min. You are taken to the Town.",'):
    RW.append((old, old.replace('the Town.', 'Monastery Valley.')))
for rel, edits in (('crates/gm-words/src/raid.rs', RW), ('crates/gm-core/src/sim/test_content.rs', R), ('assets/content/trials.toml', T), ('assets/content/journey.toml', J), ('assets/words/en.toml', W)):
    text = (root / rel).read_text()
    for old, new in edits:
        n = text.count(old)
        assert n == 1, (rel, old[:60], n)
        text = text.replace(old, new)
        for line in new.splitlines():
            if '"' in line and not line.startswith('#'):
                s = line.split('"')[1]
                print(f'{len(s):3d} {s}')
    dst = out / rel
    dst.parent.mkdir(parents=True, exist_ok=True)
    dst.write_text(text)
