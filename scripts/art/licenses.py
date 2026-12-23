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
        return ', '.join(sorted({artspec.LICENCES[self.src[k]['licence']] for k in keys}))

    def of(self, refs):
        """'<dir>/<file>' references as "`a`, `b` of *Pack*; `c` of *Other*" and the keys."""
        by = {}
        for r in refs:
            key, sub = self.pp.split(r)
            by.setdefault(key, [])
            if os.path.basename(sub) not in by[key]:
                by[key].append(os.path.basename(sub))
        return '; '.join(f'{tick(files)} of {self.title(key)}' for key, files in by.items()), list(by)

    def part_refs(self, p, parts):
        base = self.pp.base[p['base']]['part']
        return [base['peasant_arms' if part == 'sleeves' else part] for part in parts]

    def person(self, p):
        """The rows of a person: its model, then each piece cut for it."""
        pp = self.pp
        base = pp.base[p['base']]
        soldier = p['recipe'] == 'soldier'
        script = 'blender-soldier.py' if soldier else 'blender-body.py'
        refs = [base['file']] + ([f'hair/{p["hair"]}.gltf'] if p['hair'] else [])
        refs += [base['beard']] if p['beard'] else []
        refs += [base['skin'][p['skin']]] + [pp.atlas[r]['image'] for r in p['regions'] if r != 'skin']
        refs += self.part_refs(p, p['clothes'])
        what, keys = self.of(refs)
        tint = ', '.join(f'{x:g}' for x in p['hair_tint'])
        fit = (f'decimated at his own ratios' if soldier
               else f'fitted to {pp.build["triangles"]:,} triangles')
        made = (f'the {p["key"]}: {what}; made by `{script}` (one armature, the bones renamed to MODELS.md 2, '
                f'the prop bones added, the legs under the trousers cut, {fit}), `gltf-atlas.py` (one '
                f'{pp.build["atlas"]} texel atlas, the hair tinted {tint})')
        if 'scale' in p:
            w, h, d = (f'{x:g}' for x in p['scale'])
            made += f' and `glb-retarget.py` (scaled {w} wide, {h} tall, {d} deep)'
        made += f'; a {p["frame"]}'
        rows = [(f'avatars/{p["model"]}.glb', made, self.licence(keys))]
        for path, kind, name in pp.outputs(p)[1:]:
            a = pp.armour[name]
            if kind == 'cape':
                rows.append((path, f'ours: a cloth plane `{script}` hangs from the {p["key"]}\'s shoulders, its '
                             'swatch drawn by `cape-swatch.py`', OURS))
                continue
            if kind == 'helm':
                what, keys = self.of([a['obj']])
                how = (f'bound whole to the {p["key"]}\'s `{a["bone"]}` by `blender-rigid-overlay.py`, '
                       f'{a["width"]:g} times its width')
            else:
                what, keys = self.of(self.part_refs(p, a['parts']) + [a['image']])
                how = (f'cut for the {p["key"]} by `{script}`, its texture packed by `gltf-atlas.py`'
                       if kind == 'overlay' else
                       f'cut for the {p["key"]} by `{script}` and baked onto the {p["key"]}\'s atlas by '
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
        rows = [r for p in self.pp.rows for r in self.person(p)] + [self.prop(p) for p in artspec.props()]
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
