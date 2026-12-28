"""One filmed movement as a clip of the game (`take.sh body`): the pictures read, the body solved
in space (`solid`), its bones turned (`bones`), and what was measured said and written down.

A folder a movement, beside the takes and never in the repo: `clip.gmk` (what
assets/content/anims/ has for the game's own clips), `body.toml` (the numbers), `body.npz` (the
points in space a picture of the film, for whoever draws or corrects them).
"""
import os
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
LIMBS = {  # what is carried when it is not seen: the points that say so
    "left arm": (13, 15), "right arm": (14, 16), "left leg": (25, 27), "right leg": (26, 28),
}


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
    b = solid.solve(men, stood, a.fps, size, pipe_in(files, room, men, a.fps, stood))
    frames, told, at = bones.clip_of(b, stood, a.fps)
    part = f"{os.path.dirname(out)}/.part-{os.path.basename(out)}"
    os.makedirs(part)
    bones.save(f"{part}/clip.gmk", frames)
    np.savez_compressed(f"{part}/body.npz", at=b.at, stands=b.stands, men=men, pivots=at, marked=b.marked,
                        floor=b.floor, down=b.camera.down, focal=b.camera.focal)
    lines = say(a, start, men, b, told, at, frames, stood)
    Path(part, "body.toml").write_text("\n".join(toml(a, start, b, told, len(frames))) + "\n")
    os.rename(part, out)
    print("\n".join(lines))
    print(f"Clip: {a.takes_name}/{os.path.basename(out)}/clip.gmk")


def carried(men):
    """Of each limb: the frames in which one of its points was not seen."""
    return {name: int((men[:, list(ks), 2].min(1) < solid.SEEN).sum()) for name, ks in LIMBS.items()}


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
        f"He turned {np.degrees(head[-1] - head[0]):.0f} degrees from its start to its end. A standing foot goes "
        f"{most:.1f} cm at the most, {usual:.1f} as a rule.",
    ]
    if np.isfinite(b.pipe):
        out.append(
            f"Pipe: {b.pipe * 100:.0f} cm; tip seen in {b.marked[:, 0].mean() * 100:.0f}% of the pictures, butt in "
            f"{b.marked[:, 1].mean() * 100:.0f}%. A wrist bent over 60 degrees for it in {(told['wrist r'] > 60).sum()}."
        )
    else:
        out.append("No pipe was found in his hand: the right hand is read from its knuckles, roughly.")
    return out


def toml(a, start, b, told, frames):
    yield f'name = "{a.name}"'
    yield f'clip = "{a.clip}"'
    yield f"from = {start:.4f}  # seconds of the film; the clip's first frame"
    yield f"film_fps = {a.fps:g}"
    yield f"fps = {bones.FPS}"
    yield f"frames = {frames}"
    yield f"down = {np.degrees(b.camera.down):.2f}  # degrees the camera looks down"
    yield f"heading = {np.degrees(told['heading']) + 90:.2f}  # degrees he stood turned from facing the camera"
    yield f"pipe = {b.pipe if np.isfinite(b.pipe) else 0:.3f}  # metres; 0: none"
    yield "[bones]  # metres"
    for name, long in b.lengths.items():
        yield f'"{name}" = {long:.3f}'
