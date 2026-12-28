"""One filmed movement of the body with what he holds, as a take of format 2 (`take.sh body`): the
pictures read, the body solved in space (`solid`), its bones turned (`bones`), and what was measured
said and written down.

A folder a movement, never in the repo (docs/BUILDING.md, "Filmed takes"): `clip.gmk` (what
assets/content/anims/ has for the game's own clips), `frames/0001.jpg` and on (the film of the same
stretch), `take.toml` (what it is, how the two match, the numbers), `body.npz` (the points in space a
picture of the film, for whoever draws or corrects them; the bench has no use for it).
"""
import json
import os
import tempfile
import tomllib
from pathlib import Path

import numpy as np

import body
import bones
import cut
import fit
import marks
import solid

STILL_FOR = 0.3  # seconds he stands still at the start: he is measured in them
SLOW = 0.06  # metres a second a point goes while he does
MOVES, MOVES_FOR = 0.45, 0.06  # and more than this in the movement itself, for so many seconds
WENT = 0.15  # metres that a hand, a foot or his hips go from where they began, or it is no movement
SHOWN = 60  # pictures a second of the film in the take: the bench shows no more
HARD = 0.15  # the share of the pictures a limb may be hidden in before it is told
LIMBS = {  # what is carried when it is not seen: the points that say so
    "left arm": (13, 15), "right arm": (14, 16), "left leg": (25, 27), "right leg": (26, 28),
}
PARTS = {"left hand": 15, "right hand": 16, "left foot": 27, "right foot": 28, "head": 0, "left hip": 23, "right hip": 24}


def stands_still(men, fps):
    """(n,): the frames at the start in which he stands still."""
    trunk = np.nanmedian(np.hypot(*(men[:, 11:13, :2].mean(1) - men[:, 23:25, :2].mean(1)).T))
    px = np.stack([solid._filled(men[:, k, :2]) for k in (0, 11, 12, 16, 23, 24, 27, 28)], 1)
    px = solid._bell(px, 4.0 * fps / 120)
    v = np.hypot(*np.moveaxis(np.gradient(px, axis=0), -1, 0)).max(1) * fps * 0.5 / trunk
    runs = cut.runs(v < SLOW, STILL_FOR * fps)
    if not runs:
        raise cut.Refused("He does not stand still at its start: begin it half a second earlier (--from).")
    out = np.zeros(len(men), bool)
    out[runs[0][0] : runs[0][1]] = True
    return out


def pipe_in(files, room, men, fps, stood):
    """The pipe's blots and marks for `solid.solve`, or nothing where he holds none."""
    px = men[..., :2]
    arm = np.hypot(*(px[:, 12] - px[:, 14]).T) + np.hypot(*(px[:, 14] - px[:, 16]).T)
    reach = 1.4 * float(np.nanpercentile(arm, 95))
    hands = fit.fill(px[:, fit.FIST].mean(1))
    # (Wider than a take needs: a pipe that comes at the camera is longer than it was.)
    found = marks.read(files, room, hands, 1.5 * reach)
    seen = marks.length_of([f for f, s in zip(found, stood) if s], hands[stood], reach)
    if seen is None:
        return None
    tip, butt = marks.follow(found, hands, seen[0] * 1.15, seen[1])
    return found, tip, butt, seen[1]


def spread(at, index):
    """The least and the most each limb's bone is long, centimetres, left and right together."""
    out = {}
    for name in solid.LIMBS:
        a, b = solid.PAIRS[name]
        long = [np.linalg.norm(at[:, index[a + k]] - at[:, index[b + k]], axis=1) * 100 for k in (0, 1)]
        out[name] = (float(np.min(long)), float(np.max(long)))
    return out


def slide(at, body_, size):
    """How far a foot of the game's body goes while it stands, centimetres of his: the most of any
    stand, and the middle of all."""
    far = []
    for k, s in enumerate("lr"):
        ball = at[:, bones.BONE["toe_" + s], :2]
        for a, b in bones.runs(body_.stands[:, 2 * k + 1]):
            p = ball[a:b]
            far.append(float(np.hypot(*(p - p[0]).T).max()) / size * 100)
    return (max(far), float(np.median(far))) if far else (0.0, 0.0)


def fastest(at, fps):
    """A point's greatest speed, metres a second, through a light bell that both sides get."""
    v = np.gradient(solid._bell(at, 1.5 * fps / 120), axis=0) * fps
    return float(np.linalg.norm(v, axis=1).max())


def one(a, k, start, out):
    import cv2

    files = sorted(str(p) for p in Path(a.work).glob(f"cut{k:02d}-*.jpg"))
    men = body.find(files, a.fps)
    if np.isnan(men[:, 0, 0]).mean() > 0.2:
        raise cut.Refused("He is not found in a fifth of its pictures or more.")
    stood = stands_still(men, a.fps)
    room = cv2.imread(f"{a.work}/room.png")
    size = room.shape[1::-1]
    b = solid.solve(men, stood, a.fps, size, pipe_in(files, room, men, a.fps, stood), in_two(a))
    moves = moved(b.at, stood, a.fps)
    frames, told, at = bones.clip_of(b, stood, a.fps)
    part = tempfile.mkdtemp(prefix=f".part-{os.path.basename(out)}-", dir=os.path.dirname(out))
    os.chmod(part, 0o755)
    os.mkdir(f"{part}/frames")
    bones.save(f"{part}/clip.gmk", frames)
    # (Both begin in the same instant, so a second of the one is that second of the other.)
    every = max(1, round(a.fps / SHOWN))
    for i, file in enumerate(files[::every]):
        cv2.imwrite(f"{part}/frames/{i + 1:04d}.jpg", cv2.imread(file), [cv2.IMWRITE_JPEG_QUALITY, 88])
    np.savez_compressed(f"{part}/body.npz", at=b.at, stands=b.stands, men=men, pivots=at, marked=b.marked,
                        floor=b.floor, down=b.camera.down, focal=b.camera.focal)
    lines = say(a, start, men, b, told, at, frames, stood)
    film = (a.fps / every, len(files[::every]))
    Path(part, "take.toml").write_text("\n".join(toml(a, start, b, told, film, moves, in_sight(men))) + "\n")
    os.rename(part, out)
    print("\n".join(lines))
    print(f"Take: {a.takes_name}/{os.path.basename(out)}")


def in_two(a):
    """Whether the game holds the weapon in two hands (its row in grips.toml has a second one)."""
    row = tomllib.loads(Path(a.grips).read_text())["prop"].get(a.weapon, {}) if a.weapon else {}
    return "second" in row


def moved(at, stood, fps):
    """(first, last) picture of the movement itself: he goes before it and after it no faster than
    one who stands. Refused where nothing of him went anywhere: judged by the body, not by the pipe,
    which can be turned about in a hand that stays where it is."""
    home = np.median(at[stood], axis=0)
    far = {name: float(np.linalg.norm(at[:, solid.AT[k]] - home[solid.AT[k]], axis=1).max()) for name, k in PARTS.items()}
    most = max(far, key=far.get)
    if far[most] < WENT:
        raise cut.Refused(
            f"You hardly moved in it: your {most} went farthest, {far[most] * 100:.0f} cm from where it began."
        )
    points = [solid.AT[k] for k in PARTS.values()]
    v = np.linalg.norm(np.gradient(solid._bell(at[:, points], 4.0 * fps / 120), axis=0), axis=2).max(1) * fps
    goes = cut.runs(v > MOVES, MOVES_FOR * fps)
    if not goes:
        raise cut.Refused(f"You moved very slowly in it: {v.max() * 100:.0f} cm a second at the most.")
    return max(0, goes[0][0] - round(0.15 * fps)), min(len(at) - 1, goes[-1][1] + round(0.25 * fps))


def carried(men):
    """Of each limb: the frames in which one of its points was not seen."""
    return {name: int((men[:, list(ks), 2].min(1) < solid.SEEN).sum()) for name, ks in LIMBS.items()}


def in_sight(men):
    """What the phone did not see of him, in the words he reads; what it says of the angle."""
    n = len(men)
    worst = [(k, v) for k, v in carried(men).items() if v > HARD * n]
    if not worst:
        return "Your arms and legs were in sight nearly all the time."
    parts = [f"your {k} in {v}" for k, v in worst]
    listed = parts[0] if len(parts) == 1 else f"{', '.join(parts[:-1])} and {parts[-1]}"
    sides = {k.split()[0] for k, v in worst if v > 0.4 * n}
    cure = " Filmed from the front both sides are seen." if len(sides) == 1 else ""
    return f"Hidden from the phone, so guessed there: {listed} of {n} pictures.{cure}"


def say(a, start, men, b, told, at, frames, stood):
    n = len(men)
    was, now = spread(b.raw, range(33)), spread(b.at, solid.AT)
    head = bones.facing(b.at)
    most, usual = slide(at, b, told["size"])
    seen = b.off[:, : len(solid.KEPT)][men[:, solid.KEPT, 2] > solid.SEEN]
    hidden = carried(men)
    out = [
        f"Movement: {start:.2f} s to {start + n / a.fps:.2f} s of the clip, {n} pictures; {len(frames)} frames "
        f"at {bones.FPS} a second.",
        f"He was measured standing still for {stood.sum() / a.fps:.1f} s; the camera looks "
        f"{np.degrees(b.camera.down):.0f} degrees down.",
        "Bones, cm, before and now: "
        + "; ".join(f"{k} {was[k][0]:.0f}..{was[k][1]:.0f}, {now[k][0]:.1f}..{now[k][1]:.1f}" for k in was)
        + ".",
        f"A seen point ends {np.median(seen) * 100:.1f} cm from where the picture has it (19 of 20 within "
        f"{np.percentile(seen, 95) * 100:.1f}).",
        "Not seen, so carried, pictures: " + ", ".join(f"{k} {v}" for k, v in hidden.items()) + ".",
        f"Seen: {in_sight(men)}",
        f"He turned {np.degrees(head[-1] - head[0]):.0f} degrees from its start to its end. A standing foot goes "
        f"{most:.1f} cm at the most, {usual:.1f} as a rule.",
    ]
    if np.isfinite(b.pipe):
        out.append(
            f"Pipe: {b.pipe * 100:.0f} cm; tip seen in {b.marked[:, 0].mean() * 100:.0f}% of the pictures, butt in "
            f"{b.marked[:, 1].mean() * 100:.0f}%. A wrist bent over 60 degrees for it in {(told['wrist r'] > 60).sum()}."
        )
        if b.both is not None:
            held = [start + x / a.fps for run in bones.runs(b.both) for x in run]
            out.append(
                f"Both hands on it from {held[0]:.2f} to {held[-1]:.2f} s: the right one {b.hands[0] * 100:.0f} cm from "
                f"the butt, the left {b.hands[1] * 100:.0f}. On the game's body the arms are short of that by "
                f"{told['short'].max() * 100 / 32:.0f} cm at the most."
            )
    else:
        out.append("No pipe was found in his hand: the right hand is read from its knuckles, roughly.")
    return out


def toml(a, start, b, told, film, moves, hidden):
    fps, frames = film
    word = lambda v: json.dumps(v, ensure_ascii=False)
    yield "# A filmed take of the whole body for the pose bench (format 2), made by scripts/dev/capture/take.sh"
    yield "# body. Seconds count from the first frame of clip.gmk, which is the first picture of frames/ too."
    yield "format = 2"
    yield f"name = {word(a.name)}"
    if a.weapon:
        yield f"show = {word(a.weapon)}"
        yield f"weapon = {word(a.weapon)}"
    if a.skill:
        yield f"skill = {word(a.skill)}"
    yield 'body = "clip.gmk"'
    yield f"fps = {fps:g}  # of the pictures"
    yield f"frames = {frames}"
    yield f"start = {moves[0] / a.fps:.3f}  # seconds: he begins to move, and is through"
    yield f"end = {moves[1] / a.fps:.3f}"
    turned = (np.degrees(told["heading"]) + 90 + 180) % 360 - 180
    yield f"faces = {turned:.1f}  # degrees he stood turned from facing the camera, 90 the picture's right"
    if b.both is not None:
        cm = [v * 100 / 32 for v in told["hands"]]
        both = ", ".join(f"{v / a.fps:.3f}" for run in bones.runs(b.both) for v in run)
        yield f"hands = [{cm[0]:.1f}, {cm[1]:.1f}]  # cm from the weapon's butt on a body of the game: right, left"
        yield f"both = [{both}]  # seconds, from and to: the left hand is on it too"
    yield f"hidden = {word(hidden)}"
    yield ""
    yield "[film]"
    yield f"clip = {word(a.clip)}"
    yield f"from = {start:.4f}  # seconds of it"
    yield f"fps = {a.fps:g}"
    yield f"down = {np.degrees(b.camera.down):.2f}  # degrees the camera looks down"
    yield f"pipe = {b.pipe if np.isfinite(b.pipe) else 0:.3f}  # metres; 0: none"
    yield ""
    yield "[bones]  # metres"
    for name, long in b.lengths.items():
        yield f'"{name}" = {long:.3f}'
