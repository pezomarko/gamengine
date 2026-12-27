#!/usr/bin/env python3
"""The art pipeline's one command (CONTENT.md 7): from the fetched sources to the models
the repository commits.

    scripts/art/build.py people [KEY ...]     make the people of scripts/art/people.toml (all
                                              by default): each one's model, overlays, helms
                                              and patches into assets/content/models/
    scripts/art/build.py people --verify      make them in the work directory only and
                                              compare every file with the committed one,
                                              byte for byte; exit 1 if one differs
    scripts/art/build.py props [KEY ...]      make the props of scripts/art/props.toml the
                                              same way (--verify too)
    scripts/art/build.py check                the tables against the repository and the
                                              licences' section: no Docker, no sources
                                              (CI's fast lane; --self-test proves it can fail)

`people` fetches what is missing (scripts/art/fetch-sources.sh into $GM_ART_CACHE, from this
repository's mirror or the pack's own page), makes a
venv of scripts/art/requirements.txt in the cache, and runs, per row: Blender (blender.sh:
the image by its digest) to dress, cut, decimate and rig; gltf-atlas.py for the one
texture; glb-retarget.py to scale to the frame; `gm-tools model ingest` as the check the
hub would make; then the overlays, the patches (a Cycles bake) and the helms. A file that
comes out as it is committed is not touched, so after a run `git status` shows exactly
what changed. Follow a change with `gm-tools content build` (CONTENT.md 5.2).

Work files go to $GM_ART_WORK (default: a new temporary directory), one directory a row
with a log.txt; nothing but the finished models is written into the repository. gm-tools
is $GM_TOOLS, or the checkout's target/release or target/debug, or `cargo run`.
Needs python 3.11, Docker (or GM_BLENDER, blender.sh), curl.
"""
import argparse
import concurrent.futures
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True   # no __pycache__ beside the scripts
import artspec    # noqa: E402
import licenses   # noqa: E402

ART, ROOT, MODELS = artspec.ART, artspec.ROOT, artspec.MODELS
# What the importers say of images they are not given and do not need.
NOISE = ('Error: Image', 'Error: Cannot read', 'Unable to pack file')
BY_HAND = 'leave out, and say so, what needs a source that only a hand can put in the cache and is not there'


def sha(path):
    with open(path, 'rb') as f:
        return hashlib.sha256(f.read()).hexdigest()


class Run:
    """One row's work: its directory, its log, the commands."""

    def __init__(self, pp, p, work, python, tools, look=False):
        self.pp, self.p, self.python, self.tools, self.look = pp, p, python, tools, look
        self.out = os.path.join(work, p['key'])
        os.makedirs(self.out, exist_ok=True)
        for old in os.scandir(self.out):    # an earlier run's files must not stand in for this one's
            if old.is_file():
                os.unlink(old.path)
        self.log = open(os.path.join(self.out, 'log.txt'), 'w')
        self.said = []

    def f(self, name):
        return os.path.join(self.out, name)

    def say(self, line):
        self.said.append(line)

    def run(self, cmd, keep=()):
        self.log.write('$ ' + ' '.join(cmd) + '\n')
        r = subprocess.run(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        text = r.stdout
        self.log.write(text)
        self.log.flush()
        for line in text.splitlines():
            if any(k in line for k in keep) and not any(n in line for n in NOISE):
                self.say(line.strip())
        if r.returncode != 0 or 'Traceback (most recent call last)' in text:
            tail = '\n'.join(text.splitlines()[-25:])
            raise RuntimeError(f'{self.p["key"]}: failed: {" ".join(cmd)}\n{tail}\n(the whole log: {self.log.name})')

    def blender(self, script, *args, keep=()):
        self.run([os.path.join(ART, 'blender.sh'), os.path.join(ART, script), *[str(a) for a in args]], keep)

    def py(self, script, *args, keep=()):
        self.run([self.python, '-I', os.path.join(ART, script), *[str(a) for a in args]], keep)

    # -- the steps ------------------------------------------------------------------

    def part(self, name, widen=1.0):
        """A [part.*] as the Blender step takes it, for this row's base."""
        pp, base = self.pp, self.p['base']
        t = pp.part[name]
        ratio = self.p['ratios'].get(name, t['ratio'])
        ratio = ratio[base] if isinstance(ratio, dict) else ratio
        if self.p['cast'] and name not in self.p['ratios']:
            ratio *= pp.cast.get('parts', 1.0)      # the cast's clothes are cut coarser
        part = {'role': name, 'file': pp.path(t[base]), 'objects': t.get('objects'), 'material': t.get('material'),
                'ratio': ratio, 'widen': widen}
        for field in ('inflate', 'clear', 'raise', 'on_head', 'under'):
            if field in t:
                part[field] = t[field]
        return part

    def marker(self, name):
        pp = self.pp
        m = dict(pp.marker[name])
        if m['kind'] == 'part':
            return dict(self.part(m['part']), kind='part')
        if m['kind'] == 'rigid':
            m['file'] = pp.path(m['file'])
        if m['kind'] == 'plate':
            m['obj'] = pp.path(m['obj'])
        return m

    def cuts(self):
        """The cuts Blender exports, {file name: what it is made of}, in the row's order."""
        out = {}
        for name in self.p['armour']:
            a = self.pp.armour[name]
            if a['kind'] in ('overlay', 'patch'):
                out.setdefault(self.pp.piece_file(name), {'parts': [self.part(x) for x in a['parts']]})
            elif a['kind'] == 'cape':
                out[self.pp.piece_file(name)] = {'cape': {k: a[k] for k in ('bottom', 'width', 'wrap') if k in a}}
        return out

    def blender_spec(self):
        pp, p = self.pp, self.p
        base = pp.base[p['base']]
        numbers = pp.numbers(p)
        spec = {'base': pp.path(base['file']), 'out': self.out, 'budget': numbers['triangles'],
                'hair_share': p.get('hair_share', numbers['hair_share']), 'head': p['head'],
                'hair': pp.path(f'hair/{p["hair"]}.gltf') if p['hair'] else None,
                'beard': pp.path(base['beard']) if p['beard'] else None,
                'clothes': [self.part(name, widen) for name, widen in pp.worn(p)],
                'markers': [self.marker(m) for m in p['markers']],
                'cuts': {} if self.look else self.cuts(),
                'ratios': {**pp.build['ratios'], **{k: v for k, v in p['ratios'].items() if k in pp.build['ratios']}}}
        with open(self.f('spec.json'), 'w') as f:
            json.dump(spec, f, indent=1)
        return self.f('spec.json')

    def cape_of(self, kind='cape'):
        """The row's cape marker (or its crest), if it has one."""
        return next((self.pp.marker[m] for m in self.p['markers'] if self.pp.marker[m]['kind'] == kind), None)

    def swatch(self, name, c):
        self.py('cape-swatch.py', self.f(name), *c['colour'], *c['hem'])
        return self.f(name)

    def atlas(self, src, dst):
        """The person's one texture: every region of [atlas], the row's skin, cloth and cape in theirs."""
        pp, p = self.pp, self.p
        base = pp.base[p['base']]
        side = pp.numbers(p)['atlas']
        args = [src, dst, '--size', side]
        for material, r in pp.atlas.items():
            tint = p['tints'].get(material)
            if r.get('skin'):
                image = pp.path(base['skin'][p['skin']])
                if p['skin_grey']:
                    args += ['--grey', f'{material}={p["skin_grey"]}']
            elif r.get('cloth'):
                image = pp.path(pp.cloth[p['cloth']]['image'])
                tint = tint or p['cloth_tint']
            elif r.get('swatch'):
                if self.cape_of() is None:
                    continue
                image = self.swatch('T_Cape_own.png', self.cape_of())
            elif r.get('palette'):
                # The plates' flat colours, as the Blender step listed them.
                if not os.path.exists(self.f('palette.json')):
                    continue
                self.py('palette.py', self.f('palette.json'), self.f('T_Palette.png'))
                image = self.f('T_Palette.png')
            elif r.get('crest'):
                crest = self.cape_of('crest')
                if crest is None:
                    continue
                image = self.swatch('T_Crest.png', {'colour': crest['colour'], 'hem': crest['colour']})
            else:
                image = pp.path(p['images'].get(material, r['image']))
            if material in p['greys']:
                args += ['--grey', f'{material}={p["greys"][material]}']
            # (The table's rectangles are of a 1024 atlas; a smaller one keeps the layout.)
            at = [x * side // 1024 for x in r['at']]
            args += ['--region', f'{material}={image}:' + ','.join(str(x) for x in at)]
            if r.get('crop'):
                args += ['--crop', material]
            if r.get('tint') == 'hair':
                tint = p['hair_tint']
            elif 'tint' in r:
                tint = tint or r['tint']
            if tint:
                args += ['--tint', f'{material}=' + ','.join(str(x) for x in tint)]
        self.py('gltf-atlas.py', *args, keep=('bytes',))

    def scaled(self, src, dst):
        """Scale a file as the person is scaled."""
        self.py('glb-retarget.py', src, dst, '--scale', *self.p['scale'])

    def ingest(self, glb):
        self.run([*self.tools, 'model', 'ingest', '--frame', self.p['frame'], glb, '--out', self.out],
                 keep=('ACCEPTED', 'REFUSED', 'coverage', ' id ', 'violation', 'triangles', 'pivot', 'vertex'))

    def overlay(self, name):
        a, stem = self.pp.armour[name], self.pp.piece_file(name)
        side = self.pp.build['overlay_atlas']
        args = [self.f(f'{stem}.glb'), self.f(f'{stem}_atlas.glb'), '--size', side,
                '--region', f'{a["material"]}={self.pp.path(a["image"])}:0,0,{side},{side}']
        if 'tint' in a:
            args += ['--tint', f'{a["material"]}=' + ','.join(str(x) for x in a['tint'])]
        self.py('gltf-atlas.py', *args)
        final = self.f(f'{stem}_{self.p["armour_as"]}.glb')
        self.scaled(self.f(f'{stem}_atlas.glb'), final)
        return final

    def cape(self, name):
        a, stem = self.pp.armour[name], self.pp.piece_file(name)
        self.py('gltf-atlas.py', self.f(f'{stem}.glb'), self.f(f'{stem}_atlas.glb'), '--size', 64,
                '--region', f'{a["material"]}={self.swatch("T_Cape_item.png", a)}:0,0,64,64')
        final = self.f(f'{stem}_{self.p["armour_as"]}.glb')
        self.scaled(self.f(f'{stem}_atlas.glb'), final)
        return final

    def patch(self, name, body):
        """The cut baked onto the person's own atlas where it hangs over it (LOOK.md 6.6)."""
        a, stem = self.pp.armour[name], self.pp.piece_file(name)
        self.scaled(self.f(f'{stem}.glb'), self.f(f'{stem}_scaled.glb'))
        self.blender('blender-bake-patch.py', body, self.f(f'bake_{stem}'), self.pp.build['atlas'],
                     f'{self.f(f"{stem}_scaled.glb")}={self.pp.path(a["image"])}', keep=('PIECE',))
        final = self.f(f'{stem}_{self.p["model"]}.png')
        self.py('patch-join.py', self.f(f'bake_{stem}'), final, keep=('coverage',))
        return final

    def helm(self, name, rig):
        a, stem = self.pp.armour[name], self.pp.piece_file(name)
        final = self.f(f'{stem}_{self.p["armour_as"]}.glb')
        self.blender('blender-rigid-overlay.py', rig, self.pp.path(a['obj']), final, a['bone'], a['width'],
                     0, 0, a['lift'], 1.0, keep=('TRIS',))
        return final

    def thing(self):
        """A [[thing]]: the repository's own model bound to a person's skeleton in bands."""
        pp, t = self.pp, self.p
        # (Blender sees the cache and the work directory, not the repository: blender.sh.)
        shutil.copyfile(os.path.join(ROOT, t['file']), self.f('thing.glb'))
        spec = {'base': pp.path(pp.base[t['base']]['file']), 'file': self.f('thing.glb'),
                'height': t['height'], 'bands': t['bands'], 'out': self.out}
        with open(self.f('spec.json'), 'w') as f:
            json.dump(spec, f, indent=1)
        self.blender('blender-thing.py', self.f('spec.json'), keep=('TRIS',))
        body = self.f(f'{t["key"]}_final.glb')
        self.scaled(self.f('body.glb'), body)
        if self.look:
            self.blender('blender-preview.py', self.f('look.png'), 900, body)
        try:
            self.ingest(body)
        except RuntimeError as e:
            if not self.look:
                raise
            self.say('NOT ACCEPTED: ' + ' | '.join(str(e).splitlines()[1:8]))
        self.log.close()
        return {f'creatures/{t["key"]}.glb': body}

    def make(self, previews):
        """Every file of the row, as {path under models/: the file made}."""
        pp, p = self.pp, self.p
        if p.get('thing'):
            return self.thing()
        spec = self.blender_spec()
        self.blender('blender-body.py', spec, keep=('SKIN', 'HAIR ratio', 'PART', 'TRIS'))
        self.atlas(self.f('body.glb'), self.f('body_atlas.glb'))
        body = self.f(f'{p["model"]}_final.glb')
        self.scaled(self.f('body_atlas.glb'), body)
        made = {f'{pp.home(p)}/{p["model"]}.glb': body}
        if self.look:
            # The picture first, and a refusal is a line to read, not the end: a row is
            # being shaped.
            self.blender('blender-preview.py', self.f('look.png'), 900, body)
            try:
                self.ingest(body)
            except RuntimeError as e:
                self.say('NOT ACCEPTED: ' + ' | '.join(str(e).splitlines()[1:8]))
            self.log.close()
            return made
        self.ingest(body)
        skull = self.f('head_scaled.glb')
        self.scaled(self.f('head.glb'), skull)
        for path, kind, name in pp.outputs(p)[1:]:
            if kind == 'overlay':
                made[path] = self.overlay(name)
            elif kind == 'cape':
                made[path] = self.cape(name)
            elif kind == 'patch':
                made[path] = self.patch(name, body)
            elif kind == 'helm':
                made[path] = self.helm(name, skull)
        if previews:
            worn = [f for path, f in made.items() if path.startswith(('armour/hood', 'armour/robe'))]
            self.blender('blender-preview.py', self.f('bare.png'), 640, body)
            self.blender('blender-preview.py', self.f('dressed.png'), 640, body, *worn)
        self.log.close()
        return made


def venv(cache):
    """The helpers' python: a venv of requirements.txt, made once in the cache."""
    with open(os.path.join(ART, 'requirements.txt'), 'rb') as f:
        tag = hashlib.sha256(f.read() + sys.version.encode()).hexdigest()[:12]
    home = os.path.join(cache, f'venv-{tag}')
    python = os.path.join(home, 'bin', 'python')
    if not os.path.exists(os.path.join(home, 'ok')):
        print(f'build: making the venv {home}')
        subprocess.run([sys.executable, '-m', 'venv', '--clear', home], check=True)
        subprocess.run([python, '-m', 'pip', 'install', '-q', '--disable-pip-version-check', '-r',
                        os.path.join(ART, 'requirements.txt')], check=True)
        open(os.path.join(home, 'ok'), 'w').close()
    return python


def gm_tools():
    if os.environ.get('GM_TOOLS'):
        return [os.environ['GM_TOOLS']]
    for kind in ('release', 'debug'):
        exe = os.path.join(ROOT, 'target', kind, 'gm-tools')
        if os.path.exists(exe):
            return [exe]
    return ['cargo', 'run', '-q', '--manifest-path', os.path.join(ROOT, 'Cargo.toml'), '-p', 'gm-tools', '--locked', '--']


def by_hand_and_away(keys):
    """Of the sources named, those only a hand can put in the cache (no script can fetch them
    from their page and no mirror has them) that are not there."""
    src = artspec.sources()
    return [k for k in keys if src[k].get('hand') and not src[k].get('mirror')
            and not os.path.isfile(os.path.join(artspec.cache(), k, src[k]['file']))]


def fetch(keys):
    if keys and subprocess.run([os.path.join(ART, 'fetch-sources.sh'), *keys]).returncode != 0:
        sys.exit('build: the sources are not all in the cache (see above)')


def work_dir():
    """$GM_ART_WORK or a new temporary directory, absolute (Docker mounts it), for blender.sh too."""
    work = os.path.abspath(os.environ.get('GM_ART_WORK') or tempfile.mkdtemp(prefix='gm-art-'))
    os.makedirs(work, exist_ok=True)
    os.environ['GM_ART_WORK'] = work
    return work


def one(pp, p, work, python, tools, previews, look):
    t = time.time()
    r = Run(pp, p, work, python, tools, look)
    made = r.make(previews)
    return p['key'], made, r.said, time.time() - t


def people(args):
    pp = artspec.People()
    everybody = pp.rows + pp.things
    known = [p['key'] for p in everybody]
    for k in args.keys:
        if k not in known:
            sys.exit(f'build: no row {k!r} in people.toml (the rows: {", ".join(known)})')
    rows = [p for p in everybody if not args.keys or p['key'] in args.keys]
    bad = artspec.problems()
    if bad and not args.verify:
        # A new row's files are not committed yet: that is what this run is for.
        bad = [b for b in bad if 'is not in the repository' not in b and 'of avatars.toml wears' not in b]
    if bad:
        sys.exit('build: the tables are wrong:\n  ' + '\n  '.join(bad))
    cache = artspec.cache()
    if os.path.commonpath([os.path.realpath(cache), os.path.realpath(ROOT)]) == os.path.realpath(ROOT):
        sys.exit(f'build: the cache {cache} is inside the repository')
    if not args.no_fetch:
        away = by_hand_and_away(pp.needs()) if args.skip_by_hand else []
        if away:
            print(f'build: SKIPPED every person: {", ".join(away)} is put in the cache by hand and is not there '
                  '(CONTENT.md 7.2)')
            return
        fetch(pp.needs())
    work = work_dir()
    python, tools = venv(cache), gm_tools()
    print(f'build: {len(rows)} of {len(everybody)} rows, work in {work}, Blender {blender_image()}')
    start, table, failed = time.time(), [], []
    with concurrent.futures.ThreadPoolExecutor(max_workers=max(1, args.jobs)) as pool:
        jobs = [pool.submit(one, pp, p, work, python, tools, args.previews, args.look) for p in rows]
        for job in concurrent.futures.as_completed(jobs):
            try:
                key, made, said, took = job.result()
            except RuntimeError as e:
                failed.append(str(e))
                continue
            print(f'== {key}: {took:.0f} s')
            for line in said:
                print('    ' + line)
            table += [(key, path, f) for path, f in made.items()]
    if args.look:
        for key, _, f in sorted(table):
            print(f'build: {key}: {os.path.dirname(f)}/look_front.png, look_side.png, look_back.png (nothing written to the repository)')
        if failed:
            sys.exit('build: FAILED\n' + '\n'.join(failed))
        return
    changed = report(table, args.verify)
    print(f'build: {len(table)} files of {len(rows) - len(failed)} rows in {time.time() - start:.0f} s, '
          f'{len(table) - changed} as committed, {changed} {"differ" if args.verify else "written"}')
    if failed:
        sys.exit('build: FAILED\n' + '\n'.join(failed))
    if args.verify and changed:
        sys.exit(1)
    if changed:
        print('build: now `cargo run -q -p gm-tools -- content build` and `scripts/art/licenses.py` (CONTENT.md 7.3)')


def report(table, verify):
    """Compare what was made with what is committed; write what differs unless verifying."""
    pp = artspec.People()
    order = {p['key']: i for i, p in enumerate(pp.rows + pp.things)}
    changed = 0
    print(f'{"row":<10} {"file":<38} {"bytes":>8}  {"sha256":<12}  against the repository')
    for key, path, f in sorted(table, key=lambda r: (order[r[0]], r[1])):
        dst = os.path.join(MODELS, path)
        if not os.path.exists(dst):
            state = 'NEW'
        elif sha(dst) == sha(f):
            state = 'identical'
        else:
            state = f'DIFFERS (committed {os.path.getsize(dst)} bytes, {sha(dst)[:12]})'
        print(f'{key:<10} {path:<38} {os.path.getsize(f):>8}  {sha(f)[:12]}  {state}')
        if state != 'identical':
            changed += 1
            if not verify:
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                shutil.copyfile(f, dst)
    return changed


def prop_file(src, p, f):
    """A file of a prop's source in the cache (a source that is one file has no unpacked/)."""
    row = src[p['source']]
    return os.path.join(artspec.cache(), p['source'], 'unpacked' if row['unpack'] else '', f)


def prop(src, p, work, python, tools):
    """One prop made in its work directory."""
    out = os.path.join(work, 'props', p['key'])
    os.makedirs(out, exist_ok=True)
    glb = os.path.join(out, f'{p["key"]}.glb')
    imported = os.path.join(out, 'content', 'models', 'props', f'{p["key"]}.glb')
    blender = os.path.join(ART, 'blender.sh')
    if p['made'] == 'synth':
        cmds = [[*tools, 'content', 'synth', p['key'], '--out', glb]]
    elif p['made'] == 'script':
        cmds = [[python, '-I', os.path.join(ART, 'made-prop.py'), p['key'], glb]]
    elif p['made'] == 'import':
        cmds, glb = [[*tools, 'content', 'import', 'prop', p['key'], prop_file(src, p, p['files'][0]), '--dir',
                      os.path.join(out, 'content')]], imported
    elif p['made'] == 'split':
        cmds = [[blender, os.path.join(ART, 'blender-quaternius-warrior.py'), prop_file(src, p, p['files'][0]),
                 os.path.join(out, 'body.glb'), glb, str(p['face_ratio'])],
                [*tools, 'content', 'import', 'prop', p['key'], glb, '--dir', os.path.join(out, 'content')]]
        glb = imported
    else:
        cmds = [[blender, os.path.join(ART, 'blender-obj-prop.py'), prop_file(src, p, p['files'][0]), glb,
                 str(p['scale']), p['axes'], *[str(x) for x in p['grip']], str(p['ratio'])]]
    with open(os.path.join(out, 'log.txt'), 'w') as log:
        for cmd in cmds:
            log.write('$ ' + ' '.join(cmd) + '\n')
            log.flush()
            if subprocess.run(cmd, stdout=log, stderr=subprocess.STDOUT).returncode != 0:
                raise RuntimeError(f'{p["key"]}: failed: {" ".join(cmd)} (the log: {log.name})')
    return glb


def props(args):
    rows = artspec.props()
    known = [p['key'] for p in rows]
    for k in args.keys:
        if k not in known:
            sys.exit(f'build: no row {k!r} in props.toml (the rows: {", ".join(known)})')
    rows = [p for p in rows if not args.keys or p['key'] in args.keys]
    # A generated prop is made where its raw mesh is (scripts/art/gen3d/finish.py): the
    # raw mesh is megabytes of a GPU's work and is not in the repository (CONTENT.md 7.8).
    given = [p['key'] for p in rows if p['made'] == 'gen3d']
    rows = [p for p in rows if p['made'] != 'gen3d']
    if given:
        print(f'build: NOT REMADE {", ".join(given)}: generated (scripts/art/gen3d), kept as committed')
    src, bad = artspec.sources(), []
    artspec.check_sources(src, bad)
    artspec.check_props(src, bad)
    if bad:
        sys.exit('build: the tables are wrong:\n  ' + '\n  '.join(bad))
    if not args.no_fetch:
        need = sorted({p['source'] for p in rows if 'source' in p})
        away = by_hand_and_away(need) if args.skip_by_hand else []
        skipped = [p['key'] for p in rows if p.get('source') in away]
        rows = [p for p in rows if p.get('source') not in away]
        if skipped:
            print(f'build: SKIPPED {", ".join(skipped)}: {", ".join(away)} is put in the cache by hand and is not '
                  'there (CONTENT.md 7.2)')
        fetch([k for k in need if k not in away])
    work = work_dir()
    tools, start, changed = gm_tools(), time.time(), 0
    python = venv(artspec.cache()) if any(p['made'] == 'script' for p in rows) else None
    print(f'{"prop":<14} {"bytes":>8}  {"sha256":<12}  against the repository')
    for p in rows:
        glb = prop(src, p, work, python, tools)
        dst = os.path.join(MODELS, 'props', f'{p["key"]}.glb')
        same = os.path.exists(dst) and sha(dst) == sha(glb)
        print(f'{p["key"]:<14} {os.path.getsize(glb):>8}  {sha(glb)[:12]}  {"identical" if same else "DIFFERS"}')
        if not same:
            changed += 1
            if not args.verify:
                os.makedirs(os.path.dirname(dst), exist_ok=True)
                shutil.copyfile(glb, dst)
    print(f'build: {len(rows)} props in {time.time() - start:.0f} s, {len(rows) - changed} as committed, {changed} '
          f'{"differ" if args.verify else "written"}')
    if args.verify and changed:
        sys.exit(1)


def blender_image():
    if os.environ.get('GM_BLENDER'):
        return os.environ['GM_BLENDER']
    return subprocess.run([os.path.join(ART, 'blender.sh'), '--image'], capture_output=True, text=True,
                          env={**os.environ, 'GM_ART_WORK': '.'}).stdout.strip()


def self_test_fetch():
    """fetch-sources.sh against a table and files of its own (`file://`, no network): the mirror
    is asked first, whatever a place gives is checked, and a wrong file never gets the
    archive's name in the cache."""
    with tempfile.TemporaryDirectory(prefix='gm-art-fetch-') as d:
        for name in ('mirror', 'origin'):
            os.mkdir(os.path.join(d, name))
        right = b'the pinned file'
        rows = []

        def row(key, mirror, origin, hand=''):
            for place, data in (('mirror', mirror), ('origin', origin)):
                if data is not None:
                    with open(os.path.join(d, place, key), 'wb') as f:
                        f.write(data)
            rows.append(f'[[source]]\nkey = "{key}"\nurl = "file://{d}/origin/{key}"\nmirror = "file://{d}/mirror/{key}"\n'
                        f'file = "a file"\nbytes = {len(right)}\nsha256 = "{hashlib.sha256(right).hexdigest()}"\n'
                        f'unpack = ""\n' + (f'hand = "{hand}"\n' if hand else ''))

        row('both', right, b'the origin was asked')
        row('mirror-gone', None, right)
        row('mirror-wrong', b'the other file', right)
        row('hand-mirrored', right, None, hand='ask somebody')
        row('hand-gone', None, None, hand='ask somebody')
        row('both-wrong', b'the other file', b'the other file')
        row('cache-wrong', right, right)
        table, cache = os.path.join(d, 'sources.toml'), os.path.join(d, 'cache')
        with open(table, 'w') as f:
            f.write('\n'.join(rows))
        os.makedirs(os.path.join(cache, 'cache-wrong'))
        with open(os.path.join(cache, 'cache-wrong', 'a file'), 'wb') as f:
            f.write(b'the other file')

        def run(key):
            r = subprocess.run([os.path.join(ART, 'fetch-sources.sh'), key], capture_output=True, text=True,
                               env={**os.environ, 'GM_ART_SOURCES': table, 'GM_ART_CACHE': cache})
            return r.returncode, r.stdout + r.stderr, sorted(os.listdir(os.path.join(cache, key)))

        for key in ('both', 'mirror-gone', 'mirror-wrong', 'hand-mirrored'):
            code, said, there = run(key)
            assert code == 0 and there == ['a file'], (key, code, said, there)
            assert ('not the pinned file' in said) == (key == 'mirror-wrong'), (key, said)
            with open(os.path.join(cache, key, 'a file'), 'rb') as f:
                assert f.read() == right, key
        for key, why in (('hand-gone', 'ask somebody'), ('both-wrong', 'not the pinned file')):
            code, said, there = run(key)
            assert code == 1 and why in said and there == [], (key, code, said, there)
        code, said, there = run('cache-wrong')
        assert code == 1 and 'move it away' in said and there == ['a file'], (code, said, there)


def self_test():
    """The check must fail when it should: a row without its file, a file without a row, a
    licence the intent does not allow, a credit that is not the tables'."""
    pp, bad = artspec.People(), []
    ghost = dict(pp.row('elder'), key='nobody', model='nobody', armour_as='nobody')
    pp.rows.append(ghost)
    artspec.check_files(pp, bad)
    assert any('avatars/nobody.glb is named by a row' in b for b in bad), bad
    pp.rows[:] = [p for p in pp.rows if p['key'] not in ('nobody', 'elder')]
    bad = []
    artspec.check_files(pp, bad)
    assert any('avatars/elder.glb is no row' in b for b in bad), bad
    src, bad = artspec.sources(), []
    next(iter(src.values()))['licence'] = 'CC-BY-NC-4.0'
    artspec.check_sources(src, bad)
    assert any('INTENT 3.7' in b for b in bad), bad
    # A mirror that is no release of ours, or of a file that is not CC0.
    src, bad = artspec.sources(), []
    first, second = [s for s in src.values() if 'mirror' in s][:2]
    first['mirror'] = first['url']
    second['licence'] = 'CC-BY-4.0'
    artspec.check_sources(src, bad)
    assert any(first['key'] in b and '`mirror` is ' in b for b in bad), bad
    assert any(second['key'] in b and 'only a CC0 file is mirrored' in b for b in bad), bad
    credits = licenses.Credits()
    credits.pp.row('elder')['hair'] = 'Hair_Long'
    assert credits.text() != licenses.split()[1], 'a changed row did not change the credits'
    row = dict(artspec.People().row('elder'), holds='wand', clothes=['shirt', 'shoes'])
    bad = []
    artspec.check_row(artspec.People(), row, bad)
    assert any('no portrait is rendered' in b for b in bad) and any('without `legs`' in b for b in bad), bad
    # The cast: a model in creatures/ that is no row's, and one of the cast with armour cut for it.
    pp, bad = artspec.People(), []
    pp.rows[:] = [p for p in pp.rows if p['key'] != 'warden']
    artspec.check_files(pp, bad)
    assert any('creatures/warden.glb is no row' in b for b in bad), bad
    row, bad = dict(artspec.People().row('warden'), armour=['hood']), []
    artspec.check_row(artspec.People(), row, bad)
    assert any('no armour is cut for it' in b for b in bad), bad
    self_test_fetch()
    print('art check: self-test OK (9 faults of the tables, 7 fetches: each as it should)')


def check(args):
    if args.self_test:
        return self_test()
    bad = artspec.problems()
    if not bad and not licenses.current():
        bad.append('assets/content/LICENSES.md: the generated sections are not what the tables give: '
                   'run scripts/art/licenses.py and commit the file')
    if bad:
        sys.exit('art check: FAILED\n  ' + '\n  '.join(bad))
    pp = artspec.People()
    files = sum(len(pp.outputs(p)) for p in pp.rows)
    src = artspec.sources().values()
    print(f'art check: OK ({len(src)} sources, {sum("mirror" in s for s in src)} mirrored, {len(pp.rows)} people with {files} files, '
          f'{len(artspec.props())} props, the licences current)')


# The archives scripts/art/textures.py cuts the world's tiles from (CONTENT.md 15.3).
TILE_SOURCES = ['polyhaven-brown-mud', 'polyhaven-dirt-floor', 'polyhaven-farm-soil', 'polyhaven-forest-leaves-02',
                'polyhaven-river-small-rocks', 'polyhaven-rock-face', 'polyhaven-rocky-trail', 'polyhaven-rusty-metal-02',
                'polyhaven-stony-dirt-path', 'quaternius-fantasy-props', 'quaternius-medieval-village',
                'quaternius-stylized-nature']


def textures(args):
    """The world's tiles: assets/textures/src/*.png and textures.toml, from their sources."""
    src, bad = artspec.sources(), []
    artspec.check_sources(src, bad)
    bad += [f'textures: no source {k} in sources.toml' for k in TILE_SOURCES if k not in src]
    if bad:
        sys.exit('build: the tables are wrong:\n  ' + '\n  '.join(bad))
    if not args.no_fetch:
        fetch(TILE_SOURCES)
    cmd = [venv(artspec.cache()), os.path.join(ART, 'textures.py'), '--cache', artspec.cache(), *args.names]
    if args.verify:
        cmd.append('--verify')
    if args.sheet:
        cmd += ['--sheet', args.sheet]
    if subprocess.run(cmd).returncode != 0:
        sys.exit(1)
    if not args.verify:
        print('build: the pictures are written; now `gm-tools wad make` and `gm-tools art build` (CONTENT.md 15)')


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest='command', required=True)
    p = sub.add_parser('people', help='make the people of people.toml')
    p.add_argument('keys', nargs='*', metavar='KEY')
    p.add_argument('--verify', action='store_true', help='compare with the committed files, write nothing')
    p.add_argument('--jobs', type=int, default=1, help='rows made at once (default 1)')
    p.add_argument('--no-fetch', action='store_true', help='the sources are in the cache: do not ask')
    p.add_argument('--skip-by-hand', action='store_true', help=BY_HAND)
    p.add_argument('--previews', action='store_true', help='render each person bare of armour and in the hood and robe')
    p.add_argument('--look', action='store_true',
                   help='the person alone (no armour), rendered front, side and back into its work directory; writes nothing')
    p.set_defaults(run=people)
    q = sub.add_parser('props', help='make the props of props.toml')
    q.add_argument('keys', nargs='*', metavar='KEY')
    q.add_argument('--verify', action='store_true', help='compare with the committed files, write nothing')
    q.add_argument('--no-fetch', action='store_true', help='the sources are in the cache: do not ask')
    q.add_argument('--skip-by-hand', action='store_true', help=BY_HAND)
    q.set_defaults(run=props)
    t = sub.add_parser('textures', help="make the world's tiles (assets/textures/src) from their sources")
    t.add_argument('names', nargs='*', metavar='NAME')
    t.add_argument('--verify', action='store_true', help='compare with the committed pictures, write nothing')
    t.add_argument('--no-fetch', action='store_true', help='the sources are in the cache: do not ask')
    t.add_argument('--sheet', metavar='FILE', help='also write every tile made on one sheet')
    t.set_defaults(run=textures)
    c = sub.add_parser('check', help='the tables against the repository (no Docker)')
    c.add_argument('--self-test', action='store_true', help='prove that the check fails when it should')
    c.set_defaults(run=check)
    args = ap.parse_args()
    sys.stdout.reconfigure(line_buffering=True)   # a log file sees each row as it ends
    args.run(args)


if __name__ == '__main__':
    main()
