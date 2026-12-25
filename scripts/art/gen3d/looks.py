#!/usr/bin/env python3
"""Pictures of the library's pieces from the game's own renderer, and the page they are judged
on (CONTENT.md 7.9).

    looks.py shoot [KEY...]     ingest the finished models, picture each (its front and its back
                                at two metres, at ten beside the pack's own piece; a weapon also
                                in a hand), cut the pictures to tiles
    looks.py page OUT_DIR       the catalogue: OUT_DIR/index.html and its pictures
    looks.py sheet OUT.jpg KEY...   the tiles of some pieces on one sheet, to grade them by
    looks.py file               into the repository what the rows' grades keep: each model and a
                                small copy of its picture beside its family's table, and
                                sources.json (the SHA-256 of every picture and raw mesh, which
                                stay outside)

$GM_ART_LIBRARY holds the results (library.py pull) and takes `gmm/` and `looks/`; $GM_CLIENT
and $GM_TOOLS are the binaries, $GM_LOOK_MAP a built map with an open, sunlit floor round its
start (`gm-tools map gen-props`, `map build`). Needs Pillow and numpy.
"""
import hashlib
import html
import json
import math
import os
import shutil
import struct
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

import library

STORE = library.STORE
ROOT = library.ROOT
UNITS = 32.0                    # a metre
W, H = 1920, 1080
LENS = (H / 2) / math.tan(math.radians(75 / 2))     # pixels a unit at a distance of one
TILE = 288
STRIP, SMALL = 4 * TILE + 12, 192          # a piece's four looks side by side, and its concept


def env(name):
    return os.environ.get(name) or sys.exit(f"looks: set {name}")


def around(target, azimuth, height, distance):
    """An eye round a point (forward, left, up), looking at it: `azimuth` 0 is its front."""
    a, e = math.radians(azimuth), math.radians(height)
    f, l, u = target
    return "%.2f,%.2f,%.2f,%.2f,%.2f" % (
        f + distance * math.cos(e) * math.cos(a), l + distance * math.cos(e) * math.sin(a), u + distance * math.sin(e), azimuth + 180, height)


def standing(data):
    """A prop's .glb (its length along +Z, the grip at the origin) stood on the ground as a
    scenery piece's is (+Y up): to look at it alone."""
    size = struct.unpack_from("<I", data, 12)[0]
    doc = json.loads(data[20:20 + size])
    body = bytearray(data[28 + size:])
    for which in (0, 1):
        acc = doc["accessors"][which]
        at = doc["bufferViews"][acc["bufferView"]]["byteOffset"]
        v = np.frombuffer(bytes(body[at:at + acc["count"] * 12]), "<f4").reshape(-1, 3)
        v = np.stack([v[:, 0], v[:, 2], -v[:, 1]], 1)
        if which == 0:
            v = v - np.array([(v[:, 0].min() + v[:, 0].max()) / 2, v[:, 1].min(), (v[:, 2].min() + v[:, 2].max()) / 2])
            acc["min"], acc["max"] = [float(x) for x in v.min(0)], [float(x) for x in v.max(0)]
        body[at:at + acc["count"] * 12] = v.astype("<f4").tobytes()
    js = json.dumps(doc, separators=(",", ":"), sort_keys=True).encode()
    js += b" " * ((4 - len(js) % 4) % 4)
    return (struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(body)) + struct.pack("<II", len(js), 0x4E4F534A) + js
            + struct.pack("<II", len(body), 0x004E4942) + bytes(body))


def ingest(files, out, *flags):
    """The game's reading of the models: {key: facts}. One that is refused is told and left out."""
    if not files:
        return {}
    got = subprocess.run([env("GM_TOOLS"), "gen3d", "ingest", *map(str, files), "--out", str(out), *flags], capture_output=True, text=True)
    for line in got.stderr.splitlines():
        if "models refused" not in line:
            print("looks:", line)
    return {r["key"]: r for r in map(json.loads, got.stdout.splitlines())}


def cut_out(picture, distance, radius, least=60):
    """The tile round the middle of a frame: the piece and a third as much air."""
    half = min(max(least, int(LENS * radius / distance * 1.22)), H // 2)
    im = picture.crop((W // 2 - half, H // 2 - half, W // 2 + half, H // 2 + half))
    return im.resize((TILE, TILE), Image.LANCZOS)


def shoot(keys):
    rows = {r["key"]: r for r in library.plan()["pieces"]}
    facts_file = STORE / "facts.json"
    facts = json.loads(facts_file.read_text()) if facts_file.exists() else {}
    looks, gmm = STORE / "looks", STORE / "gmm"
    looks.mkdir(exist_ok=True)
    gmm.mkdir(exist_ok=True)
    kits = tomllib.loads((ROOT / "assets/scenery/scenery.toml").read_text())
    if not keys:
        # What has no picture yet, or a newer model than its picture.
        keys = [k for k in rows if (STORE / "done" / f"{k}.glb").exists() and not (
            (looks / f"{k}.jpg").exists() and (looks / f"{k}.jpg").stat().st_mtime > (STORE / "done" / f"{k}.glb").stat().st_mtime)]
    for at in range(0, len(keys), 24):
        some = keys[at:at + 24]
        with tempfile.TemporaryDirectory(prefix="gen2-looks-", dir="/dev/shm") as tmp:
            tmp = Path(tmp)
            still = [k for k in some if rows[k]["kind"] == "scenery"]
            held = [k for k in some if rows[k]["kind"] == "prop"]
            stood = []
            for k in held:
                stood.append(tmp / f"{k}.glb")
                stood[-1].write_bytes(standing((STORE / "done" / f"{k}.glb").read_bytes()))
            (tmp / "hand").mkdir()
            got = ingest([STORE / "done" / f"{k}.glb" for k in still] + stood, gmm)
            hand = ingest([STORE / "done" / f"{k}.glb" for k in held], tmp / "hand", "--prop")
            book, plan = [], {}
            for k in some:
                if k not in got or (rows[k]["kind"] == "prop" and k not in hand):
                    continue
                f = got[k]
                size = [b - a for a, b in zip(f["mins"], f["maxs"])]
                radius = math.sqrt(sum(s * s for s in size)) / 2
                middle = (0, 0, size[2] / 2)
                up = 20 if size[2] < 40 else 10
                # What lies on a counter or in a palm is looked at from a metre, the rest from two.
                metres = 1 if max(size) < 13 else 2
                near = metres * UNITS + max(size[0], size[1]) / 2
                model = str(gmm / f"{k}.gmm")
                shots = [("front", near, radius, f"eye={around(middle, 32, up, near)} stand={model}@0,0,0"),
                         ("back", near, radius, f"eye={around(middle, 212, up, near)} stand={model}@0,0,0")]
                far = 10 * UNITS
                if rows[k]["kind"] == "prop":
                    grip = f"hold={tmp}/hand/{k}.gmm"
                    shots += [("hand", 74, 34, f"eye={around((6, -12, 34), -62, 8, 74)} {grip}"),
                              ("far", far, 52, f"eye={around((6, -12, 34), -62, 6, far)} {grip}")]
                    facts[k] = dict(f, bytes=hand[k]["bytes"], etc_bytes=hand[k]["etc_bytes"], metres=metres)
                else:
                    kit = rows[k].get("beside", "crate")
                    aside = size[1] / 2 + kits[kit]["maxs"][1] + 14
                    shots += [("kit", 100 + near - 64, max(aside, radius, 24) * 0.75 + 14, f"eye={around((0, aside / 2, 16), 20, 12, 100 + near - 64)} stand={model}@0,0,0 stand={kit}@0,{aside:.1f},0"),
                              ("far", far, max(aside * 0.8 + 14, radius + 14, 52), f"eye={around((0, aside / 2, size[2] / 2), 20, 8, far)} stand={model}@0,0,0 stand={kit}@0,{aside:.1f},0")]
                    facts[k] = dict(f, metres=metres)
                plan[k] = shots
                book += [f"{tmp}/{k}.{name}.png {words}" for name, _, _, words in shots]
            (tmp / "book.txt").write_text("\n".join(book) + "\n")
            log = open(STORE / "looks.log", "a")
            subprocess.run([env("GM_CLIENT"), "--offline", "--headless", "--map", env("GM_LOOK_MAP"), "--size", f"{W}x{H}", "--pieces", str(tmp / "book.txt"),
                            "--crowd", "1", "--crowd-state", "idle,0", "--cache-dir", str(tmp / "cache"), *os.environ.get("GM_LOOK_ARGS", "").split()],
                           cwd=ROOT, stdout=log, stderr=subprocess.STDOUT, env=dict(os.environ, ALSA_CONFIG_PATH="/dev/null"), check=True)
            for k, shots in plan.items():
                strip = Image.new("RGB", (TILE * len(shots) + 4 * (len(shots) - 1), TILE), (24, 24, 28))
                for i, (name, distance, radius, _) in enumerate(shots):
                    im = Image.open(tmp / f"{k}.{name}.png").convert("RGB")
                    strip.paste(cut_out(im, distance, radius), (i * (TILE + 4), 0))
                strip.save(looks / f"{k}.jpg", quality=88)
        facts_file.write_text(json.dumps(facts, indent=1, sort_keys=True))
        print(f"looks: {min(at + 24, len(keys))} of {len(keys)}", flush=True)


def sheet(out, keys, wide=2):
    """Strips with their names: two columns of pieces, their concept picture first."""
    tile = 176
    rows = {r["key"]: r for r in library.plan()["pieces"]}
    cell = tile * 5 + 10
    page = Image.new("RGB", (cell * wide, (tile + 18) * math.ceil(len(keys) / wide)), (24, 24, 28))
    pen = ImageDraw.Draw(page)
    for i, k in enumerate(keys):
        x, y = (i % wide) * cell, (i // wide) * (tile + 18)
        pic = Image.open(STORE / "cut" / f"{k}.png").convert("RGBA")
        bed = Image.new("RGBA", pic.size, (104, 104, 110, 255))
        bed.alpha_composite(pic)
        page.paste(bed.convert("RGB").resize((tile, tile), Image.LANCZOS), (x, y + 16))
        look = STORE / "looks" / f"{k}.jpg"
        if look.exists():
            im = Image.open(look)
            page.paste(im.resize((tile * 4, round(im.height * tile * 4 / im.width)), Image.LANCZOS), (x + tile + 2, y + 16))
        eye = STORE / "low" / f"{rows[k].get('of', k)}.eye.json"
        fit = f"   outline {json.loads(eye.read_text())['fit'][1]:.2f}" if eye.exists() else ""
        pen.text((x + 4, y + 2), f"{rows[k]['family']}/{k}{fit}", fill=(255, 240, 140))
    page.save(out, quality=88)


def page(out):
    out = Path(out)
    (out / "sheets").mkdir(parents=True, exist_ok=True)
    facts = json.loads((STORE / "facts.json").read_text())
    # What the pieces cost at an earlier finish, where it was kept: shown beside what they cost now.
    kept = STORE / "before.json"
    was = json.loads(kept.read_text()) if kept.exists() else {}
    spent = {"was": [0, 0, 0], "now": [0, 0, 0], "all": [0, 0, 0]}
    count = {"holds": 0, "weak": 0, "failed": 0, "": 0}
    parts, menu = [], []
    for name, family, pieces in library.families():
        cards, mine = [], {"holds": 0, "weak": 0, "failed": 0, "": 0}
        # Eight pieces a sheet, by their place in the table (one that is still to come leaves a
        # gap): sixty files to publish and not nine hundred, and a new piece changes one.
        n = {at: len(pieces[at:at + 8]) for at in range(0, len(pieces), 8)}
        sheets = {at: Image.new("RGB", (STRIP + SMALL, TILE * n[at]), (24, 24, 28)) for at in n}
        for place, row in enumerate(pieces):
            k = row["key"]
            if not (STORE / "looks" / f"{k}.jpg").exists() or k not in facts:
                continue
            grade = row.get("grade", "")
            mine[grade] += 1
            at, i = place // 8 * 8, place % 8
            sheets[at].paste(Image.open(STORE / "looks" / f"{k}.jpg"), (0, i * TILE))
            pic = Image.open(STORE / "cut" / f"{k}.png").convert("RGBA")
            bed = Image.new("RGBA", pic.size, (104, 104, 110, 255))
            bed.alpha_composite(pic)
            sheets[at].paste(bed.convert("RGB").resize((SMALL, SMALL), Image.LANCZOS), (STRIP, i * TILE))
            sheet_ = f'<img loading="lazy" src="sheets/{name}-{at // 8 + 1}.jpg" style="--i:{i};--n:{n[at]}" alt="">'
            f = facts[k]
            size = " x ".join(f"{(b - a) / UNITS:.2f}" for a, b in zip(f["mins"], f["maxs"]))
            prop = row.get("kind", family.get("kind")) == "prop"
            note = row.get("note", "")
            sums = [("all", f)]
            before = ""
            if k in was and was[k]["bytes"] != f["bytes"]:
                before = f'<br><s>{was[k]["triangles"]} triangles, {was[k]["bytes"] / 1000:.1f} KB</s>'
                sums += [("was", was[k]), ("now", f)]
            for name_, x in sums:
                spent[name_] = [a + b for a, b in zip(spent[name_], (1, x["triangles"], x["bytes"]))]
            cards.append(
                f'<article class="{grade or "none"}"><header><h3>{html.escape(k.replace("_", " "))}</h3>'
                f'<b>{grade or "not graded"}</b></header><div class="look">{sheet_}</div>'
                f'<p class="under"><span>front, {f.get("metres", 2)} m</span><span>back, {f.get("metres", 2)} m</span><span>{"in a hand, 2 m" if prop else "beside the kit, 3 m"}</span>'
                f'<span>10 m</span></p><footer><div class="concept">{sheet_}</div><p>{f["triangles"]} triangles, '
                f'{f["bytes"] / 1000:.1f} KB{before}<br>{size} m{"<br>repaint of " + row["of"].replace("_", " ") if "of" in row else ""}'
                f'{"<br><i>" + html.escape(note) + "</i>" if note else ""}</p></footer></article>')
        if not cards:
            continue
        for at, made in sheets.items():
            made.save(out / "sheets" / f"{name}-{at // 8 + 1}.jpg", quality=86)
        for g in count:
            count[g] += mine[g]
        told = ", ".join(f"{n} {g or 'not graded'}" for g, n in mine.items() if n)
        menu.append(f'<a href="#{name}">{html.escape(family["title"])} <small>{len(cards)}</small></a>')
        parts.append(f'<section id="{name}"><h2>{html.escape(family["title"])}</h2><p class="told">{told}</p><div class="grid">{"".join(cards)}</div></section>')
    total = sum(count.values())
    told = ", ".join(f"{n} {w}" for w, n in (("hold", count["holds"]), ("weak", count["weak"]), ("failed", count["failed"]), ("not graded yet", count[""])) if n)
    left = sum(len(pieces) for _, _, pieces in library.families()) - total
    n, tris, size = spent["all"]
    cost = f"All {n} together: {tris:,} triangles, {size / 1e6:.1f} MB as the game loads them; {size / n / 1000:.0f} KB and {tris / n:.0f} triangles a piece."
    if spent["was"][0]:
        (n, a, b), (_, c, d) = spent["was"], spent["now"]
        cost += f" {n} of them were cut again by their size: {a:,} triangles and {b / 1e6:.1f} MB before, {c:,} and {d / 1e6:.1f} MB now."
    (out / "index.html").write_text(PAGE.format(menu="".join(menu), parts="".join(parts), total=total, told=told, cost=cost, queued=f"; {left} more are still being made" if left else ""))
    print(f"looks: {total} pieces on {out / 'index.html'} ({told})")


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def file():
    told, kept, size = {}, 0, 0
    for name, _, pieces in library.families():
        home = library.LIBRARY / name
        for row in pieces:
            k = row["key"]
            keep = row.get("grade") in ("holds", "weak")
            for made in (home / f"{k}.glb", home / f"{k}.jpg"):
                if made.exists() and not keep:
                    made.unlink()
            if not (STORE / "done" / f"{k}.glb").exists():
                continue
            told[k] = {"picture": sha(STORE / "pic" / f"{k}.png"), "model": sha(STORE / "done" / f"{k}.glb")}
            raw = STORE / "raw" / f"{k}.ply"
            if raw.exists():
                told[k]["raw"] = sha(raw)
            if keep:
                shutil.copyfile(STORE / "done" / f"{k}.glb", home / f"{k}.glb")
                pic = Image.open(STORE / "cut" / f"{k}.png").convert("RGBA")
                bed = Image.new("RGBA", pic.size, (200, 200, 200, 255))
                bed.alpha_composite(pic)
                bed.convert("RGB").resize((176, 176), Image.LANCZOS).save(home / f"{k}.jpg", quality=78, optimize=True)
                kept += 1
                size += (home / f"{k}.glb").stat().st_size + (home / f"{k}.jpg").stat().st_size
    (library.LIBRARY / "sources.json").write_text(json.dumps(told, indent=0, sort_keys=True) + "\n")
    print(f"looks: {kept} pieces filed, {size} bytes")


PAGE = """<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Generated pieces</title>
<meta name="claude:search" content="A catalogue of generated 3D pieces for a fantasy role-playing game: weapons, chests, furniture, food, forest things, by family. Each card shows a piece from four views of the game's renderer, the painting it was made from, its grade (holds, weak or failed), its triangles and its size. Dark page, buttons to jump to a family or show one grade, a click enlarges a row. Also: model gallery, asset library, contact sheet.">
<style>
:root {{ color-scheme: dark; --ink: #e8e2d4; --dim: #a39c8c; --ground: #17171b; --card: #222228; --line: #34343c; --holds: #7fc27a; --weak: #e0b252; --failed: #dc6a5a; }}
* {{ box-sizing: border-box; }}
body {{ margin: 0; background: var(--ground); color: var(--ink); font: 15px/1.45 system-ui, sans-serif; }}
.top {{ padding: 28px 24px 8px; max-width: 900px; }}
h1 {{ font-size: 28px; margin: 0 0 6px; }}
.top p {{ margin: 6px 0; color: var(--dim); }}
nav {{ position: sticky; top: 0; z-index: 2; display: flex; flex-wrap: wrap; gap: 6px; padding: 10px 24px; background: var(--ground); border-bottom: 1px solid var(--line); }}
nav a, nav button {{ color: var(--ink); background: var(--card); border: 1px solid var(--line); border-radius: 4px; padding: 3px 9px; text-decoration: none; font: inherit; font-size: 13px; cursor: pointer; }}
nav a, nav button {{ flex: 0 0 auto; white-space: nowrap; }}
nav small {{ color: var(--dim); }}
nav button[aria-pressed=true] {{ border-color: var(--ink); }}
section {{ padding: 12px 24px 20px; scroll-margin-top: 90px; }}
h2 {{ font-size: 20px; margin: 14px 0 0; }}
.told {{ margin: 0 0 10px; color: var(--dim); font-size: 13px; }}
.grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(min(100%, 560px), 1fr)); gap: 12px; }}
article {{ background: var(--card); border: 1px solid var(--line); border-radius: 6px; overflow: hidden; }}
article header {{ display: flex; justify-content: space-between; align-items: baseline; padding: 8px 12px; }}
h3 {{ font-size: 15px; margin: 0; text-transform: capitalize; }}
header b {{ font-size: 13px; font-weight: 600; color: var(--dim); }}
.holds header b {{ color: var(--holds); }} .weak header b {{ color: var(--weak); }} .failed header b {{ color: var(--failed); }}
.look {{ position: relative; overflow: hidden; aspect-ratio: 1164 / 288; cursor: zoom-in; }}
.look img {{ position: absolute; left: 0; top: calc(-100% * var(--i)); width: calc(100% * 1356 / 1164); height: calc(100% * var(--n)); }}
.under {{ display: grid; grid-template-columns: repeat(4, 1fr); margin: 0; font-size: 12px; color: var(--dim); text-align: center; padding: 3px 0; }}
footer {{ display: flex; gap: 12px; padding: 6px 12px 10px; align-items: center; }}
.concept {{ position: relative; overflow: hidden; flex: none; width: 64px; height: 64px; border-radius: 4px; }}
.concept img {{ position: absolute; left: -388px; top: calc(-96px * var(--i)); width: 452px; height: calc(96px * var(--n)); }}
footer p {{ margin: 0; font-size: 13px; color: var(--dim); }}
footer s {{ opacity: .7; }}
body.only-holds article:not(.holds), body.only-weak article:not(.weak), body.only-failed article:not(.failed) {{ display: none; }}
dialog {{ border: 0; padding: 0; background: none; max-width: 100vw; overflow: auto; }}
dialog .look {{ width: max(96vw, 1164px); cursor: zoom-out; }}
dialog::backdrop {{ background: rgba(0, 0, 0, .8); }}
/* A phone: the families in one row that is pushed sideways, not in thirteen that fill the screen. */
@media (max-width: 1000px) {{
  nav {{ flex-wrap: nowrap; overflow-x: auto; -webkit-overflow-scrolling: touch; scrollbar-width: thin; padding: 8px 12px; }}
  section {{ padding: 10px 12px 16px; scroll-margin-top: 56px; }}
  .top {{ padding: 18px 12px 6px; }}
  h1 {{ font-size: 22px; }}
  .under {{ font-size: 10px; }}
}}
</style></head><body>
<div class="top"><h1>Generated pieces for the game</h1>
<p>{total} pieces: {told}{queued}. Every picture is the game's own renderer; none of this is in the game yet.</p>
<p>{cost}</p>
<p>In each row: the piece from its front and from behind at two metres (small things at one), then beside one of the kit's own pieces (a weapon: in a hand), then at ten metres. The small square is the painted picture it was made from. A click enlarges a row.</p></div>
<nav>{menu}<button data-only="holds">Only what holds</button><button data-only="weak">Only weak</button><button data-only="failed">Only failed</button></nav>
{parts}
<dialog></dialog>
<script>
const box = document.querySelector('dialog');
document.addEventListener('click', e => {{
  if (e.target.closest('dialog')) return box.close();
  const look = e.target.closest('.look');
  if (look) {{ box.replaceChildren(look.cloneNode(true)); box.showModal(); }}
  const b = e.target.closest('button[data-only]');
  if (b) {{ const c = 'only-' + b.dataset.only, on = document.body.className === c;
    document.body.className = on ? '' : c;
    document.querySelectorAll('button[data-only]').forEach(x => x.setAttribute('aria-pressed', !on && x === b)); }}
}});
</script></body></html>
"""


def main():
    if len(sys.argv) < 2 or sys.argv[1] not in ("shoot", "page", "sheet", "file"):
        sys.exit(__doc__)
    if sys.argv[1] == "shoot":
        shoot(sys.argv[2:])
    elif sys.argv[1] == "page":
        page(sys.argv[2])
    elif sys.argv[1] == "file":
        file()
    else:
        sheet(sys.argv[2], sys.argv[3:])


if __name__ == "__main__":
    main()
