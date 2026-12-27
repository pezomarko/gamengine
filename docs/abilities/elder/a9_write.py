"""A9 (2026-12-25): the Elder's rows of assets/content/anims.toml written from a9_spec.py and the solved
keys (WORK/solved/<clip>.json, a9_keys.py): her clips in a section of their own after the Soldier's, the
wand hold's cast row changed in place (`zap` -> `wand_zap`), her play rows after the Soldier's, the hold
`focus` at the end of [holds]. Always written from the table the package began on (WORK/anims-base.toml,
saved from the branch's first commit), so that a second writing does not see the first one's rows.

    python3 -I a9_write.py ROOT WORK [--only KEY,KEY,...] [--out FILE.toml]
"""
import json
import os
import re
import sys

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(HERE, '..', 'soldier'))
import a9_spec  # noqa: E402
import a7_write  # noqa: E402

toml_value, fmt_time, BONE_ORDER = a7_write.toml_value, a7_write.fmt_time, a7_write.BONE_ORDER


def arg(name, default=None):
    return sys.argv[sys.argv.index(name) + 1] if name in sys.argv else default


def block(spec, work):
    path = os.path.join(work, 'solved', spec['key'] + '.json')
    got = json.load(open(path)) if os.path.isfile(path) else {'turn': {}, 'keys': {}}
    lines = ['# ' + c if c.strip() else '#' for c in spec.get('comment', '').strip('\n').split('\n') if spec.get('comment')]
    lines.append('[[clip]]')
    lines.append(f'key = "{spec["key"]}"')
    for field in ('source', 'loop', 'cut', 'mirror'):
        if field in spec:
            lines.append(f'{field} = {toml_value(spec[field])}')
    if got.get('turn'):
        order = [b for b in BONE_ORDER if b in got['turn']]
        lines.append('turn = { ' + ', '.join(f'{b} = {toml_value(got["turn"][b])}' for b in order) + ' }')
    for field in ('strike', 'rest'):
        if field in spec:
            lines.append(f'{field} = {toml_value(spec[field])}')
    keys = {round(float(t), 4): v for t, v in got.get('keys', {}).items()}
    if keys:
        lines.append('pose = [')
        for t in sorted(keys):
            bones = keys[t]
            parts = [f'at = {fmt_time(t)}']
            for b in BONE_ORDER:
                if b in bones:
                    parts.append(f'{b} = {toml_value(bones[b])}')
            lines.append('    { ' + ', '.join(parts) + ' },')
        lines.append(']')
    if 'point' in spec:
        lines.append(f'point = {toml_value(spec["point"])}')
    return lines


def main():
    root, work = sys.argv[1], sys.argv[2]
    only = set(arg('--only').split(',')) if arg('--only') else {c['key'] for c in a9_spec.CLIPS}
    out = arg('--out', os.path.join(root, 'assets/content/anims.toml'))
    text = open(os.path.join(work, 'anims-base.toml')).read()
    blocks = []
    for spec in a9_spec.CLIPS:
        if spec['key'] in only:
            blocks += block(spec, work) + ['']
    end_soldier = "# ---- the end of the Soldier's kit ----\n"
    assert end_soldier in text
    if blocks:
        head = [a9_spec.SECTION] + ['# ' + c if c else '#' for c in a9_spec.SECTION_COMMENT.strip('\n').split('\n')] + ['']
        section = '\n'.join(head + blocks + [a9_spec.END]) + '\n'
        text = text.replace(end_soldier, end_soldier + '\n' + section)
    for state, hold, old, new in a9_spec.PLAY_CHANGES:
        if new in only:
            a = f'[[play]]\nstate = "{state}"\nhold = "{hold}"\nclip = "{old}"\n'
            assert a in text, (state, hold, old)
            text = text.replace(a, f'[[play]]\nstate = "{state}"\nhold = "{hold}"\nclip = "{new}"\n')
    plays = [p for p in a9_spec.PLAYS if p['clip'] in only]
    if plays:
        add = ["# ---- the Elder's own rows (2026-12-25) ----"]
        add += ['# ' + c if c else '#' for c in a9_spec.PLAY_COMMENT.strip('\n').split('\n')] + ['']
        for p in plays:
            for c in p.get('comment', '').strip('\n').split('\n'):
                if c:
                    add.append('# ' + c)
            add.append('[[play]]')
            for field in ('state', 'hold', 'ability', 'model', 'clip', 'legs', 'over', 'carry', 'speed'):
                if field in p:
                    add.append(f'{field} = {toml_value(p[field])}')
            add.append('')
        text = text.replace('\n[holds]\n', '\n\n' + '\n'.join(add) + '\n[holds]\n')
    if 'ward' in only:
        name, props = a9_spec.HOLD
        m = re.search(r'\n\[holds\]\n((?:[a-z_]+ = \[.*\]\n)+)', text)
        assert m, 'no [holds] table'
        line = f'{name} = {toml_value(props)}'
        text = text[:m.end()] + line + '\n' + text[m.end():]
    text = re.sub(r'\n{3,}', '\n\n', text)
    open(out, 'w').write(text)
    print('wrote', out, 'with', ', '.join(c['key'] for c in a9_spec.CLIPS if c['key'] in only))


if __name__ == '__main__':
    main()
