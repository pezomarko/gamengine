#!/usr/bin/env python3
"""The library's queue, on the GPU machine: every piece of PLAN.json from its words to its
finished model, unattended, in whatever pieces of time the machine gives.

    run.py PLAN.json [--pictures] [--limit N]     work until everything is made
    run.py PLAN.json --status                     what is made and what is not

Four steps a piece: a picture (paint.py, GPU), the object cut out of it (cut.py), a shape
(shape.py, GPU; a repainted variant has its base's), the finished piece (model.py). Nothing
is remembered but files: beside every result lies a stamp of what it was made from, so the
queue goes on where it stopped (a power cut, a stop, the owner's return: gpu-job.sh ends a job
with 75 and it is asked for again a minute later), and a row that was changed is made again,
with all that was made from it. The GPU's steps go in batches (each loads its model once);
the finishing runs beside them on the processor. One queue at a time (a lock).
"""
import argparse
import fcntl
import hashlib
import json
import os
import subprocess
import sys
import threading
import time
import traceback
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = Path(os.environ.get("GM_AI", Path.home() / "gm-ai"))
WORK = ROOT / "work" / "library"
FINISH = ROOT / "venv-fin/bin/python"
SHAPER = ROOT / "venv-sg/bin/python"
PICTURES, SHAPES = 12, 6        # a batch: what a stop loses at most is one piece's work of it
SAY = threading.Lock()


def say(*words):
    with SAY:
        print(time.strftime("%H:%M:%S"), *words, flush=True)


def stamp(*what):
    return hashlib.sha256(json.dumps(what, sort_keys=True).encode()).hexdigest()[:16]


class Piece:
    def __init__(self, row, base):
        self.row, self.key, self.base = row, row["key"], base
        self.tries = {}

    # What each result is made from.
    def picture_stamp(self):
        r = self.row
        size = [r[k] for k in ("side", "wide", "high") if k in r]
        return stamp("picture", r["prompt"], r["seed"], self.base.picture_stamp() if self.base else None, *([size] if size else []))

    def shape_stamp(self):
        s = self.base or self
        return stamp("shape", s.picture_stamp(), s.row.get("shape_seed", 1), s.row.get("steps"), s.row.get("tokens"))

    def finish_stamp(self):
        r = {k: v for k, v in self.row.items() if k not in ("prompt", "seed", "motif", "title")}
        return stamp("finish", self.picture_stamp(), self.shape_stamp(), r, FINISHER)

    def file(self, step):
        name = {"picture": f"pic/{self.key}.png", "shape": f"raw/{(self.base or self).key}.ply", "finish": f"done/{self.key}.glb"}[step]
        return WORK / name

    def made(self, step):
        if self.row["kind"] == "picture" and step != "picture":
            return True             # a picture for its own sake
        f = self.file(step)
        note = f.with_suffix(".id")
        return f.exists() and note.exists() and note.read_text() == getattr(self, step + "_stamp")()

    def note(self, step):
        self.file(step).with_suffix(".id").write_text(getattr(self, step + "_stamp")())

    def begin(self, step):
        """Before a batch: what the file will be made from, so that one that was finished in a
        batch that was not is known for what it is."""
        self.drop(step)
        self.file(step).with_suffix(".want").write_text(getattr(self, step + "_stamp")())

    def rescue(self, step):
        f = self.file(step)
        want = f.with_suffix(".want")
        if not self.made(step) and f.exists() and want.exists() and want.read_text() == getattr(self, step + "_stamp")() and whole(f):
            self.note(step)

    def drop(self, step):
        for f in (self.file(step), self.file(step).with_suffix(".id")):
            f.unlink(missing_ok=True)


def whole(f):
    """A picture's file has its end; a mesh is renamed into place and is always whole."""
    return f.suffix != ".png" or f.read_bytes()[-8:-4] == b"IEND"


def load(plan):
    rows = json.loads(Path(plan).read_text())["pieces"]
    by, out = {}, []
    for r in rows:
        p = Piece(r, by[r["of"]] if r.get("of") else None)
        by[p.key] = p
        out.append(p)
    return out


def gpu(name, command, log):
    """A command under gpu-job.sh, again and again while the owner has the card."""
    while True:
        with open(WORK / "logs" / log, "a") as f:
            f.write(f"\n== {time.strftime('%F %T')} {name}\n")
            f.flush()
            code = subprocess.run([str(HERE / "gpu-job.sh"), *map(str, command)], stdout=f, stderr=subprocess.STDOUT, cwd=ROOT).returncode
        if code != 75:
            return code
        say(f"{name}: the owner has the card; asking again in a minute")
        time.sleep(60)


def pictures(todo):
    jobs = []
    for p in todo:
        p.begin("picture")
        job = {"prompt": p.row["prompt"], "seed": p.row["seed"], "width": p.row.get("wide", p.row.get("side", 512)), "height": p.row.get("high", p.row.get("side", 512)), "out": str(p.file("picture"))}
        if p.base:
            job["refs"] = [str(p.base.file("picture"))]
        jobs.append(job)
    spec = WORK / "pictures.json"
    spec.write_text(json.dumps(jobs))
    t = time.time()
    gpu(f"{len(jobs)} pictures", [sys.executable, HERE / "paint.py", spec, "--batch", PICTURES], "paint.log")
    good = [p for p in todo if p.file("picture").exists() and whole(p.file("picture"))]
    for p in good:
        p.note("picture")
        (WORK / "cut" / f"{p.key}.png").unlink(missing_ok=True)
    say(f"pictures: {len(good)} of {len(todo)} in {time.time() - t:.0f} s")
    return good


def cut(p):
    out = WORK / "cut" / f"{p.key}.png"
    if out.exists() and out.stat().st_mtime >= max(p.file("picture").stat().st_mtime, (HERE / "cut.py").stat().st_mtime):
        return True
    command = [FINISH, HERE / "cut.py", WORK / "cut", p.file("picture")]
    if p.base:
        command += ["--like", p.base.file("picture")]
    got = subprocess.run(list(map(str, command)), capture_output=True, text=True)
    line = (got.stdout.strip() or got.stderr.strip().splitlines()[-1:] or "?")
    (WORK / "logs" / "cut.log").open("a").write(f"{line}\n")
    return out.exists()


def shapes(todo):
    todo = [p for p in todo if cut(p)]
    if not todo:
        return
    for p in todo:
        p.begin("shape")
        for f in (WORK / "raw" / "steps").glob(f"{p.key}.*.pt"):
            f.unlink()
    t = time.time()
    r = todo[0].row
    gpu(f"{len(todo)} shapes", [SHAPER, "-W", "ignore", HERE / "shape.py", WORK / "raw", *[WORK / "cut" / f"{p.key}.png" for p in todo],
                                "--steps", r["steps"], "--tokens", r["tokens"], "--seed", r.get("shape_seed", 1)], "shape.log")
    good = [p for p in todo if p.file("shape").exists()]
    for p in good:
        p.note("shape")
    say(f"shapes: {len(good)} of {len(todo)} in {time.time() - t:.0f} s")


def finish(p):
    if not cut(p):
        return False
    shape = (p.base or p).key
    first = WORK / "low" / f"{shape}.id"
    want = stamp(p.shape_stamp(), {k: v for k, v in (p.base or p).row.items() if k in SHAPING}, FINISHER)
    piece = dict(p.row, shape=shape)
    spec = WORK / "logs" / f"finish-{p.key}.json"
    with open(WORK / "logs" / "finish.log", "a") as log:
        if not first.exists() or first.read_text() != want:
            for f in (WORK / "low").glob(f"{shape}.*"):
                f.unlink()
            spec.write_text(json.dumps({"work": str(WORK), "pieces": [dict((p.base or p).row, key=shape, shape=shape, again=True)]}))
            if subprocess.run(["nice", "-n", "19", str(FINISH), str(HERE / "model.py"), "clay", str(spec)], stdout=log, stderr=subprocess.STDOUT).returncode:
                return False
            first.write_text(want)
        p.drop("finish")
        spec.write_text(json.dumps({"work": str(WORK), "pieces": [piece]}))
        code = subprocess.run(["nice", "-n", "19", str(FINISH), str(HERE / "model.py"), "bake", str(spec)], stdout=log, stderr=subprocess.STDOUT).returncode
    spec.unlink(missing_ok=True)
    if code or not p.file("finish").exists():
        return False
    p.note("finish")
    return True


# The words of a row that shape the mesh; and the finisher itself: a changed one makes all again.
SHAPING = ("kind", "triangles", "texture", "height", "turn", "grip", "girth", "relax", "smooth", "flat", "views")
FINISHER = "12"


def finishing(every, turn, stop):
    """The processor's half: whatever has its picture and its shape is finished, in the plan's
    order, one hand on every other piece. A shape is taken as soon as it is carved, before its
    batch is through."""
    failed = {}
    while True:
        pieces = [p for p in every[turn::2] if p.row["kind"] != "picture"]
        for p in pieces:
            if p.base is None and not p.made("shape"):
                p.rescue("shape")
        ready = [p for p in pieces if p.made("picture") and p.made("shape") and not p.made("finish")
                 and failed.get(p.key) != p.finish_stamp()]
        if not ready:
            if stop.is_set():
                return
            time.sleep(3)
            continue
        p = ready[0]
        t = time.time()
        if finish(p):
            say(f"finished: {p.key} in {time.time() - t:.0f} s ({sum(q.made('finish') for q in every)} of {len(every)})")
        else:
            failed[p.key] = p.finish_stamp()
            say(f"finished: {p.key} FAILED (logs/finish.log)")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("plan")
    ap.add_argument("--status", action="store_true")
    ap.add_argument("--pictures", action="store_true", help="the pictures alone")
    ap.add_argument("--limit", type=int, default=0, help="the plan's first so many pieces")
    args = ap.parse_args()
    for d in ("pic", "cut", "raw/steps", "low", "clay", "done", "logs"):
        (WORK / d).mkdir(parents=True, exist_ok=True)
    pieces = load(args.plan)
    if args.limit:
        pieces = pieces[:args.limit]
    if args.status:
        n = {s: sum(p.made(s) for p in pieces) for s in ("picture", "shape", "finish")}
        print(json.dumps({"pieces": len(pieces), **n, "missing": [p.key for p in pieces if not p.made("finish")]}))
        return
    lock = open(WORK / "queue.lock", "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except OSError:
        sys.exit("run.py: a queue is running already")
    (WORK / "queue.pid").write_text(str(os.getpid()))
    say(f"queue: {len(pieces)} pieces")
    for p in pieces:
        if p.row["kind"] != "picture":
            p.rescue("shape") if p.base is None else None
        p.rescue("picture")
    stop = threading.Event()
    hands = [threading.Thread(target=finishing, args=(pieces, i, stop)) for i in range(0 if args.pictures else 2)]
    for h in hands:
        h.start()
    tries = {}

    def open_(p, step):
        s = getattr(p, step + "_stamp")()
        return not p.made(step) and tries.get((p.key, step, s), 0) < 2

    def tried(todo, step):
        for p in todo:
            k = (p.key, step, getattr(p, step + "_stamp")())
            tries[k] = tries.get(k, 0) + 1
    repaints_due = False
    plan_file, read = Path(args.plan), Path(args.plan).stat().st_mtime
    while True:
        # A plan that was sent while the queue ran is taken up here: changed rows and new ones.
        if plan_file.stat().st_mtime != read:
            read = plan_file.stat().st_mtime
            pieces[:] = load(args.plan)
            say(f"queue: a new plan, {len(pieces)} pieces")
        # A dozen pictures from words, the dozen shapes they give (two batches), a dozen
        # repaints of what is there: and round again, whatever of these there is.
        want = [p for p in pieces if open_(p, "picture") and (p.base is None or p.base.made("picture"))]
        waiting = [p for p in pieces if p.base is None and p.row["kind"] != "picture" and p.made("picture") and open_(p, "shape")]
        first, again = ([p for p in want if (p.base is None) == b] for b in (True, False))
        if len(waiting) >= SHAPES and not args.pictures:
            fresh = []
        elif again and (repaints_due or not first):
            fresh, repaints_due = again[:PICTURES], False
        else:
            fresh, repaints_due = first[:PICTURES], True
        if fresh:
            tried(fresh, "picture")
            pictures(fresh)
        elif waiting and not args.pictures:
            now = [p for p in waiting if all(p.row.get(k) == waiting[0].row.get(k) for k in ("steps", "tokens", "shape_seed"))][:SHAPES]
            tried(now, "shape")
            shapes(now)
        else:
            break
    stop.set()
    for h in hands:
        h.join()
    say(f"queue: done, {sum(p.made('finish') for p in pieces)} of {len(pieces)} finished")


if __name__ == "__main__":
    try:
        main()
    except Exception:  # the finishing hands must not keep a dead queue's lock: `tend` starts it again
        traceback.print_exc()
        sys.stderr.flush()
        os._exit(1)
