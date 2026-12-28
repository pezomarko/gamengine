"""What take.sh runs in the image: `cut` finds the movements of a clip, `fit` makes a take of each,
`body` a clip of the game of each (the body's own movement), `tables` puts a take's row into a copy
of the pose bench's tables. Words for the man who filmed go to the screen in lines that take.sh
passes on; a refusal ends with the code 3.
"""
import argparse
import glob
import json
import os
import shutil
import sys
import tomllib
from pathlib import Path

import numpy as np

import cut
import table

PROBES = 30  # one frame in so many is looked at to find where he stands
TALL = 960
SLANT = 38  # degrees off the wall's line a side view may be; a cut good to the eye reads 25 to 30
ROUGH = 50  # the same by his shoulders, which he turns as he takes his stand


def _pictures(work, name):
    return sorted(glob.glob(f"{work}/{name}*.jpg"))


def do_cut(a):
    """small.raw and probe*.jpg in; cuts.txt (seconds from, seconds long), clip.json, room.png."""
    import cv2

    import body

    small = np.fromfile(f"{a.work}/small.raw", np.uint8).reshape(-1, 320, 180)
    files = _pictures(a.work, "probe")
    times = sorted(float(t.strip(" ,\n")) for t in Path(a.work, "times.txt").read_text().split() if t.strip(" ,\n"))
    n = min(len(small), len(times))
    men = body.find(files)
    at = np.arange(len(files)) * PROBES
    if a.to is not None:  # (told where: nothing is searched)
        b, e = (int(np.searchsorted(times[:n], t - 0.5 / a.fps)) for t in (a.from_ or 0, a.to))
        if e - b < a.fps / 2 or b >= n - 1:
            raise cut.Refused(f"The clip is {times[n - 1]:.1f} s long: there is no movement from {a.from_ or 0:g} to {a.to:g} s in it.")
        found = [(b, min(e, n - 1), True)]
    else:
        found = cut.movements(cut.motion(small[:n], a.fps), men, at, a.fps, TALL, a.steps)
        found = [(max(0, b - round(a.early * a.fps)), e, still) for b, e, still in found]
        if a.steps:
            found = _without_the_walk(found, men, at, a, times)
    pictures = [cv2.imread(f) for f in files]
    room = cut.empty_room(pictures, men)
    empty = room is not None
    if not empty:  # he is in every picture: the middle of those outside the movements
        away = [p for p, f in zip(pictures, at) if all(not b <= f <= e for b, e, _ in found)]
        room = np.median(np.stack(away or pictures), axis=0).astype(np.uint8)
    cv2.imwrite(f"{a.work}/room.png", room)
    with open(f"{a.work}/cuts.txt", "w") as out:
        for b, e, _ in found:
            # (Half a frame early: the first picture asked for is then the first that comes.)
            print(f"{max(0, times[b] - 0.5 / a.fps):.4f} {times[e] - times[b]:.4f}", file=out)
    clip = {"empty": empty, "frames": n, "rested": [r for _, _, r in found], "from": [times[b] for b, _, _ in found]}
    Path(a.work, "clip.json").write_text(json.dumps(clip))
    if n < len(small):
        print(f"({len(small) - n} pictures of the clip have no time of their own and were left out)")


WALK = 1.2  # seconds after he began to move: who is on his way to the phone by then only walked


def _without_the_walk(found, men, at, a, times):
    """The movements without his way back to the phone: one that is nothing else is left out, and
    said; one that runs into it ends where he sets out."""
    out = []
    for b, e, still in found:
        begin = b + round((cut.BEFORE + a.early) * a.fps)
        gone = cut.leaves(men, at, begin, e, TALL, a.fps)
        if gone is None:
            out.append((b, e, still))
        elif gone - begin > WALK * a.fps:
            out.append((b, gone, False))
        else:
            print(f"Left out, {times[begin]:.1f} s: you only walk to the phone there.")
    if not out:
        raise cut.Refused("After you stand still in this clip you only walk to the phone: there is no movement in it.")
    return out


def guess_view(men):
    """Side or front, from the shoulders' width against the trunk's length while he stands."""
    import body

    men = men[~np.isnan(men[:, 0, 0])]
    s, h = (men[:, list(p), :2] for p in (body.SHOULDERS, body.HIPS))
    trunk = np.hypot(*(s.mean(1) - h.mean(1)).T)
    share = float(np.median(np.abs(s[:, 0, 0] - s[:, 1, 0]) / trunk))
    return ("side" if share < 0.6 else "front"), share


def faces(men):
    """1: he faces the picture's right (his toes are right of his heels)."""
    import body

    ahead = men[:, list(body.TOES), 0].mean(1) - men[:, list(body.HEELS), 0].mean(1)
    return 1 if np.nanmedian(ahead) >= 0 else -1


def shoulders_off(men, view):
    """Degrees his shoulders are off what the view wants, by the body model's own depth: for a
    swing that says nothing (a front view, a thrust)."""
    import body

    a, b = (men[:, k] for k in body.SHOULDERS)
    line = np.degrees(np.arctan2(np.abs(a[:, 5] - b[:, 5]), np.abs(a[:, 3] - b[:, 3])))
    line = float(np.nanmedian(line))
    return 90 - line if view == "side" else line


def _free(base):
    for more in ["", *"bcdefghijklmnopqrstuvwxyz"]:
        if not os.path.exists(base + more):
            return base + more
    raise cut.Refused(f"There are 26 takes of this clip already ({base}...).")


def one(a, k, clip, row, job):
    """The k-th movement: its take, or the words why not."""
    import cv2

    import body
    import fit
    import marks

    files = _pictures(a.work, f"cut{k:02d}-")
    room = cv2.imread(f"{a.work}/room.png")
    men = body.find(files, a.fps)
    if np.isnan(men[:, 0, 0]).mean() > 0.2:
        raise cut.Refused("He is not found in a fifth of its pictures or more.")
    stood = men[: max(3, round(cut.BEFORE * a.fps))]
    view, share = guess_view(stood)
    guessed = not a.view
    view = a.view or view
    px = men[..., :2]
    arm = np.hypot(*(px[:, 12] - px[:, 14]).T) + np.hypot(*(px[:, 14] - px[:, 16]).T)
    reach = 1.4 * float(np.nanpercentile(arm, 95))
    hands = fit.fill(px[:, fit.FIST].mean(1))
    found = marks.read(files, room, hands, reach)
    pipe = marks.length_of(found[: len(stood)], hands, reach)
    if pipe is None:
        raise cut.Refused(
            "No blue tip and yellow or blue butt by his hands while he stands still: the marks are what the "
            "haft is read from."
        )
    tip, butt = marks.follow(found, hands, pipe[0] * 1.15, pipe[1])
    right = faces(stood)
    f = fit.fit(men, tip, butt, a.fps, row, a.blow, view, right)
    slant, by = (f.off_wall, "pipe") if view == "side" and np.isfinite(f.off_wall) else (None, "")
    if slant is None:
        slant, by = shoulders_off(stood, view), "shoulders"
    first, last = f.moments[0], f.moments[3]
    own = slice(first, last + 1)
    share_of = lambda m: np.isfinite(m[own, 0]).mean() * 100
    secs = lambda i: clip["from"][k] + i / a.fps
    say = {
        "movement": k + 1,
        "times": [secs(m) for m in f.moments],
        "tracked": len(files),
        "frames": last - first + 1,
        "tip": share_of(tip),
        "butt": share_of(butt),
        "filled": f.filled,
        "from_hand": f.from_hand,
        "view": view,
        "guessed": f"{share:.2f}" if guessed else None,
        "slant": slant,
        "by": by,
        "notes": f.notes,
        "rested": clip["rested"][k],
    }
    if slant > (SLANT if by == "pipe" else ROUGH) and not a.force:
        where = "beside the wall, side-on to the phone" if view == "side" else "straight before the phone"
        raise cut.Refused(
            f"He stood about {slant:.0f} degrees off (read from his {by}): what one camera sees "
            f"is wrong by that much. Stand {where} and film it again, or add --force."
        )
    called = f"{a.weapon}_{a.skill}" if a.skill else a.blow
    base = f"{a.takes}/{called}-{a.date}" + (f"-{k + 1}" if k else "")
    out = _free(base)
    part = f"{a.takes}/.part-{os.path.basename(out)}"
    os.makedirs(f"{part}/frames")
    for i in range(first, last + 1):
        picture = cv2.imread(files[i])
        cv2.imwrite(f"{part}/frames/{i - first + 1:04d}.jpg", picture, [cv2.IMWRITE_JPEG_QUALITY, 88])
    Path(part, "take.toml").write_text(table.take(a, f, say, view, right, row))
    os.rename(part, out)
    say["take"] = f"{job['takes']}/{os.path.basename(out)}"
    return say


def tell(say):
    """At most eight lines a movement."""
    a, b, c, d = say["times"]
    print(f"Movement {say['movement']}: {a:.2f} s to {d:.2f} s of the clip; the cut {b:.2f} to {c:.2f} s.")
    print(f"Frames: {say['tracked']} tracked, {say['frames']} in the take.")
    print(
        f"Marks found: tip {say['tip']:.0f}%, butt {say['butt']:.0f}%. Haft filled in between in "
        f"{say['filled']} frames, read from hand and tip in {say['from_hand']}."
    )
    how = f"guessed: his shoulders are {say['guessed']} of his trunk wide" if say["guessed"] else "as told"
    most = SLANT if say["by"] == "pipe" else ROUGH
    print(
        f"View: {say['view']} ({how}). He stood about {say['slant']:.0f} degrees off, by his {say['by']} "
        f"(over {most} is refused)."
    )
    if not say["rested"]:
        say["notes"].insert(0, "no stillness after it: its end is where he was back first")
    if say["notes"]:
        print("Note: " + "; ".join(say["notes"]) + ".")
    print(f"Take: {say['take']}")


def do_fit(a):
    clip = json.loads(Path(a.work, "clip.json").read_text())
    row = tomllib.loads(Path(a.grips).read_text())["blow"][a.blow]
    made, why = 0, []
    if not clip["empty"]:
        print("Note: the room is never empty in this clip, so the marks are found less surely.")
    for k in range(len(clip["from"])):
        try:
            say = one(a, k, clip, row, {"takes": a.takes_name})
        except cut.Refused as no:
            why.append(f"Movement {k + 1} ({clip['from'][k] + cut.BEFORE:.1f} s) is no take: {no}")
            continue
        made += 1
        tell(say)
    for line in why:
        print(line)
    if not made:
        sys.exit(3)


def do_body(a):
    """The body and the weapon together: every movement of the clip a take of format 2."""
    import filmed

    clip = json.loads(Path(a.work, "clip.json").read_text())
    made = 0
    called = "_".join(w for w in (a.weapon, a.skill) if w) or "body"
    for k, start in enumerate(clip["from"]):
        try:
            filmed.one(a, k, start, _free(f"{a.takes}/{called}-{a.date}-body" + (f"-{k + 1}" if k else "")))
            made += 1
        except cut.Refused as no:
            print(f"Movement {k + 1} ({start + cut.BEFORE + a.early:.1f} s) is no take: {no}")
    if not made:
        sys.exit(3)


def do_tables(a):
    """The shipped tables with the take's keys in the blow's place, as filmed-*.toml."""
    take = Path(a.take, "take.toml").read_text()
    grips = table.replaced(Path(a.work, "grips.toml").read_text(), take)
    Path(a.work, "filmed-grips.toml").write_text(grips)
    shutil.copyfile(f"{a.work}/anims.toml", f"{a.work}/filmed-anims.toml")


def main():
    p = argparse.ArgumentParser()
    p.add_argument("do", choices=("cut", "fit", "body", "tables", "sum"))
    p.add_argument("--work", default="/work")
    p.add_argument("--takes", default="/takes")
    p.add_argument("--takes-name", default="/takes")
    p.add_argument("--grips", default="/grips.toml")
    p.add_argument("--fps", type=float, default=120)
    p.add_argument("--blow")
    p.add_argument("--view", choices=("side", "front"))
    p.add_argument("--weapon")
    p.add_argument("--skill")
    p.add_argument("--name")
    p.add_argument("--date")
    p.add_argument("--clip", default="a clip")
    p.add_argument("--from", type=float, dest="from_")
    p.add_argument("--to", type=float)
    p.add_argument("--steps", action="store_true")
    p.add_argument("--early", type=float, default=0)  # seconds more of him before a movement
    p.add_argument("--force", action="store_true")
    p.add_argument("--take", default="/take")
    a = p.parse_args()
    try:
        if a.do == "sum":  # is a filmed table still as it was made? (the bench saves into it)
            sys.exit(0 if table.untouched(sys.stdin.read()) else 4)
        {"cut": do_cut, "fit": do_fit, "body": do_body, "tables": do_tables}[a.do](a)
    except cut.Refused as no:
        print(f"Not imported. {no}")
        sys.exit(3)


if __name__ == "__main__":
    main()
