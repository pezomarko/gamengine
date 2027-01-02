#!/usr/bin/env python3
"""The grey figure a creature is painted over (docs/CONTENT.md 7.10):

    figure.py OUT_DIR KEY...      OUT_DIR/pose-KEY.png and OUT_DIR/jobs.json for pod/paint.py

A body of the game's in its T-pose, drawn into the row's proportions (`build` in
assets/gen3d/creatures/creatures.toml), seen from the front. The painter is shown it as "image 1"
and keeps the pose: told in words alone it let the arms hang in five pictures of six. And since
the figure's own joints are known, they are the first word on where the creature's are
(creature.py).
"""
import json
import sys
import tomllib
from pathlib import Path

import numpy as np

sys.dont_write_bytecode = True      # no __pycache__ beside the scripts
HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
ROWS = ROOT / "assets/gen3d/creatures/creatures.toml"
MAN = ROOT / "assets/content/models/avatars/brute.glb"
# What a row may ask of the figure, as the man has it: the trunk's width, the limbs' thickness, the
# legs' length, the arms' length, the head's size, how far the belly stands out (metres).
BUILD = {"wide": 1.0, "thick": 1.0, "legs": 1.0, "arms": 1.0, "head": 1.0, "belly": 0.0}
SHOULDER, CROTCH, JAW = 1.557, 0.97, 1.70          # the man's, metres


def rise(x, a, b):
    t = np.clip((x - a) / (b - a), 0, 1)
    return t * t * (3 - 2 * t)


def drawn(p, build):
    """The man's points in the proportions wanted: one smooth warp of space, for his skin and
    for his joints alike."""
    b = {**BUILD, **build}
    x, y, z = np.asarray(p, float).T
    a, side = np.abs(x), np.sign(x)
    arm = rise(a, 0.24, 0.34) * rise(y, 1.2, 1.35)
    head, leg = rise(y, 1.62, 1.68) * (1 - arm), 1 - rise(y, 0.86, 0.98)
    thick, girth = b["thick"] - 1, np.exp(-((y - 1.15) / 0.16) ** 2) * (1 - arm) * b["belly"]
    ny = np.where(arm > 0, SHOULDER + (y - SHOULDER) * (1 + thick * arm * (1 - 0.35 * rise(a, 0.8, 0.95))), y)
    nz = z * (1 + thick * 0.8 * np.maximum(arm, leg)) * (1 + (b["wide"] - 1) * (1 - arm) * (1 - leg))
    nz = nz + girth * (z > 0) * np.exp(-(a / 0.25) ** 2)
    nx = (a * b["wide"] * (1 - arm) * (1 - leg) + arm * (0.29 * b["wide"] + (a - 0.29) * b["arms"])
          + leg * (0.145 * b["wide"] + (a - 0.145) * (1 + 0.8 * thick)) * (1 - arm)) * (1 + 1.1 * girth)
    big = 1 + (b["head"] - 1) * head
    nx, nz = np.where(head > 0, a * big, nx), np.where(head > 0, z * big, nz)
    ny = np.where(head > 0, JAW + (y - JAW) * big, ny)
    ny = np.where(ny < CROTCH, ny * b["legs"], ny - CROTCH * (1 - b["legs"]))
    return np.stack([side * nx, ny, nz], 1)


def man():
    """The body's skin and joints, +Y up, the face on +Z: (v, f, {bone: point})."""
    import creature as C
    doc, blob = C.read_glb(MAN)
    vs, fs, at = [], [], 0
    for mesh in doc["meshes"]:
        for prim in mesh["primitives"]:
            vs.append(C.accessor(doc, blob, prim["attributes"]["POSITION"]).astype(float))
            fs.append(C.accessor(doc, blob, prim["indices"]).reshape(-1, 3).astype(np.int64) + at)
            at += len(vs[-1])
    skin = doc["skins"][0]
    bind = C.accessor(doc, blob, skin["inverseBindMatrices"]).reshape(-1, 4, 4).transpose(0, 2, 1)
    joints = {doc["nodes"][n]["name"]: np.linalg.inv(m)[:3, 3] for n, m in zip(skin["joints"], bind)}
    return np.concatenate(vs), np.concatenate(fs), {b: joints[b] for b in C.BODY if b in joints}


def figure(build):
    v, f, joints = man()
    names = list(joints)
    return drawn(v, build), f, dict(zip(names, drawn(np.stack([joints[b] for b in names]), build)))


def picture(v, f, path, side=1024, span=2.85):
    import creature as C
    from embreex import rtcore_scene as rtcs
    from embreex.mesh_construction import TriangleMesh
    from PIL import Image
    scene = rtcs.EmbreeScene()
    TriangleMesh(scene, v[f].astype(np.float32))
    g = ((np.arange(side) + 0.5) / side - 0.5) * span
    x, y = np.meshgrid(g, v[:, 1].max() / 2 - g)
    from_ = np.stack([x.ravel(), y.ravel(), np.full(x.size, 5.0)], 1).astype(np.float32)
    hit = scene.run(from_, np.tile([0, 0, -1.0], (len(from_), 1)).astype(np.float32))
    lit = 90 + 95 * np.clip(C.gen3d.face_normals(v, f)[0][hit] @ [0.3, 0.5, 0.81], 0, 1)
    page = np.where(hit >= 0, lit, 205).reshape(side, side).astype(np.uint8)
    Image.fromarray(page).convert("RGB").save(path)


def main():
    out, keys = Path(sys.argv[1]), sys.argv[2:]
    out.mkdir(parents=True, exist_ok=True)
    doc = tomllib.loads(ROWS.read_text())
    words = doc["words"]
    jobs = []
    for row in doc["creature"]:
        if row["key"] not in keys:
            continue
        v, f, _ = figure(row.get("build", {}))
        picture(v, f, out / f"pose-{row['key']}.png")
        text = " ".join(" ".join((words["look"], words["over"], row["motif"], words["pose"])).split())
        jobs += [{"prompt": text, "seed": s, "width": 1024, "height": 1024, "out": f"pic/{row['key']}-{s}.png",
                  "refs": [f"pose-{row['key']}.png"]} for s in row.get("seeds", [1, 2, 3, 4])]
    (out / "jobs.json").write_text(json.dumps(jobs, indent=1))
    print(f"figure: {len(jobs)} pictures to paint")


if __name__ == "__main__":
    main()
