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
# INTENT 3.7: only what an open repository may ship. A new licence is a decision, not a row.
LICENCES = {'CC0-1.0': 'CC0 1.0', 'CC-BY-4.0': 'CC BY 4.0', 'CC-BY-3.0': 'CC BY 3.0'}
FRAMES = ('colossus', 'striker', 'caster', 'infiltrator')
KINDS = ('overlay', 'patch', 'helm', 'cape')
RECIPES = ('body', 'soldier')
MADE = ('obj', 'import', 'split', 'script', 'synth')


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
        self.rows = []
        for p in t['person']:
            p = dict(p)
            p.setdefault('model', p['key'])
            p.setdefault('armour_as', p['model'])
            self.rows.append(p)

    def row(self, key):
        return next(p for p in self.rows if p['key'] == key)

    def split(self, ref):
        """'<dir>/<file>' as (source key, the path under the source's unpacked/)."""
        name, _, rest = ref.partition('/')
        key, _, sub = self.dir[name].partition(':')
        return key, f'{sub}/{rest}'

    def path(self, ref):
        """'<dir>/<file>' as the file's absolute path in the cache."""
        key, sub = self.split(ref)
        return os.path.join(cache(), key, 'unpacked', sub)

    def needs(self):
        """The sources.toml keys the people are made from."""
        return sorted({v.partition(':')[0] for v in self.dir.values()})

    def piece_file(self, name):
        return self.armour[name].get('file', name)

    def outputs(self, p):
        """What a row makes, as (path under assets/content/models, kind, piece or None)."""
        out = [(f'avatars/{p["model"]}.glb', 'avatar', None)]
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


def check_refs(pp, src, bad):
    for name, v in pp.dir.items():
        if v.partition(':')[0] not in src:
            bad.append(f'people.toml [dir] {name}: {v.partition(":")[0]!r} is not a key of sources.toml')

    def ref(where, r):
        if r.partition('/')[0] not in pp.dir:
            bad.append(f'people.toml {where}: {r!r} does not start with a [dir] name')

    for name, a in pp.atlas.items():
        if 'image' in a:
            ref(f'[atlas] {name}', a['image'])
        if len(a.get('at', [])) != 4:
            bad.append(f'people.toml [atlas] {name}: `at` is x, y, width, height')
    for name, b in pp.base.items():
        for r in [b['file'], *b['skin'].values(), *b['part'].values(), *([b['beard']] if 'beard' in b else [])]:
            ref(f'[base.{name}]', r)
    for name, a in pp.armour.items():
        if a.get('kind') not in KINDS:
            bad.append(f'people.toml [armour.{name}]: kind is one of {KINDS}')
        for field in ('image', 'obj'):
            if field in a:
                ref(f'[armour.{name}]', a[field])


def check_row(pp, p, bad):
    w = f'people.toml [[person]] {p["key"]}'
    for field in ('frame', 'recipe', 'base', 'skin', 'head', 'hair', 'beard', 'hair_tint', 'clothes', 'regions',
                  'ratios', 'armour', 'markers', 'holds'):
        if field not in p:
            bad.append(f'{w}: no `{field}`')
            return
    if p['frame'] not in FRAMES:
        bad.append(f'{w}: frame {p["frame"]!r} is not one of {FRAMES}')
    if p['recipe'] not in RECIPES:
        bad.append(f'{w}: recipe {p["recipe"]!r} is not one of {RECIPES}')
    base = pp.base.get(p['base'])
    if base is None:
        bad.append(f'{w}: no [base.{p["base"]}]')
        return
    if p['skin'] not in base['skin']:
        bad.append(f'{w}: [base.{p["base"]}] has no {p["skin"]!r} skin')
    if p['beard'] and 'beard' not in base:
        bad.append(f'{w}: [base.{p["base"]}] has no beard')
    if 'scale' in p and len(p['scale']) != 3:
        bad.append(f'{w}: scale is width, height, depth')
    if (p['recipe'] == 'body') != ('scale' in p):
        bad.append(f'{w}: a "body" row has a scale, the soldier none')
    if len(p['hair_tint']) != 3:
        bad.append(f'{w}: hair_tint is r, g, b')
    parts = set(base['part']) | {'sleeves'}
    for c in p['clothes']:
        if c not in parts:
            bad.append(f'{w}: clothes: [base.{p["base"]}.part] has no {c!r}')
    for r in p['regions']:
        if r not in pp.atlas:
            bad.append(f'{w}: regions: [atlas] has no {r!r}')
    for name in p['armour']:
        a = pp.armour.get(name)
        if a is None:
            bad.append(f'{w}: no [armour.{name}]')
            continue
        for part in a.get('parts', []):
            if part not in parts:
                bad.append(f'{w}: [armour.{name}] wants the part {part!r}, which [base.{p["base"]}.part] has not')
        if a['kind'] == 'cape' and p['recipe'] != 'soldier':
            bad.append(f'{w}: the cape is cut by the soldier\'s recipe only')
    # What the spec has a place for and no step builds yet: say so instead of ignoring it.
    if p['head'] != 1.0:
        bad.append(f'{w}: head = {p["head"]}: a head\'s own scale is not built yet (CH-05)')
    if p['markers']:
        bad.append(f'{w}: markers {p["markers"]}: not built yet (CH-05)')
    if p['holds']:
        bad.append(f'{w}: holds {p["holds"]!r}: portraits are not built yet (CH-02, CH-05)')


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
    for path in sorted(named):
        if not os.path.isfile(os.path.join(MODELS, path)):
            bad.append(f'assets/content/models/{path} is named by a row ({named[path]}) and is not in the repository')
    for sub in ('avatars', 'armour', 'props'):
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
    made = {p['model']: p['frame'] for p in pp.rows}
    for model, frame in worn.items():
        if model not in made:
            bad.append(f'avatars.toml wears {model!r}, which no row of people.toml makes')
        elif made[model] != frame:
            bad.append(f'avatars.toml wears {model!r} as a {frame}, people.toml makes it a {made[model]}')
    for model in made:
        if model not in worn:
            bad.append(f'people.toml makes {model!r}, which no row of avatars.toml wears')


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
        if (p.get('made') in ('script', 'synth')) != ('ours' in p):
            bad.append(f'{w}: what is ours is made by "script" or "synth", and nothing else is')
        if p.get('made') == 'obj' and not all(k in p for k in ('scale', 'axes', 'grip', 'ratio')):
            bad.append(f'{w}: an "obj" prop says its scale, axes, grip and ratio')
        if p.get('made') == 'split' and 'face_ratio' not in p:
            bad.append(f'{w}: a "split" prop says its face_ratio')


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
    if bad:
        return bad
    if pp.build['triangles'] > ceiling():
        bad.append(f'people.toml [build] triangles = {pp.build["triangles"]} is over budgets.toml [character] '
                   f'max_triangles = {ceiling()}')
    check_props(src, bad)
    check_files(pp, bad)
    check_avatars(pp, bad)
    with open(os.path.join(ART, 'blender.sh')) as f:
        if not re.search(r"^IMAGE='[^':]+@sha256:[0-9a-f]{64}'$", f.read(), re.M):
            bad.append('blender.sh: the Blender image is not named by its digest')
    return bad
