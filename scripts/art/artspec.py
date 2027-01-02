"""The art pipelines' tables as data: sources.toml, people.toml and props.toml read and
checked against each other and against the repository. Standard library only (python
3.11 for tomllib): build.py, licenses.py and CI's fast lane import this, and none of what
is here wants Blender, Docker, numpy or the sources themselves.
"""
import os
import re
import tomllib

ART = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(ART))
CONTENT = os.path.join(ROOT, 'assets', 'content')
MODELS = os.path.join(CONTENT, 'models')
# The releases of this repository that keep the archives whose origins have no stable link
# (CONTENT.md 7.2): `mirror` of a row is one of their assets.
MIRROR = 'https://github.com/pezomarko/gamengine/releases/download/art-sources-'
# INTENT 3.7: only what an open repository may ship. A new licence is a decision, not a row.
LICENCES = {'CC0-1.0': 'CC0 1.0', 'CC-BY-4.0': 'CC BY 4.0', 'CC-BY-3.0': 'CC BY 3.0'}
FRAMES = ('colossus', 'striker', 'caster', 'infiltrator')
KINDS = ('overlay', 'patch', 'helm', 'cape')
MARKERS = ('part', 'cape', 'rigid', 'plate', 'crest')
# The rig's bones a rigid marker may ride (MODELS.md 2).
BONES = ('hips', 'spine', 'chest', 'neck', 'head', 'upper_arm_l', 'upper_arm_r', 'forearm_l', 'forearm_r',
         'hand_l', 'hand_r', 'thigh_l', 'thigh_r', 'shin_l', 'shin_r')
MADE = ('obj', 'import', 'split', 'script', 'synth', 'gen3d')
# A [dir] of people.toml that is this repository's own and no source's: `ours:<path>`.
OURS = 'ours'


def cache():
    """Where fetch-sources.sh keeps the sources: never inside the repository."""
    return os.environ.get('GM_ART_CACHE') or os.path.join(
        os.environ.get('XDG_CACHE_HOME') or os.path.expanduser('~/.cache'), 'gamengine', 'art')


def load(name):
    with open(os.path.join(ART, name), 'rb') as f:
        return tomllib.load(f)


def sources():
    """sources.toml as {key: row}, in the file's order."""
    return {s['key']: s for s in load('sources.toml')['source']}


class People:
    """people.toml with every row's defaults filled in."""

    def __init__(self):
        t = load('people.toml')
        self.build, self.dir, self.atlas = t['build'], t['dir'], t['atlas']
        self.base, self.armour = t['base'], t['armour']
        self.part, self.marker, self.cloth = t['part'], t['marker'], t['cloth']
        self.cast, self.things = t.get('cast', {}), [dict(x) for x in t.get('thing', [])]
        for x in self.things:
            x.update(thing=True, model=x.get('key'))
            x.setdefault('scale', [1.0, 1.0, 1.0])
        self.rows = []
        for p in t['person']:
            p = dict(p)
            p.setdefault('model', p['key'])
            p.setdefault('armour_as', p['model'])
            # One of the cast ([cast]): somebody the zone drives, drawn by a `model =` of
            # creatures.toml or builds.toml; lighter than a body a player may be.
            p.setdefault('cast', False)
            p.setdefault('tints', {})
            p.setdefault('greys', {})
            p.setdefault('images', {})
            self.rows.append(p)

    def numbers(self, p):
        """A row's triangles, hair share and atlas side: [cast]'s for the cast, [build]'s."""
        return {k: (self.cast if p['cast'] else self.build).get(k, self.build[k])
                for k in ('triangles', 'hair_share', 'atlas')}

    def home(self, p):
        """The directory under models/ a row's model is written to."""
        return 'creatures' if p['cast'] else 'avatars'

    def row(self, key):
        return next(p for p in self.rows if p['key'] == key)

    def split(self, ref):
        """'<dir>/<file>' as (source key, the path under the source's unpacked/)."""
        name, _, rest = ref.partition('/')
        key, _, sub = self.dir[name].partition(':')
        return key, f'{sub}/{rest}'

    def path(self, ref):
        """'<dir>/<file>' as the file's absolute path: in the cache, or for a directory of
        this repository's own (`ours:<path under the repository>`: the generated plates,
        CONTENT.md 7.8) in the repository."""
        key, sub = self.split(ref)
        if key == OURS:
            return os.path.join(ROOT, sub)
        return os.path.join(cache(), key, 'unpacked', sub)

    def needs(self):
        """The sources.toml keys the people are made from."""
        return sorted({v.partition(':')[0] for v in self.dir.values()} - {OURS})

    def piece_file(self, name):
        return self.armour[name].get('file', name)

    def worn(self, p):
        """A row's clothes as (part name, widen)."""
        out = []
        for c in p['clothes']:
            name, _, by = c.partition('*')
            out.append((name, float(by) if by else 1.0))
        return out

    def part_ref(self, p, name):
        """The file of a part for a row's base, as '<dir>/<file>'."""
        return self.part[name][p['base']]

    def part_refs(self, p):
        """Every pack file a row's model is made of, as '<dir>/<file>' references."""
        base = self.base[p['base']]
        refs = [base['file']] + ([f'hair/{p["hair"]}.gltf'] if p['hair'] else [])
        refs += [base['beard']] if p['beard'] else []
        refs += [base['skin'][p['skin']], self.cloth[p['cloth']]['image']]
        refs += [self.part_ref(p, name) for name, _ in self.worn(p)]
        for m in p['markers']:
            mk = self.marker[m]
            if mk['kind'] == 'part':
                refs.append(self.part_ref(p, mk['part']))
            elif mk['kind'] == 'rigid':
                refs += [mk['file'], self.atlas[mk['texture']]['image']]
            elif mk['kind'] == 'plate':
                refs.append(mk['obj'])
        refs += list(p['images'].values())
        return refs

    def outputs(self, p):
        """What a row makes, as (path under assets/content/models, kind, piece or None)."""
        out = [(f'{self.home(p)}/{p["model"]}.glb', 'avatar', None)]
        for name in p['armour']:
            a = self.armour[name]
            if a['kind'] == 'patch':
                out.append((f'armour/{self.piece_file(name)}_{p["model"]}.png', 'patch', name))
            else:
                out.append((f'armour/{self.piece_file(name)}_{p["armour_as"]}.glb', a['kind'], name))
        return out


def props():
    """props.toml's rows."""
    return load('props.toml')['prop']


def prop_outputs():
    return [f'props/{p["key"]}.glb' for p in props()]


# ---------------------------------------------------------------------------------------
# The fast lane's check.

def check_sources(src, bad):
    keys = list(src)
    rows = load('sources.toml')['source']
    if len(rows) != len(src):
        bad.append('sources.toml: two rows with one key')
    if keys != sorted(keys):
        bad.append(f'sources.toml: the rows are not sorted by key ({keys})')
    for key, s in src.items():
        w = f'sources.toml [{key}]'
        for field in ('name', 'url', 'file', 'bytes', 'sha256', 'licence', 'unpack'):
            if field not in s:
                bad.append(f'{w}: no `{field}`')
        if not re.fullmatch(r'[a-z0-9][a-z0-9-]*', key):
            bad.append(f'{w}: a key is lower case, digits and hyphens')
        if not re.fullmatch(r'[0-9a-f]{64}', str(s.get('sha256', ''))):
            bad.append(f'{w}: sha256 is not 64 hex digits')
        if not (isinstance(s.get('bytes'), int) and s['bytes'] > 0):
            bad.append(f'{w}: bytes is not a size')
        if s.get('licence') not in LICENCES:
            bad.append(f'{w}: licence {s.get("licence")!r} is not one of {sorted(LICENCES)} (INTENT 3.7)')
        if s.get('unpack') not in ('zip', ''):
            bad.append(f'{w}: unpack is "zip" or ""')
        if not str(s.get('url', '')).startswith('https://'):
            bad.append(f'{w}: url is not https')
        if 'hand' in s and not (isinstance(s['hand'], str) and s['hand'].strip() and '\t' not in s['hand']):
            bad.append(f'{w}: `hand` is a line that says how a person gets the file')
        if 'itch' in s and 'hand' in s:
            bad.append(f'{w}: `itch` and `hand` are two ways to get one file')
        if 'mirror' in s:
            asset = key + os.path.splitext(str(s.get('file', '')))[1]
            if not re.fullmatch(re.escape(MIRROR) + r'[0-9]+/' + re.escape(asset), str(s['mirror'])):
                bad.append(f'{w}: `mirror` is {MIRROR}<N>/{asset}')
            if s.get('licence') != 'CC0-1.0':
                bad.append(f'{w}: only a CC0 file is mirrored, not one under {s.get("licence")!r}')


def check_refs(pp, src, bad):
    for name, v in pp.dir.items():
        if v.partition(':')[0] == OURS:
            if not os.path.isdir(os.path.join(ROOT, v.partition(':')[2])):
                bad.append(f'people.toml [dir] {name}: {v.partition(":")[2]!r} is not a directory of the repository')
        elif v.partition(':')[0] not in src:
            bad.append(f'people.toml [dir] {name}: {v.partition(":")[0]!r} is not a key of sources.toml')

    def ref(where, r):
        if r.partition('/')[0] not in pp.dir:
            bad.append(f'people.toml {where}: {r!r} does not start with a [dir] name')

    for name, a in pp.atlas.items():
        if 'image' in a:
            ref(f'[atlas] {name}', a['image'])
        elif not (a.get('skin') or a.get('cloth') or a.get('swatch') or a.get('palette') or a.get('crest')):
            bad.append(f'people.toml [atlas] {name}: an image, or skin, cloth, swatch, palette or crest')
        if len(a.get('at', [])) != 4:
            bad.append(f'people.toml [atlas] {name}: `at` is x, y, width, height')
    for name, c in pp.cloth.items():
        ref(f'[cloth.{name}]', c['image'])
    for name, b in pp.base.items():
        for r in [b['file'], *b['skin'].values(), *([b['beard']] if 'beard' in b else [])]:
            ref(f'[base.{name}]', r)
    for name, part in pp.part.items():
        for base in pp.base:
            if base not in part:
                bad.append(f'people.toml [part.{name}]: no file for the base {base!r}')
            else:
                ref(f'[part.{name}]', part[base])
        r = part.get('ratio')
        if not (isinstance(r, (int, float)) or (isinstance(r, dict) and all(b in r for b in pp.base))):
            bad.append(f'people.toml [part.{name}]: ratio is a number, or one for each base')
    for name, m in pp.marker.items():
        if m.get('kind') not in MARKERS:
            bad.append(f'people.toml [marker.{name}]: kind is one of {MARKERS}')
        elif m['kind'] == 'part' and m.get('part') not in pp.part:
            bad.append(f'people.toml [marker.{name}]: no [part.{m.get("part")}]')
        elif m['kind'] == 'rigid':
            ref(f'[marker.{name}]', m['file'])
            if m.get('texture') not in pp.atlas:
                bad.append(f'people.toml [marker.{name}]: texture names its region of [atlas]')
            if m.get('bone') not in BONES:
                bad.append(f'people.toml [marker.{name}]: bone {m.get("bone")!r} is not a bone of the rig (MODELS.md 2)')
        elif m['kind'] == 'plate':
            ref(f'[marker.{name}]', m.get('obj', ''))
            if m.get('bone') not in BONES:
                bad.append(f'people.toml [marker.{name}]: bone {m.get("bone")!r} is not a bone of the rig (MODELS.md 2)')
            if not isinstance(m.get('width'), (int, float)):
                bad.append(f'people.toml [marker.{name}]: a plate says its `width` against what its bone moves')
        elif m['kind'] == 'crest':
            if not all(isinstance(m.get(k), (int, float)) for k in ('height', 'length')) or len(m.get('colour', [])) != 3:
                bad.append(f'people.toml [marker.{name}]: a crest says its height, its length and its colour')
    for name, a in pp.armour.items():
        if a.get('kind') not in KINDS:
            bad.append(f'people.toml [armour.{name}]: kind is one of {KINDS}')
        for field in ('image', 'obj'):
            if field in a:
                ref(f'[armour.{name}]', a[field])
        for part in a.get('parts', []):
            if part not in pp.part:
                bad.append(f'people.toml [armour.{name}]: no [part.{part}]')


def check_row(pp, p, bad):
    w = f'people.toml [[person]] {p["key"]}'
    for field in ('frame', 'base', 'skin', 'skin_grey', 'head', 'hair', 'beard', 'hair_tint', 'scale', 'clothes',
                  'cloth', 'cloth_tint', 'markers', 'ratios', 'armour', 'holds'):
        if field not in p:
            bad.append(f'{w}: no `{field}`')
            return
    if p['frame'] not in FRAMES:
        bad.append(f'{w}: frame {p["frame"]!r} is not one of {FRAMES}')
    base = pp.base.get(p['base'])
    if base is None:
        bad.append(f'{w}: no [base.{p["base"]}]')
        return
    if p['skin'] not in base['skin']:
        bad.append(f'{w}: [base.{p["base"]}] has no {p["skin"]!r} skin')
    if p['beard'] and 'beard' not in base:
        bad.append(f'{w}: [base.{p["base"]}] has no beard')
    if len(p['scale']) != 3:
        bad.append(f'{w}: scale is width, height, depth')
    if len(p['hair_tint']) != 3 or len(p['cloth_tint']) != 3:
        bad.append(f'{w}: hair_tint and cloth_tint are r, g, b')
    if not 0.8 <= p['head'] <= 1.25:
        bad.append(f'{w}: head = {p["head"]}: a head between 0.8 and 1.25 of the base\'s')
    if not 0.0 <= p['skin_grey'] <= 1.0:
        bad.append(f'{w}: skin_grey is 0 (as painted) to 1 (grey)')
    if p['cloth'] not in pp.cloth:
        bad.append(f'{w}: no [cloth.{p["cloth"]}]')
    for name, widen in pp.worn(p):
        if name not in pp.part:
            bad.append(f'{w}: clothes: no [part.{name}]')
        if not 0.9 <= widen <= 1.2:
            bad.append(f'{w}: clothes: {name}*{widen}: a size is 0.9 to 1.2')
    habit = any(pp.marker.get(m, {}).get('kind') == 'cape' and pp.marker[m].get('habit') for m in p['markers'])
    if not habit and not any(name in ('legs', 'hose') for name, _ in pp.worn(p)):
        bad.append(f'{w}: clothes: nobody goes without `legs` (the skin under them is cut) but in a habit')
    capes = [m for m in p['markers'] if pp.marker.get(m, {}).get('kind') == 'cape']
    for m in p['markers']:
        if m not in pp.marker:
            bad.append(f'{w}: no [marker.{m}]')
    if len(capes) > 1:
        bad.append(f'{w}: one cape a person (the atlas has one swatch)')
    for name in p['armour']:
        if name not in pp.armour:
            bad.append(f'{w}: no [armour.{name}]')
    if p['cast'] and p['armour']:
        bad.append(f'{w}: one of the cast wears what its model has: no armour is cut for it')
    for field in ('tints', 'greys', 'images'):
        for material in p[field]:
            if material not in pp.atlas:
                bad.append(f'{w}: {field}: {material!r} is no region of [atlas]')
    for material, r in p['images'].items():
        if r.partition('/')[0] not in pp.dir:
            bad.append(f'{w}: images: {r!r} does not start with a [dir] name')
    if any(len(t) != 3 for t in p['tints'].values()):
        bad.append(f'{w}: tints are r, g, b')
    crests = [m for m in p['markers'] if pp.marker.get(m, {}).get('kind') == 'crest']
    if crests and not any(pp.marker.get(m, {}).get('kind') == 'plate' for m in p['markers']):
        bad.append(f'{w}: a crest stands on a helm (a plate on the head)')
    # What the spec has a place for and no step builds: say so instead of ignoring it.
    if p['holds']:
        bad.append(f'{w}: holds {p["holds"]!r}: no portrait is rendered with a prop (CONTENT.md 5.3 bakes the face)')


def check_thing(pp, t, bad):
    """A [[thing]]: a model of ours or a kit's bound to the rig in rigid pieces."""
    w = f'people.toml [[thing]] {t.get("key")}'
    for field in ('key', 'frame', 'base', 'file', 'height', 'bands', 'credit', 'licence'):
        if field not in t:
            bad.append(f'{w}: no `{field}`')
            return
    if t['base'] not in pp.base:
        bad.append(f'{w}: no [base.{t["base"]}] (whose skeleton it is given)')
    if t['frame'] not in FRAMES:
        bad.append(f'{w}: frame {t["frame"]!r} is not one of {FRAMES}')
    if not os.path.isfile(os.path.join(ROOT, t['file'])):
        bad.append(f'{w}: {t["file"]} is not in the repository')
    if t['licence'] not in LICENCES:
        bad.append(f'{w}: licence {t["licence"]!r} is not one of {sorted(LICENCES)} (INTENT 3.7)')
    last = 0.0
    for b in t['bands']:
        if len(b) != 2 or b[0] not in BONES or not last < b[1] <= 1.0:
            bad.append(f'{w}: bands are [bone, up to this share of its height], rising to 1')
            return
        last = b[1]
    if last != 1.0:
        bad.append(f'{w}: the last band ends at 1')


def ceiling():
    """budgets.toml [character] max_triangles: what the fitted body must stay under."""
    with open(os.path.join(ROOT, 'budgets.toml'), 'rb') as f:
        return tomllib.load(f)['character']['max_triangles']


def check_files(pp, bad):
    """Every file a row names is committed, and every committed model is a row's."""
    named = {}
    for p in pp.rows:
        for path, _, _ in pp.outputs(p):
            if path in named:
                bad.append(f'people.toml: {path} is made by {named[path]} and by {p["key"]}')
            named[path] = p['key']
    for path in prop_outputs():
        named[path] = 'props.toml'
    for t in pp.things:
        named[f'creatures/{t["key"]}.glb'] = t['key']
    for r in creatures()[1]:
        named[f'creatures/{r["key"]}.glb'] = 'gen3d/creatures'
    for path in sorted(named):
        if not os.path.isfile(os.path.join(MODELS, path)):
            bad.append(f'assets/content/models/{path} is named by a row ({named[path]}) and is not in the repository')
    for sub in ('avatars', 'armour', 'props', 'creatures'):
        if not os.path.isdir(os.path.join(MODELS, sub)):
            continue
        for f in sorted(os.listdir(os.path.join(MODELS, sub))):
            if f'{sub}/{f}' not in named and not f.startswith('.'):
                bad.append(f'assets/content/models/{sub}/{f} is no row\'s: every model has a row in '
                           'scripts/art/people.toml or props.toml (its source and its licence)')


def check_avatars(pp, bad):
    """avatars.toml says who wears a model; a model it names is a row here, of that frame."""
    with open(os.path.join(CONTENT, 'avatars.toml'), 'rb') as f:
        worn = {a['model']: a['frame'] for a in tomllib.load(f)['avatar']}
    # (The cast's models are named by rows of creatures.toml and builds.toml, not here.)
    made = {p['model']: p['frame'] for p in pp.rows if not p['cast']}
    for model, frame in worn.items():
        if model not in made:
            bad.append(f'avatars.toml wears {model!r}, which no row of people.toml makes')
        elif made[model] != frame:
            bad.append(f'avatars.toml wears {model!r} as a {frame}, people.toml makes it a {made[model]}')
    for model in made:
        if model not in worn:
            bad.append(f'people.toml makes {model!r}, which no row of avatars.toml wears')


def gen3d_pieces(kind):
    """The keys of scripts/art/gen3d/pieces.toml's rows of a kind (CONTENT.md 7.8)."""
    with open(os.path.join(ART, 'gen3d', 'pieces.toml'), 'rb') as f:
        return [r['key'] for r in tomllib.load(f)['piece'] if r['kind'] == kind]


def creatures():
    """assets/gen3d/creatures/creatures.toml: what made the generated creatures, and their rows
    (CONTENT.md 7.10)."""
    with open(os.path.join(ROOT, 'assets', 'gen3d', 'creatures', 'creatures.toml'), 'rb') as f:
        doc = tomllib.load(f)
    return doc['made'], doc['creature']


def check_creatures(pp, bad):
    """Every generated creature: a key of its own, a frame, hands of a body of the game, its
    triangles under the ceiling, the picture it was made from beside the table."""
    _, rows = creatures()
    taken = {p['model'] for p in pp.rows} | {t['key'] for t in pp.things}
    for r in rows:
        w = f'gen3d/creatures/creatures.toml {r.get("key")!r}'
        lost = [k for k in ('key', 'frame', 'motif', 'picture', 'sculpt', 'triangles', 'hands', 'raw') if k not in r]
        if lost:
            bad.append(f'{w}: no {", ".join(lost)}')
            continue
        if r['key'] in taken:
            bad.append(f'{w}: another row makes a model of this name')
        taken.add(r['key'])
        if r['frame'] not in ('colossus', 'striker', 'caster', 'infiltrator'):
            bad.append(f'{w}: {r["frame"]!r} is no frame')
        if r['hands'] not in {p['model'] for p in pp.rows}:
            bad.append(f'{w}: {r["hands"]!r}, whose hands it is given, is no body of people.toml')
        if r['triangles'] > ceiling():
            bad.append(f'{w}: {r["triangles"]} triangles, over {ceiling()}')
        if not os.path.isfile(os.path.join(ROOT, 'assets', 'gen3d', 'creatures', r['key'] + '.jpg')):
            bad.append(f'assets/gen3d/creatures/{r["key"]}.jpg, the picture it was made from, is not there')


def check_props(src, bad):
    seen = set()
    for p in props():
        w = f'props.toml [[prop]] {p.get("key")}'
        if p.get('key') in seen:
            bad.append(f'{w}: twice')
        seen.add(p.get('key'))
        if ('source' in p) == ('ours' in p):
            bad.append(f'{w}: a prop is from a `source` or `ours`')
        if 'source' in p and p['source'] not in src:
            bad.append(f'{w}: {p["source"]!r} is not a key of sources.toml')
        if 'source' in p and not p.get('files'):
            bad.append(f'{w}: no `files`: which of the pack\'s files it is')
        if p.get('made') not in MADE:
            bad.append(f'{w}: made is one of {MADE}')
        if (p.get('made') in ('script', 'synth', 'gen3d')) != ('ours' in p):
            bad.append(f'{w}: what is ours is made by "script", "synth" or "gen3d", and nothing else is')
        if p.get('made') == 'gen3d' and p.get('key') not in gen3d_pieces('prop'):
            bad.append(f'{w}: a "gen3d" prop is a `kind = "prop"` row of scripts/art/gen3d/pieces.toml')
        if p.get('made') == 'obj' and not all(k in p for k in ('scale', 'axes', 'grip', 'ratio')):
            bad.append(f'{w}: an "obj" prop says its scale, axes, grip and ratio')
        if p.get('made') == 'split' and 'face_ratio' not in p:
            bad.append(f'{w}: a "split" prop says its face_ratio')


LIBRARY_BYTES = 40 * 1000 * 1000        # what the generated library may add to the repository


def check_library(bad):
    """The generated library (CONTENT.md 7.9): every finished model has a row and a grade that
    keeps it, every kept row its model and its picture, and the whole its size."""
    home = os.path.join(ROOT, 'assets', 'gen3d', 'library')
    total = 0
    for family in sorted(d for d in os.listdir(home) if os.path.isdir(os.path.join(home, d))):
        table = os.path.join(home, family, 'pieces.toml')
        if not os.path.isfile(table):
            bad.append(f'assets/gen3d/library/{family}: no pieces.toml')
            continue
        with open(table, 'rb') as f:
            rows = {r['key']: r for r in tomllib.load(f)['piece']}
        files = set(os.listdir(os.path.dirname(table))) - {'pieces.toml'}
        total += sum(os.path.getsize(os.path.join(home, family, f)) for f in files)
        for key, row in rows.items():
            kept = row.get('grade') in ('holds', 'weak')
            if row.get('grade') not in (None, 'holds', 'weak', 'failed'):
                bad.append(f'{family}/{key}: a grade is "holds", "weak" or "failed"')
            for f in (f'{key}.glb', f'{key}.jpg'):
                if kept and f not in files:
                    bad.append(f'assets/gen3d/library/{family}/{f} is not there, and its row says {row["grade"]}')
                if not kept and f in files:
                    bad.append(f'assets/gen3d/library/{family}/{f} is there, and its row does not keep it')
        for f in files:
            if os.path.splitext(f)[0] not in rows:
                bad.append(f'assets/gen3d/library/{family}/{f} is of no row')
    if total > LIBRARY_BYTES:
        bad.append(f'assets/gen3d/library: {total} bytes, over its {LIBRARY_BYTES}')


def problems():
    """Everything wrong with the tables, as lines; empty when CI's fast lane passes."""
    bad = []
    src = sources()
    check_sources(src, bad)
    pp = People()
    check_refs(pp, src, bad)
    keys = [p['key'] for p in pp.rows]
    if len(set(keys)) != len(keys):
        bad.append('people.toml: two rows with one key')
    for p in pp.rows:
        check_row(pp, p, bad)
    models = [p['model'] for p in pp.rows] + [t.get('key') for t in pp.things]
    if len(set(models)) != len(models):
        bad.append('people.toml: two rows make one model')
    for t in pp.things:
        check_thing(pp, t, bad)
    if bad:
        return bad
    for name, table in (('build', pp.build), ('cast', pp.cast)):
        if table.get('triangles', 0) > ceiling():
            bad.append(f'people.toml [{name}] triangles = {table["triangles"]} is over budgets.toml [character] '
                       f'max_triangles = {ceiling()}')
    check_props(src, bad)
    check_library(bad)
    check_creatures(pp, bad)
    check_files(pp, bad)
    check_avatars(pp, bad)
    with open(os.path.join(ART, 'blender.sh')) as f:
        if not re.search(r"^IMAGE='[^':]+@sha256:[0-9a-f]{64}'$", f.read(), re.M):
            bad.append('blender.sh: the Blender image is not named by its digest')
    return bad
