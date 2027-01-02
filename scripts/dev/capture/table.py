"""The words of a take (`take.toml`, format 1: the pose bench reads it) and a take's row put into
a copy of the bench's `grips.toml`. Only the standard library: the tests read both back."""
import hashlib
import json
import re

FILMED = "# FILMED by take.sh ship"


def _nums(v):
    return "[" + ", ".join(f"{round(float(x), 2) + 0.0:.2f}" for x in v) + "]"


def keys(rows, secs=None):
    """The lines of `keys = [...]`; `secs`: what a frame is in the clip, for the comments."""
    out = ["keys = ["]
    for k in rows:
        edge = f", edge = {_nums(k['edge'])}" if k["edge"] is not None else ""
        said = f"   # {secs(k['frame']):.3f} s of the clip" if secs else ""
        if secs and not k["seen"]:
            said += ", haft filled in"
        out.append(
            f"    {{ t = {k['t']:.2f}, at = {_nums(k['at'])}, to = {_nums(k['to'])}{edge}, "
            f"turn = {k['turn']:.0f}, lean = {k['lean']:.0f}, slide = {k['slide']:.1f} }},{said}"
        )
    return "\n".join(out + ["]"])


def take(a, f, say, view, right, row):
    first = f.moments[0]
    begin = say["times"][0]
    secs = lambda i: begin + (i - first) / a.fps
    if view == "side":
        way = "right" if right > 0 else "left"
        saw = f"from his {way} side: forward, up and the lean are read from the picture"
        own = "outward, the turn and the hand's slide"
    else:
        way = "camera"
        saw = "from the front: outward and up are read from the picture"
        own = "forward, the turn, the lean and the hand's slide"
    lines = [
        "# A filmed take for the pose bench (format 1), made by scripts/dev/capture/take.sh import",
        f"# from {a.clip}, filmed {saw}.",
        f"# One camera does not see the rest: {own} are the game's own row's",
        f"# ([blow.{a.blow}] of grips.toml). The edge is laid along the cut.",
        f"# View {'guessed' if say['guessed'] else 'as told'}: {view}. He stood about {say['slant']:.0f} degrees off, by his {say['by']}.",
        f"# Marks found: tip {say['tip']:.0f}%, butt {say['butt']:.0f}%; haft filled in in {say['filled']} frames, from the hand in {say['from_hand']}.",
        f"# Its first picture is second {begin:.4f} of the clip.",
        "format = 1",
        f"name = {json.dumps(a.name, ensure_ascii=False)}",
        f"like = {json.dumps(a.blow)}",
        f"fps = {a.fps:g}",
        f"frames = {say['frames']}            # frames/0001.jpg onward, every frame of the movement",
        f"moments = {[m - first for m in f.moments]}   # the frame (from 0) of the parts 0, 1, 2, 3: start, the cut begins, is through, end",
    ]
    if a.weapon:
        lines.append(f"show = {json.dumps(a.weapon)}")
    if a.skill:  # (the bench passes over what it does not know)
        lines += [f"weapon = {json.dumps(a.weapon)}", f"skill = {json.dumps(a.skill)}"]
    lines += [f'faces = "{way}"', "", "[blow]"]
    if row.get("two"):
        lines.append("two = true")
    return "\n".join(lines) + "\n" + keys(f.keys, secs) + "\n"


def _sum(text):
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def untouched(text):
    """A filmed table is as `replaced` made it: nobody saved into it since."""
    first, _, rest = text.partition("\n")
    return first.startswith(FILMED) and first.endswith(_sum(rest))


def replaced(grips, take_text):
    """`grips` with the keys of the take's `like` in place of that blow's own."""
    import tomllib

    take = tomllib.loads(take_text)
    like = take["like"]
    found = re.search(rf"(?ms)^\[blow\.{re.escape(like)}\]\n.*?^keys = (\[.*?^\])", grips)
    # (`.*?` may not run into the next section.)
    if not found or re.search(r"(?m)^\[", grips[found.start() + 1 : found.start(1)]):
        raise ValueError(f"the bench's table has no [blow.{like}]")
    mine = re.search(r"(?ms)^\[blow\]\n.*?^keys = (\[.*?^\])", take_text).group(1)
    rest = grips[: found.start(1)] + mine + grips[found.end(1) :]
    now, was = tomllib.loads(rest), tomllib.loads(grips)
    assert now["blow"].pop(like)["keys"] == take["blow"]["keys"]
    was["blow"].pop(like)
    assert now == was, "more than the blow's keys changed"
    return f"{FILMED}: [blow.{like}] is {json.dumps(take['name'])}. Sum {_sum(rest)}\n{rest}"
