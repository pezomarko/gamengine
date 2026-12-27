"""A7 (2026-12-24): the Soldier's rows of assets/content/anims.toml written from a7_spec.py and the
solved keys (WORK/solved/<clip>-<side>.json, a7_pass.py's), in their places: a row the table
already has is replaced where it stands (its comment above it kept unless the spec gives one), a
new row goes into the Soldier's section after the Sorceress's; play rows are changed in place
(`ability` rows whose clip changes) or added at the end of the play rows. Writes the worktree's
anims.toml (or the file given) and nothing else.

    python3 -I a7_write.py ROOT WORK [OUT.toml]
"""
import json
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import a7_spec  # noqa: E402

SECTION = '# ---- The Soldier\'s kit (2026-12-24)'


def toml_value(v):
    if isinstance(v, bool):
        return 'true' if v else 'false'
    if isinstance(v, float):
        s = f'{v:.4f}'.rstrip('0')
        whole, _, frac = s.partition('.')
        return f'{whole}.{frac:0<2}'
    if isinstance(v, int):
        return str(v)
    if isinstance(v, str):
        return '"' + v + '"'
    if isinstance(v, list):
        return '[' + ', '.join(toml_value(x) for x in v) + ']'
    if isinstance(v, dict):
        return '{ ' + ', '.join(f'{k} = {toml_value(x)}' for k, x in v.items()) + ' }'
    raise TypeError(v)


def fmt_time(t):
    """A key's time: two decimals where they are a frame's own time (1/30 s), else four, so that
    a key solved for a frame is that frame's (clips.py eases between keys and samples at f/30)."""
    if abs(round(t * 30) - t * 30) < 1e-6 and abs(round(t, 2) * 30 - round(t * 30)) < 1e-6:
        return f'{t:.2f}'
    s = f'{t:.4f}'.rstrip('0')
    whole, _, frac = s.partition('.')
    return f'{whole}.{frac:0<2}'


BONE_ORDER = ['hips', 'spine', 'chest', 'neck', 'head', 'clavicle_l', 'upper_arm_l', 'forearm_l', 'hand_l', 'clavicle_r',
              'upper_arm_r', 'forearm_r', 'hand_r', 'thigh_l', 'shin_l', 'foot_l', 'toe_l', 'thigh_r', 'shin_r', 'foot_r',
              'toe_r', 'offset']


def pose_of(spec, work):
    """The row's keys: the spec's own, with the solved arms merged (a solved arm replaces the
    spec's keys of those bones)."""
    keys = {}
    for k in spec.get('pose', []):
        keys.setdefault(round(k['at'], 4), {}).update({n: v for n, v in k.items() if n != 'at'})
    for side in spec.get('solved', []):
        path = os.path.join(work, 'solved', f'{spec["key"]}-{side}.json')
        if not os.path.isfile(path):
            print(f'a7_write: {spec["key"]}: no solved keys for side {side} yet ({path})', file=sys.stderr)
            continue
        got = json.load(open(path))
        bones = set(next(iter(got['keys'].values())).keys())
        for t in list(keys):
            for b in bones:
                keys[t].pop(b, None)
            if not keys[t]:
                del keys[t]
        for t, bk in got['keys'].items():
            keys.setdefault(round(float(t), 4), {}).update(bk)
    return keys


def clip_block(spec, work):
    lines = []
    for c in spec.get('comment', '').strip('\n').split('\n'):
        if c:
            lines.append('# ' + c if c.strip() else '#')
    lines.append('[[clip]]')
    lines.append(f'key = "{spec["key"]}"')
    for field in ('source', 'loop', 'cut', 'mirror', 'turn', 'strike', 'rest'):
        if field in spec:
            lines.append(f'{field} = {toml_value(spec[field])}')
    keys = pose_of(spec, work)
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
    for field in ('point', 'left_hand'):
        if field in spec:
            lines.append(f'{field} = {toml_value(spec[field])}')
    return lines


def find_clip(lines, key):
    """(start, end) of a clip row's block (from its [[clip]] line to before the next row or
    comment), or None."""
    for i, l in enumerate(lines):
        if l.strip() == f'key = "{key}"' and i > 0 and lines[i - 1].strip() == '[[clip]]':
            start = i - 1
            end = i + 1
            depth = 0
            while end < len(lines):
                s = lines[end]
                depth += s.count('[') - s.count(']') if s.startswith('pose') or depth else 0
                if depth <= 0 and (s.startswith('[[') or s.startswith('#') or s.startswith('[holds]') or s.strip() == ''):
                    break
                end += 1
            return start, end
    return None


def comment_above(lines, start):
    """Where the comment lines directly above a row begin."""
    i = start
    while i > 0 and lines[i - 1].startswith('#'):
        i -= 1
    return i


def main():
    root, work = sys.argv[1], sys.argv[2]
    path = sys.argv[3] if len(sys.argv) > 3 else os.path.join(root, 'assets/content/anims.toml')
    # Always from main's table (git HEAD of the branch, saved by `git show HEAD:assets/content/anims.toml`),
    # so that a second writing does not see the first one's rows.
    base = os.path.join(work, 'anims-main.toml')
    lines = open(base).read().split('\n')
    # Drop a Soldier section written before (as written, or an earlier pass).
    for i, l in enumerate(lines):
        if l.startswith(SECTION):
            j = i + 1
            while j < len(lines) and not (lines[j].startswith('# The shield arm\'s guard, standing.') or
                                          lines[j].startswith('# ---- the end of the Soldier')):
                j += 1
            if j < len(lines) and lines[j].startswith('# ---- the end of the Soldier'):
                j += 2
            del lines[i:j]
            break
    new_blocks = []
    for spec in a7_spec.CLIPS:
        block = clip_block(spec, work)
        found = find_clip(lines, spec['key'])
        if found and not spec.get('new'):
            start, end = found
            if spec.get('comment'):
                start = comment_above(lines, start)
            else:
                block = [b for b in block if not b.startswith('#')]
            lines[start:end] = block
        else:
            if found:
                start, end = found
                del lines[comment_above(lines, start):end + (1 if end < len(lines) and lines[end] == '' else 0)]
            new_blocks += block + ['']
    # The Soldier's section after the Sorceress's (before the shield arm's guard).
    at = next(i for i, l in enumerate(lines) if l.startswith('# The shield arm\'s guard, standing.'))
    head = [SECTION + a7_spec.SECTION_TITLE, ] + ['# ' + c if c else '#' for c in a7_spec.SECTION_COMMENT.strip('\n').split('\n')] + ['']
    lines[at:at] = head + new_blocks + ['# ---- the end of the Soldier\'s kit ----', '']
    text = '\n'.join(lines)
    # Play rows: an ability's own row whose clip changes, in place; new rows before [holds].
    for ability, state, old, new in a7_spec.PLAY_CHANGES:
        a = f'[[play]]\nstate = "{state}"\nability = "{ability}"\nclip = "{old}"\n'
        assert a in text, (ability, old)
        text = text.replace(a, f'[[play]]\nstate = "{state}"\nability = "{ability}"\nclip = "{new}"\n')
    marker = '# ---- the Soldier\'s own rows (2026-12-24) ----'
    if marker in text:
        s = text.index(marker)
        e = text.index('\n[holds]\n')
        text = text[:s] + text[e + 1:]
    add = [marker] + ['# ' + c if c else '#' for c in a7_spec.PLAY_COMMENT.strip('\n').split('\n')] + ['']
    for p in a7_spec.PLAYS:
        for c in p.get('comment', '').strip('\n').split('\n'):
            if c:
                add.append('# ' + c)
        add.append('[[play]]')
        for field in ('state', 'hold', 'ability', 'model', 'clip', 'legs', 'over', 'carry', 'speed'):
            if field in p:
                add.append(f'{field} = {toml_value(p[field])}')
        add.append('')
    text = text.replace('\n[holds]\n', '\n' + '\n'.join(add) + '[holds]\n')
    text = re.sub(r'\n{3,}', '\n\n', text)
    open(path, 'w').write(text)
    print('wrote', path)


if __name__ == '__main__':
    main()
