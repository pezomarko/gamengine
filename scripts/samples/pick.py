#!/usr/bin/env python3
"""pick.py --takes takes.json [--takes ...] [--choices FILE] [--table assets/content/samples.toml]

Names the takes each recorded sound is played by in assets/content/samples.toml (docs/SOUND.md 2.3):
of every row of the takes' list, the ones kept by ear when --choices says some, else the best three
by score of those with no fault noted ("late start in the raw take" and "steady sound, faded out by
us" are none: the finished file is cut and faded) and none the choices call bad.
--choices is the text the listening page copies: "Keep: a-t1 b-t2. Bad: c-t3."
Only the `takes` lines change, and rows the table lacks are added at its end: everything else in the
table (its notes, rise_ms, secs, of) stays. Then: gm-tools samples bank --masters DIR."""
import argparse, collections, json, re

MOST = 3
NO_FAULT = ("late start", "steady sound")

def chosen(path):
    """-> (kept, bad), the names after "Keep:" and after "Bad:"."""
    if not path: return set(), set()
    kept, bad = re.search(r"Keep:(.*?)\. Bad:(.*)", open(path).read(), re.S).groups()
    return tuple(set(re.findall(r"[a-z0-9_]+-t\d+", part)) for part in (kept, bad))

def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--takes", action="append", required=True)
    p.add_argument("--choices"); p.add_argument("--table", default="assets/content/samples.toml")
    a = p.parse_args()
    keep, bad = chosen(a.choices)
    rows = collections.defaultdict(list)
    for f in a.takes:
        for t in json.load(open(f)): rows[t["key"]].append(t)
    text = open(a.table).read()
    for key, takes in rows.items():
        by_score = sorted(takes, key=lambda t: -t["score"])
        names = [t["name"] for t in by_score if t["name"] in keep] or [
            t["name"] for t in by_score
            if t["name"] not in bad and all(f.startswith(NO_FAULT) for f in t["flags"])][:MOST]
        if not names:
            print(f"{key}: no take without a fault: left out")
            continue
        line = "takes = [" + ", ".join(f'"{n}"' for n in names) + "]"
        block = re.compile(rf'(\[\[sample\]\]\nkey = "{key}"\n(?:(?!\[\[sample\]\]).*\n)*?)takes = \[[^\]]*\]')
        text, n = block.subn(lambda m: m.group(1) + line, text, count=1)
        if not n: text = text.rstrip("\n") + f'\n\n[[sample]]\nkey = "{key}"\n{line}\n'
    open(a.table, "w").write(text)

if __name__ == "__main__":
    main()
