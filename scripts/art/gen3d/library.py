#!/usr/bin/env python3
"""The library of generated pieces (CONTENT.md 7.9): its tables, and the queue that makes it.

    scripts/art/gen3d/library.py check              the tables hold together
    scripts/art/gen3d/library.py plan [KEY...]      the plan the queue works by, as JSON
    scripts/art/gen3d/library.py start [KEY...] [--pictures] [--limit N]
                                                    the queue on the GPU machine: sent there and
                                                    started, if it is not running already
    scripts/art/gen3d/library.py status             what is made there
    scripts/art/gen3d/library.py tend               all night: starts the queue again whenever the
                                                    machine is there and it is not running (it was
                                                    switched off, or the queue was ended), pulls
                                                    what is new, until everything is made
    scripts/art/gen3d/library.py grade < LINES      "KEY holds|weak|failed what is wrong with it", a
                                                    piece a line, written into its row
    scripts/art/gen3d/library.py stop               the queue stopped (it goes on with `start`)
    scripts/art/gen3d/library.py pull [raw]         the results to $GM_ART_LIBRARY (raw: the raw meshes too)

The tables are assets/gen3d/library/<family>/pieces.toml; CONTENT.md 7.9 is the reference of
a row. $GM_GEN3D_HOST is user@host of the machine with the GPU
(setup.sh and setup-library.sh have prepared it: all of it under its ~/gm-ai).
"""
import json
import os
import subprocess
import sys
import time
import tomllib
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
LIBRARY = ROOT / "assets" / "gen3d" / "library"
STORE = Path(os.environ.get("GM_ART_LIBRARY", "/mnt/nvme/gm-build/art-library/gen2"))

POSE = "seen from the front at a three quarter angle and slightly from above"
STYLE = (
    "A single game asset: {motif} The object is {pose}, whole and uncropped, centred, filling two thirds of the picture. "
    "Hand-painted stylised low-poly 3D game prop from an old fantasy role-playing game: chunky, simple, slightly exaggerated solid shapes, "
    "thick parts, large areas of plain matte colour with a soft painted gradient, no fine detail, no glossy highlights. "
    "Flat even light, no shadow. Plain flat light grey background (#c8c8c8). No text, no letters, no other objects.")
REPAINT = (
    "Repaint this game asset: make it {change}. Keep its shape, its outline, its position, its size and the camera exactly as they are: "
    "only the colours and the materials change. Hand-painted stylised low-poly 3D game prop, large areas of plain matte colour with a soft "
    "painted gradient, no glossy highlights, flat even light, no shadow. Plain flat light grey background (#c8c8c8). No text.")
FAMILY = {"kind": "scenery", "steps": 20, "tokens": 1024, "smooth": 40}
# What a piece has of its own, its base's or its family's, in that order.
KNOWN = {"key", "of", "motif", "change", "height", "pose", "kind", "beside", "grip", "girth", "triangles", "seed", "shape_seed", "steps",
         "tokens", "texture", "turn", "relax", "smooth", "flat", "views", "ao", "unlit", "vivid", "side", "back", "shaft", "neck", "head", "note", "grade"}
SHAPING = ("height", "kind", "grip", "girth", "triangles", "texture", "turn", "relax", "smooth", "flat", "views", "steps", "tokens", "shape_seed", "beside", "back", "shaft", "neck", "head")


def families():
    """Every family's table: (name, family row, pieces), in the directory's order."""
    out, seen = [], {}
    for path in sorted(LIBRARY.glob("*/pieces.toml")):
        doc = tomllib.loads(path.read_text())
        name = path.parent.name
        own = {}
        for row in doc["piece"]:
            key = row["key"]
            if key in seen:
                sys.exit(f"library: `{key}` is in {seen[key]} and in {name}")
            strange = set(row) - KNOWN
            if strange:
                sys.exit(f"library: {name}/{key} has {', '.join(sorted(strange))}, which means nothing here")
            if "of" in row:
                if row["of"] not in own or "of" in own[row["of"]] or "change" not in row or "motif" in row:
                    sys.exit(f"library: {name}/{key}: a variant names a piece above it (`of`) and its `change`")
            elif "motif" not in row or "height" not in row:
                sys.exit(f"library: {name}/{key}: a piece has a `motif` and a `height`")
            seen[key], own[key] = name, row
        out.append((name, doc["family"], doc["piece"]))
    return out


def plan(only=()):
    """The queue's rows: a round of the families at a time, so that every family has its first
    piece before any has its third."""
    rounds = []
    for name, family, pieces in families():
        base = {}
        for i, row in enumerate(pieces):
            whole = dict(FAMILY, **{k: v for k, v in family.items() if k != "title"})
            if "of" in row:
                whole.update({k: base[row["of"]][k] for k in SHAPING if k in base[row["of"]]})
            whole.update(row)
            if "of" in row:
                whole["prompt"] = REPAINT.format(change=row["change"])
            else:
                motif = row["motif"]
                whole["prompt"] = STYLE.format(motif=motif, pose=whole.get("pose", POSE))
            whole.setdefault("seed", 1)
            whole["family"] = name
            for k in ("motif", "change", "pose", "note", "grade"):
                whole.pop(k, None)
            base[row["key"]] = whole
            rounds.append((i, whole))
    rounds.sort(key=lambda r: r[0])
    rows = [r for _, r in rounds]
    # The pictures for their own sake (pictures.toml) after the second round.
    doc = tomllib.loads((HERE / "pictures.toml").read_text())
    extra = [{"key": f"picture_{r['key']}", "kind": "picture", "family": "pictures", "seed": r.get("seed", 1), "wide": r.get("wide", 768),
              "high": r.get("high", 768), "prompt": " ".join((doc["styles"][r["style"]].format(motif=r["motif"])).split())} for r in doc["picture"]]
    rows[2 * len(families()):2 * len(families())] = extra
    if only:
        want = set(only) | {r["of"] for r in rows if r["key"] in only and "of" in r}
        missing = want - {r["key"] for r in rows}
        if missing:
            sys.exit(f"library: no row {', '.join(sorted(missing))}")
        rows = [r for r in rows if r["key"] in want]
    return {"pieces": rows}


def grade(lines):
    told = {}
    for line in lines:
        if line.strip():
            key, word, note = (line.strip().split(None, 2) + [""])[:3]
            if word not in ("holds", "weak", "failed"):
                sys.exit(f"library: `{line.strip()}`: a grade is holds, weak or failed")
            told[key] = word, note
    for path in sorted(LIBRARY.glob("*/pieces.toml")):
        out, text = [], path.read_text()
        for block in text.split("\n[[piece]]\n"):
            key = next((k for k in told if f'key = "{k}"\n' in block + "\n"), None)
            if key:
                word, note = told.pop(key)
                rows = [r for r in block.rstrip("\n").split("\n") if not r.startswith(("grade = ", "note = "))]
                rows.append(f'grade = "{word}"')
                if note:
                    rows.append(f"note = {json.dumps(note, ensure_ascii=False)}")
                block = "\n".join(rows) + "\n"
            out.append(block)
        new = "\n[[piece]]\n".join(out)
        if new != text:
            path.write_text(new)
    if told:
        sys.exit(f"library: no row {', '.join(told)}")


def host():
    return os.environ.get("GM_GEN3D_HOST") or sys.exit("library: set GM_GEN3D_HOST to user@host of the machine with the GPU")


def there(command, **kw):
    return subprocess.run(["ssh", "-o", "BatchMode=yes", "-o", "ConnectTimeout=10", host(), command], **kw)


def start(words):
    flags = [w for w in words if w.startswith("--") or w.isdigit()]
    only = [w for w in words if w not in flags]
    STORE.mkdir(parents=True, exist_ok=True)
    book = STORE / "plan.json"
    book.write_text(json.dumps(plan(only), indent=1))
    subprocess.run(["rsync", "-a", "--exclude", "__pycache__", f"{HERE}/pc/", f"{host()}:gm-ai/gen3d/"], check=True)
    subprocess.run(["rsync", str(book), f"{host()}:gm-ai/work/plan.json"], check=True)
    # A running queue takes the new plan up by itself, between two batches.
    if there("mkdir -p ~/gm-ai/work/library && flock -n ~/gm-ai/work/library/queue.lock true").returncode:
        print("library: the queue is running; it has the new plan")
        return
    # Detached, and started once: the queue itself holds a lock.
    there(". ~/gm-ai/env.sh; cd ~/gm-ai; nohup nice -n 19 python3 gen3d/run.py work/plan.json " + " ".join(flags) + " >> work/queue.log 2>&1 < /dev/null & sleep 2; tail -n 2 ~/gm-ai/work/queue.log")


def pull(raw=False):
    """What the queue made, here; with `raw` the raw meshes and what the shape model dreamt too
    (a shape is carved again from that in seconds)."""
    ok = True
    if raw:
        ok &= subprocess.run(["rsync", "-a", "--include", "*.ply", "--include", "steps/", "--include", "steps/*.latent.pt", "--exclude", "*",
                              f"{host()}:gm-ai/work/library/raw/", f"{STORE}/raw/"]).returncode == 0
    for d in ("done", "cut", "pic", "clay", "logs"):
        ok &= subprocess.run(["rsync", "-a", "--exclude", "*.want", f"{host()}:gm-ai/work/library/{d}/", f"{STORE}/{d}/"]).returncode == 0
    return ok & (subprocess.run(["rsync", "-a", "--include", "*.json", "--exclude", "*", f"{host()}:gm-ai/work/library/low/", f"{STORE}/low/"]).returncode == 0)


def tend(every=300):
    """The machine is its owner's: it may be off for hours. Nothing here wakes it."""
    while True:
        got = there("flock -n ~/gm-ai/work/library/queue.lock true && echo idle || echo busy; cd ~/gm-ai && python3 gen3d/run.py work/plan.json --status",
                    capture_output=True, text=True)
        now = time.strftime("%H:%M:%S")
        if got.returncode:
            print(now, "tend: the machine does not answer; asking again", flush=True)
        else:
            state, told = got.stdout.split("\n", 1)
            told = json.loads(told)
            print(now, f"tend: {state}, pictures {told['picture']}, shapes {told['shape']}, finished {told['finish']} of {told['pieces']}", flush=True)
            pull()
            if told["finish"] == told["pieces"]:
                return
            if state == "idle":
                start([])
        time.sleep(every)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    what, keys = sys.argv[1], sys.argv[2:]
    if what == "check":
        n = sum(len(p) for _, _, p in families())
        print(f"library: {n} pieces in {len(families())} families")
    elif what == "plan":
        print(json.dumps(plan(keys), indent=1))
    elif what == "grade":
        grade(sys.stdin)
    elif what == "start":
        start(keys)
    elif what == "status":
        there("cd ~/gm-ai; python3 gen3d/run.py work/plan.json --status; tail -n 5 work/queue.log")
    elif what == "stop":
        # The queue and all it started are one process group; gpu-job.sh ends its job itself.
        there("g=$(ps -o pgid= -p $(cat ~/gm-ai/work/library/queue.pid) | tr -d ' '); [ -n \"$g\" ] && kill -TERM -- -$g; sleep 4; tail -n 1 ~/gm-ai/work/queue.log")
    elif what == "pull":
        sys.exit(0 if pull("raw" in keys) else 1)
    elif what == "tend":
        tend()
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
