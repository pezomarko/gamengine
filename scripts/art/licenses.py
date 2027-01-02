#!/usr/bin/env python3
"""The models' credits in assets/content/LICENSES.md, written from the tables: every source
of scripts/art/sources.toml (where it is from, under what terms, which file by size and
SHA-256) and every model a row of people.toml or props.toml makes (which of the sources'
files it is made of, by which scripts). No row of that section is written by hand.

    scripts/art/licenses.py            rewrite the section between the two art: markers
    scripts/art/licenses.py --check    exit 1 if the file is not what the tables give
                                       (scripts/art/build.py check runs this in CI)

Standard library only.
"""
import os
import sys

sys.dont_write_bytecode = True   # no __pycache__ beside the scripts
import artspec    # noqa: E402

FILE = os.path.join(artspec.CONTENT, 'LICENSES.md')
BEGIN = '<!-- art:begin: scripts/art/licenses.py writes everything from here to art:end -->'
END = '<!-- art:end -->'
OURS = 'CC-BY-SA 4.0'


def tick(names):
    return ', '.join(f'`{n}`' for n in names)


class Credits:
    def __init__(self):
        self.src = artspec.sources()
        self.pp = artspec.People()

    def title(self, key):
        """A source's name as the table cites it: the pack in italics, then its author."""
        name, _, by = self.src[key]['name'].partition(', by ')
        return f'*{name}*' + (f' ({by})' if by else '')

    def licence(self, keys):
        return ', '.join(sorted({OURS if k == artspec.OURS else artspec.LICENCES[self.src[k]['licence']] for k in keys}))

    def of(self, refs):
        """'<dir>/<file>' references as "`a`, `b` of *Pack*; `c` of *Other*" and the keys."""
        by = {}
        for r in refs:
            key, sub = self.pp.split(r)
            by.setdefault(key, [])
            if os.path.basename(sub) not in by[key]:
                by[key].append(os.path.basename(sub))
        return '; '.join(f'{tick(files)} of ours (generated: `scripts/art/gen3d/pieces.toml`)' if key == artspec.OURS
                         else f'{tick(files)} of {self.title(key)}' for key, files in by.items()), list(by)

    def person(self, p):
        """The rows of a person: its model, then each piece cut for it."""
        pp = self.pp
        what, keys = self.of(pp.part_refs(p) + [r['image'] for r in pp.atlas.values() if 'image' in r
                                                 and not r.get('crop')])
        tint = ', '.join(f'{x:g}' for x in p['hair_tint'])
        cloth = ', '.join(f'{x:g}' for x in p['cloth_tint'])
        ours = [m for m in p['markers'] if pp.marker[m]['kind'] == 'cape']
        crest = [m for m in p['markers'] if pp.marker[m]['kind'] == 'crest']
        plates = [m for m in p['markers'] if pp.marker[m]['kind'] == 'plate']
        numbers = pp.numbers(p)
        w, h, d = (f'{x:g}' for x in p['scale'])
        made = (f'the {p["key"]}, dressed: {what}; made by `blender-body.py` (one armature, the bones renamed to '
                f'MODELS.md 2, the prop bones added, the skin under the clothes cut, fitted to '
                f'{numbers["triangles"]:,} triangles'
                + (f', the head {p["head"]:g} of the base\'s' if p['head'] != 1.0 else '')
                + (f', with a cape of ours (`{ours[0]}`, its swatch drawn by `cape-swatch.py`)' if ours else '')
                + (f', the plates ({tick(plates)}) fitted to their bones and their flat colours laid into the '
                   f'atlas by `palette.py`' if plates else '')
                + (f', with a crest of ours (`{crest[0]}`)' if crest else '')
                + f'), `gltf-atlas.py` (one {numbers["atlas"]} texel atlas, the hair tinted {tint}, the clothes '
                f'{cloth}'
                + ''.join(f', `{m}` {", ".join(f"{x:g}" for x in t)}' for m, t in p['tints'].items())
                + f') and `glb-retarget.py` (scaled {w} wide, {h} tall, {d} deep); a {p["frame"]}'
                + (', one of the cast' if p['cast'] else ''))
        rows = [(pp.outputs(p)[0][0], made, self.licence(keys))]
        for path, kind, name in pp.outputs(p)[1:]:
            a = pp.armour[name]
            if kind == 'cape':
                rows.append((path, f'ours: a cloth plane `blender-body.py` hangs from the {p["key"]}\'s shoulders, its '
                             'swatch drawn by `cape-swatch.py`', OURS))
                continue
            if kind == 'helm':
                what, keys = self.of([a['obj']])
                how = (f'bound whole to the {p["key"]}\'s `{a["bone"]}` by `blender-rigid-overlay.py`, '
                       f'{a["width"]:g} times its width')
            else:
                what, keys = self.of([pp.part_ref(p, part) for part in a['parts']] + [a['image']])
                how = (f'cut for the {p["key"]} by `blender-body.py`, its texture packed by `gltf-atlas.py`'
                       if kind == 'overlay' else
                       f'cut for the {p["key"]} by `blender-body.py` and baked onto the {p["key"]}\'s atlas by '
                       '`blender-bake-patch.py` and `patch-join.py`')
            rows.append((path, f'{what}; {how}', self.licence(keys)))
        return rows

    def prop(self, p):
        path = f'props/{p["key"]}.glb'
        note = f' ({p["note"]})' if p.get('note') else ''
        if 'ours' in p:
            return path, f'ours: `{p["ours"]}`{note}', OURS
        how = {'obj': '`blender-obj-prop.py` (flat colours, so `gm-tools content build` gives it swatches)',
               'import': '`gm-tools content import prop` (the files packed into one `.glb`, unchanged otherwise)',
               'split': '`blender-quaternius-warrior.py` (the mesh split off the character\'s file)'}[p['made']]
        files = tick(os.path.basename(f) for f in p['files'])
        return path, f'{files} of {self.title(p["source"])}; {how}{note}', self.licence([p['source']])

    def text(self):
        out = [BEGIN, '', '### The sources', '',
               'Every third-party file the art pipelines read (`scripts/art/sources.toml`; '
               '`scripts/art/fetch-sources.sh` fetches each and refuses any other bytes).', '',
               '| Source | Licence | From | File | Bytes | SHA-256 |', '|---|---|---|---|---|---|']
        for key, s in self.src.items():
            out.append(f'| {self.title(key)} (`{key}`) | {artspec.LICENCES[s["licence"]]} | {s["url"]} | '
                       f'`{s["file"]}` | {s["bytes"]:,} | `{s["sha256"]}` |')
        out += ['', '### The files', '',
                'One row a file under `models/` (`scripts/art/people.toml`, `scripts/art/props.toml`). The '
                'scripts named are in `scripts/art/`.', '',
                '| File | From | Licence |', '|---|---|---|']
        rows = [r for p in self.pp.rows for r in self.person(p)]
        rows += [(f'creatures/{t["key"]}.glb',
                  f'the {t["key"]}: {t["credit"]}; bound to the {t["base"]}\'s skeleton in bands of its height '
                  f'({", ".join(f"`{b}` to {top:g}" for b, top in t["bands"])}) by `blender-thing.py`; a {t["frame"]}',
                  artspec.LICENCES[t['licence']]) for t in self.pp.things]
        made, creatures = artspec.creatures()
        rows += [(f'creatures/{r["key"]}.glb',
                  f'ours, generated {made["date"]} (`assets/gen3d/creatures/creatures.toml`): a picture painted by '
                  f'{made["picture"]}, made a shape by {made["shape"]}, which sees through {made["eye"]}; its hands the '
                  f'{r["hands"]}\'s ({made["hands"]}); cut, bound and painted by `gen3d/creature.py`; a {r["frame"]}', OURS)
                 for r in creatures]
        rows += [self.prop(p) for p in artspec.props()]
        out += [f'| `{path}` | {what} | {licence} |' for path, what, licence in rows]
        out += ['', END]
        return '\n'.join(out)


def split():
    """LICENSES.md as (before the section, the section, after it)."""
    with open(FILE) as f:
        doc = f.read()
    if BEGIN not in doc or END not in doc:
        sys.exit(f'licenses: {FILE} has lost its art:begin / art:end markers')
    head, rest = doc.split(BEGIN, 1)
    old, tail = rest.split(END, 1)
    return head, BEGIN + old + END, tail


def current():
    return split()[1] == Credits().text()


def main():
    head, old, tail = split()
    new = Credits().text()
    if '--check' in sys.argv[1:]:
        if old != new:
            sys.exit('licenses: assets/content/LICENSES.md is not what the tables give: run scripts/art/licenses.py')
        print('licenses: current')
        return
    if old != new:
        with open(FILE, 'w') as f:
            f.write(head + new + tail)
    print(f'licenses: {"written" if old != new else "current"} ({new.count(chr(10) + "| `")} files credited)')


if __name__ == '__main__':
    main()
