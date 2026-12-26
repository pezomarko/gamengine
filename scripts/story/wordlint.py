"""A port of crates/gm-words/src/lint.rs `entry` and `shapes`, reading assets/words/lint.toml."""
import tomllib, re
from paths import ROOT
LINT = tomllib.load(open(ROOT+'assets/words/lint.toml','rb'))
BANNED = [t for k in ('taxonomy','machine','slang') for t in LINT['banned'][k]]
SHAPES = LINT['shapes']['on']
ALLOW_TERMS = LINT['allow']['terms']; ALLOW_LOWER = LINT['allow']['lower']; FORMATS = LINT['allow']['formats']
ALSO = LINT['charset']['also']; LIMITS = dict(LINT['limit']); PLACE = LINT['placeholders']['names']

def glob(pattern, key):
    if '*' not in pattern: return pattern == key
    head, tail = pattern.split('*', 1)
    if not key.startswith(head): return False
    rest = key[len(head):]
    return any(glob(tail, rest[i:]) for i in range(len(rest)+1))

def letter(c): return c is not None and c.isascii() and c.isalpha()

def banned(text):
    low = text.lower()
    for term in BANNED:
        start = 0
        while True:
            at = low.find(term, start)
            if at < 0: break
            before = low[at-1] if at > 0 else None
            after = low[at+len(term)] if at+len(term) < len(low) else None
            if not letter(before) and not letter(after): return term
            start = at + 1
    return None

def shapes(text):
    c = list(text); n = len(c); found = []
    at = lambda i: c[i] if 0 <= i < n else None
    lower = lambda x: x is not None and x.isascii() and x.islower()
    digit = lambda x: x is not None and x.isascii() and x.isdigit()
    word = lambda x: x is not None and x.isascii() and x.isalnum()
    def hit(name, yes):
        if yes and name in SHAPES and name not in found: found.append(name)
    for i, ch in enumerate(c):
        prev, nxt = at(i-1), at(i+1)
        if ch == '_': hit('snake_case', lower(prev) and (lower(nxt) or digit(nxt)))
        elif ch == '|': hit('pipe', True)
        elif ch == '/':
            hit('engine_unit', prev == 'u' and nxt == 's' and not letter(at(i-2)))
            layer = any(i >= len(l) and ''.join(c[i-len(l):i]) == l and not letter(at(i-len(l)-1)) for l in ('core','frame','catalyst','gem'))
            hit('material_id', layer and lower(nxt))
        elif ch == 'u':
            after_number = digit(prev) or (prev == ' ' and digit(at(i-2)))
            hit('engine_unit', after_number and not word(nxt))
        elif ch == 'x':
            before = not word(prev) and (digit(nxt) or (nxt == ' ' and digit(at(i+2))))
            after = not word(nxt) and (digit(prev) or (prev == ' ' and digit(at(i-2))))
            hit('bare_multiplier', before or after)
        elif ch == ' ':
            glued = nxt == ' ' and prev is not None and prev != ' '
            more = any(x != ' ' for x in c[i:])
            hit('double_space', glued and more)
        elif ch == '.':
            hit('float_noise', digit(prev) and digit(nxt) and digit(at(i+2)))
    return found

def placeholders(text):
    plain, names, rest = '', [], text
    while '{' in rest:
        o = rest.find('{')
        if '}' in rest[:o]: return None
        plain += rest[:o]
        cl = rest[o:].find('}')
        if cl < 0: return None
        names.append(rest[o+1:o+cl]); plain += 'X'; rest = rest[o+cl+1:]
    if '}' in rest: return None
    return plain + rest, names

def entry(key, text):
    out = []
    ph = placeholders(text)
    if ph is None: return ['a brace without its pair']
    plain, names = ph
    for nm in names:
        if not nm.startswith('k.') and nm not in PLACE: out.append('placeholder {%s}' % nm)
    for ch in text:
        if not (' ' <= ch <= '~') and ch not in ALSO: out.append('charset %r' % ch); break
    if any(glob(p, key) for p in FORMATS): return out
    if key not in ALLOW_TERMS:
        t = banned(plain)
        if t: out.append('banned %r' % t)
    out += shapes(plain)
    if 'lower_start' in SHAPES and text[:1].isascii() and text[:1].islower() and not any(glob(p, key) for p in ALLOW_LOWER):
        out.append('lower_start')
    lim = [(p, v) for p, v in LIMITS.items() if glob(p, key)]
    if lim:
        p, v = max(lim, key=lambda pv: len(pv[0]))
        if len(text) > v: out.append('%d characters, %d at most' % (len(text), v))
    return out

def drawn(text):
    """A string with no key: banned terms, shapes, charset, no exclamation mark (the voice)."""
    out = []
    t = banned(text)
    if t: out.append('banned %r' % t)
    out += shapes(text)
    for ch in text:
        if not (' ' <= ch <= '~') and ch not in ALSO: out.append('charset %r' % ch); break
    if '!' in text: out.append('exclamation mark')
    return out

if __name__ == '__main__':
    import sys
    Q = re.compile(r'"([^"\n]*)"')
    for path in sys.argv[1:]:
        n = bad = 0
        for no, line in enumerate(open(path, encoding='utf-8'), 1):
            for s in Q.findall(line):
                n += 1
                p = drawn(s)
                if len(s) > 90: p.append('%d > 90' % len(s))
                if p: bad += 1; print('%s:%d: %s: %s' % (path, no, '; '.join(p), s))
        print('%s: %d strings, %d with problems' % (path, n, bad))
