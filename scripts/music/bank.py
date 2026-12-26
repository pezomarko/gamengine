"""The note bank: the recorded single notes the game's sequencer plays (way (c)), cut from
the fetched libraries exactly as the coder ships them. Package C2.

    python -I bank.py build  [--out DIR] [--mixed]     # cut every note; write the bank
    python -I bank.py verify [--out DIR]               # the libraries and the bank against their hashes
    python -I bank.py table  [--out DIR]               # the table of BANK.md: every note, and what the scores ask of it
    python -I bank.py c1                               # the first sixteen cut C1's way, against C1's cached arrays

What is written to DIR (default: ../bank beside the tools):

    NAME.wav          one note: mono, signed 16-bit PCM, 22,050 Hz, a 44-byte header
    bank.toml         the table: every note's family, rate, root as measured, length, loop,
                      hash; every instrument's notes, kind, release, lead and level
    music.gmb         all of it as one file for the game (PLAYER-SPEC.md 4)
    SOURCES.sha256    every file of the libraries a note was cut from, with its SHA-256

How a note is cut (the same for every note, so that the bank is the libraries and this
file and nothing else):

1. The note as way (a)'s sampler makes it (sampler.py: the nearest recorded note, turned
   to the wanted pitch by the pitch MEASURED in the recording, high-passed under the
   instrument, both sides brought to the same power), dry, in mono, at 22,050 Hz.
2. A held note: its level is evened out from its loop's start on (a slow gain that
   follows the level over a quarter of a second: the recorded players swell and fade, and
   a swell inside a loop comes back with every turn). The loop's end is put where the
   sound is most like what precedes the loop's start, and folded into it, the fold kept
   as loud as what it joins. A struck note: cut to its length and faded out over its last
   quarter.
3. Its peak is set to 0.8 of full scale, as the game's patches are.
4. Sixteen bits, at 22,050 Hz. (`--mixed` instead stores a note with nothing above
   5.5 kHz to lose at 11,025 Hz, what "nothing" is being `HALF_RATE_DB`: measured, and
   not chosen: BANK.md 5.)

Everything is seeded: the same libraries give the same bytes.
"""

from __future__ import annotations

import hashlib
import json
import os
import struct
import sys

import numpy as np
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sampler as sm  # noqa: E402
import score as sc  # noqa: E402
from sampleinfo import midi_to_hz, yin_f0  # noqa: E402

RATE = 22_050
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(os.path.dirname(HERE), "bank")
SCORES = os.path.join(os.path.dirname(HERE), "scores")
C1_CACHE = os.path.join(sm.CACHE, "zones-c")   # the first study's arrays, in the cache (sampler.py)
PEAK = 0.8
# A note is stored at half the rate when, over the whole note AND in its first 40 ms (the
# pluck or the stroke, where the top of a sound is), what lies above 5,512 Hz is this far
# under the whole.
HALF_RATE_DB = -50.0

# name, family, the sampler's instrument, root (MIDI number), velocity it is taken at,
#   held: (settle seconds, loop seconds, crossfade seconds) or None,
#   struck: seconds kept or None, and for the bell a time constant that shuts it sooner.
NOTES = [
    ("harp_50", "harp", "harp", 50, 64, None, 2.4, None),
    ("harp_62", "harp", "harp", 62, 64, None, 2.2, None),
    ("harp_74", "harp", "harp", 74, 64, None, 1.6, None),
    ("flute_72", "flute", "flute", 72, 76, (0.35, 1.6, 0.06), None, None),
    ("flute_79", "flute", "flute", 79, 76, (0.35, 1.6, 0.06), None, None),
    ("basses_33", "strings", "basses", 33, 60, (0.6, 1.8, 0.3), None, None),
    ("celli_45", "strings", "celli", 45, 60, (0.6, 2.2, 0.3), None, None),
    ("celli_57", "strings", "celli", 57, 60, (0.6, 2.2, 0.3), None, None),
    ("violins_69", "strings", "violins", 69, 60, (0.6, 2.2, 0.3), None, None),
    ("violins_81", "strings", "violins", 81, 60, (0.6, 2.2, 0.3), None, None),
    ("choir_men_50", "choir", "choir_men", 50, 64, (0.6, 2.4, 0.35), None, None),
    ("choir_men_57", "choir", "choir_men", 57, 64, (0.6, 2.4, 0.35), None, None),
    ("choir_women_62", "choir", "choir_women", 62, 64, (0.6, 2.4, 0.35), None, None),
    ("choir_women_69", "choir", "choir_women", 69, 64, (0.6, 2.4, 0.35), None, None),
    ("lowstrings_38", "lowstrings", "lowstrings", 38, 90, None, 0.5, None),
    ("drum_36", "drum", "drum", 36, 80, None, 1.2, None),
    # What the City adds (package C2). The dungeon, the title and the stings add nothing.
    ("oboe_70", "oboe", "oboe", 70, 76, (0.35, 1.6, 0.06), None, None),
    ("oboe_77", "oboe", "oboe", 77, 76, (0.35, 1.6, 0.06), None, None),
    ("bell_60", "bell", "bell", 60, 64, None, 2.5, 0.9),
    ("handdrum_60", "handdrum", "handdrum", 60, 80, None, 0.5, None),
]
C1_NAMES = {"drum_36": "drum"}        # C1's cache called the drum's note `drum_36` too

# The instruments of a score (score.py's numbers) and how the bank plays each:
#   family   whose notes it plays
#   kind     rings: its note plays to its end whatever the score's length says
#            held: the note's start, then its loop until the score's note ends, then let go
#            stopped: it rings for the score's length and is then let go (a damped string)
#            asis: unpitched, played as recorded (the big drum)
#            tuned: unpitched, the score's pitch tunes it from C4 (the hand drum)
#   release  seconds to -60 dB once it is let go
#   lead     seconds its voice starts before the note's time (a bow and a breath speak late)
PLAY = {
    "harp":        dict(family="harp", kind="rings", release=0.0, lead=0.0),
    "flute":       dict(family="flute", kind="held", release=0.16, lead=0.03),
    "violins":     dict(family="strings", kind="held", release=0.55, lead=0.10),
    "violas":      dict(family="strings", kind="held", release=0.55, lead=0.10),
    "celli":       dict(family="strings", kind="held", release=0.55, lead=0.10),
    "basses":      dict(family="strings", kind="held", release=0.55, lead=0.10),
    "choir_women": dict(family="choir", kind="held", release=0.65, lead=0.12),
    "choir_men":   dict(family="choir", kind="held", release=0.65, lead=0.12),
    "lowstrings":  dict(family="lowstrings", kind="rings", release=0.0, lead=0.0),
    "drum":        dict(family="drum", kind="asis", release=0.0, lead=0.0),
    "oboe":        dict(family="oboe", kind="held", release=0.14, lead=0.03),
    "bell":        dict(family="bell", kind="rings", release=0.0, lead=0.0),
    "lute":        dict(family="harp", kind="stopped", release=0.25, lead=0.0),
    "handdrum":    dict(family="handdrum", kind="tuned", release=0.0, lead=0.0),
}
KINDS = ["rings", "held", "stopped", "asis", "tuned"]
FAMILIES = ["harp", "flute", "strings", "choir", "lowstrings", "drum", "oboe", "bell", "handdrum"]


class Logged(sm.Sampler):
    """The sampler, noting every file of the libraries it reads for the note in hand."""

    def __init__(self, seed_text):
        super().__init__(seed_text)
        self.read: list = []

    def _shifted(self, inst, zone, midi):
        self.read.append(zone.path)
        return super()._shifted(inst, zone, midi)

    def _drum(self, vel):
        for limit, files in sm.DRUM["hits"]:
            if vel <= limit:
                break
        self.read.append(os.path.join(sm.DRUM["folder"], files[self.drum_turn % len(files)]))
        return super()._drum(vel)

    def _handdrum(self, midi, vel):
        self.read.append(os.path.join(sm.HANDDRUM["folder"], sm.HANDDRUM["files"][self.hand_turn % len(sm.HANDDRUM["files"])]))
        return super()._handdrum(midi, vel)

    def _world(self, row):
        self.read.append(os.path.join(sm.VOCAL, row["file"]))
        return super()._world(row)


def source_note(smp, inst, midi, vel, seconds):
    """Step 1: the note as way (a)'s sampler makes it, dry, mono, 22,050 Hz (as C1 cut it)."""
    smp.read = []
    y, _early = smp.note(inst, midi, vel, seconds)
    mono = y.mean(axis=1)
    return signal.resample_poly(mono, 1, 2), sorted(set(smp.read))


def level_curve(x, win_s=0.25):
    """The level of a sound over a quarter of a second, sample by sample."""
    w = int(win_s * RATE) | 1
    k = np.hanning(w)
    k /= k.sum()
    p = signal.fftconvolve(x * x, k, mode="same")
    norm = signal.fftconvolve(np.ones(len(x)), k, mode="same")
    return np.sqrt(np.maximum(p / norm, 1e-18))


def flatten(x, start, limit_db=6.0):
    """Step 2, a held note: from `start` on its level is held where its loop's average is.
    Before `start` (the note's beginning) nothing is changed; the change comes in over
    150 ms. Never more than 6 dB either way."""
    env = level_curve(x)
    ref = float(np.sqrt(np.mean(env[start:] ** 2)))
    lim = 10 ** (limit_db / 20.0)
    g = np.clip(ref / env, 1.0 / lim, lim)
    ramp = np.clip((np.arange(len(x)) - (start - int(0.15 * RATE))) / (0.15 * RATE), 0.0, 1.0)
    return x * (1.0 + (g - 1.0) * ramp)


def cut_held(x, held, flat=True):
    """Step 2 for a held note, as C1's samplezones.make did it, with the level evened first."""
    settle, loop_s, xf_s = held
    s, l, xf = int(settle * RATE), int(loop_s * RATE), int(xf_s * RATE)
    if flat:
        x = flatten(x, s)
    want = x[s - 1024:s]
    best, best_e = -2.0, s + l
    for e in range(s + l - 441, s + l + 441, 7):
        have = x[e - 1024:e]
        c = float(np.dot(want, have) / (np.linalg.norm(want) * np.linalg.norm(have) + 1e-12))
        if c > best:
            best, best_e = c, e
    e = best_e
    t = np.linspace(0.0, 1.0, xf)
    if xf_s >= 0.2:      # many players: nothing lines up, the powers add
        a, b = np.cos(t * np.pi / 2), np.sin(t * np.pi / 2)
    else:                # one player: the waves line up, the amplitudes add
        a, b = 1 - t, t
    x = x[:e].copy()
    one, two = x[e - xf:e], x[s - xf:s]
    mixed = one * a + two * b
    if flat:
        # (C2.) The two stretches that are folded are the same note, and how far their waves
        # line up decides how loud the fold is: a section's hardly do, one bass's nearly do.
        # The fold is held to the level of what it joins whatever that likeness is.
        rho = float(np.dot(one, two) / (np.linalg.norm(one) * np.linalg.norm(two) + 1e-12))
        rho = min(1.0, max(-0.5, rho))
        mixed = mixed / np.sqrt(a * a + b * b + 2.0 * a * b * rho)
    x[e - xf:e] = mixed
    return x, (s, e)


def cut_struck(x, seconds, shut=None):
    """Step 2 for a struck note: its length, an earlier end for the bell, a fade."""
    x = x[:int(seconds * RATE)].copy()
    if shut:
        x *= np.exp(-np.arange(len(x)) / (shut * RATE))
    fade = int(0.25 * len(x))
    x[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade)) ** 2
    return x


def top_share(x, rate, above=5512.5):
    """What lies above `above` Hz, in dB under the whole: over the note, and in its first 40 ms."""
    def share(seg):
        spec = np.abs(np.fft.rfft(seg * np.hanning(len(seg)))) ** 2
        freqs = np.fft.rfftfreq(len(seg), 1 / rate)
        return 10 * np.log10(spec[freqs >= above].sum() / (spec.sum() + 1e-30) + 1e-30)
    return share(x), share(x[:int(0.04 * rate)])


def halve(x, loop):
    """Step 4: the note at 11,025 Hz. A loop is carried round its join first, so that the
    filter does not see an edge there; its points are made even before."""
    if loop is None:
        return signal.resample_poly(x, 1, 2), None
    s, e = loop
    assert s % 2 == 0 and e % 2 == 0
    pad = 256
    ext = np.concatenate([x, x[s:s + pad]])
    y = signal.resample_poly(ext, 1, 2)[:e // 2]
    return y, (s // 2, e // 2)


def measure_root(x, rate, loop, nominal_hz, family):
    """The pitch of the note as it is in the bank. A held or plucked note: YIN near the
    wanted pitch, the median over its loop (or its first 0.4 s). The bell: half the
    frequency of its partial an octave over the strike note. Drums: nothing to measure."""
    if family in ("drum", "handdrum"):
        return None
    if family == "bell":
        return sm.strike_f0(np.concatenate([np.zeros(64), x]), rate, nominal_hz)
    a, b = loop if loop else (int(0.03 * rate), min(len(x), int(0.40 * rate)))
    seg = x[a:b]
    frame = 2048 if nominal_hz * (22050 / rate) > 100 else 4096
    if rate == 11025:
        frame //= 2
    frame = max(frame, int(6 * rate / nominal_hz))
    found = []
    for at in range(0, len(seg) - frame, frame // 2):
        f, _ap = yin_f0(seg[at:at + frame], rate, nominal_hz / 1.06, nominal_hz * 1.06, thresh=0.3)
        if f > 0:
            found.append(f)
    return float(np.median(found)) if found else None


def wav_bytes(pcm: np.ndarray, rate: int) -> bytes:
    """A WAV file of one channel of 16-bit samples: the plain 44-byte header and the data."""
    data = pcm.astype("<i2").tobytes()
    return (b"RIFF" + struct.pack("<I", 36 + len(data)) + b"WAVE" + b"fmt " +
            struct.pack("<IHHIIHH", 16, 1, 1, rate, rate * 2, 2, 16) + b"data" + struct.pack("<I", len(data)) + data)


def sha(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def cut_all(uniform=True, flat=True, only=None):
    """Every note of the bank, in the order of NOTES (the choir's voices are drawn from one
    seeded generator: the order is part of the result)."""
    smp = Logged("zones")
    out = []
    for name, family, inst, midi, vel, held, ring, shut in NOTES:
        if only is not None and name not in only:
            # (The generator must still be drawn from for the notes that are left out.)
            if inst.startswith("choir"):
                source_note(smp, inst, midi, vel, held[0] + held[1] + held[2] + 1.0)
            continue
        if held is not None:
            x, files = source_note(smp, inst, midi, vel, held[0] + held[1] + held[2] + 1.0)
            x, loop = cut_held(x, held, flat)
        else:
            x, files = source_note(smp, inst, midi, vel, ring)
            x, loop = cut_struck(x, ring, shut), None
        x = x / np.max(np.abs(x)) * PEAK
        whole, attack = top_share(x, RATE)
        rate = RATE
        if not uniform and whole < HALF_RATE_DB and attack < HALF_RATE_DB:
            if loop is not None and (loop[0] % 2 or loop[1] % 2):
                loop = (loop[0] - loop[0] % 2, loop[1] - loop[1] % 2)
                x = x[:loop[1]]
            x, loop = halve(x, loop)
            x = x / np.max(np.abs(x)) * PEAK
            rate = RATE // 2
        pcm = np.round(x * 32767.0).astype(np.int16)
        root = measure_root(pcm.astype(np.float64) / 32768.0, rate, loop, midi_to_hz(midi), family)
        out.append(dict(name=name, family=family, inst=inst, midi=midi, vel=vel, rate=rate, pcm=pcm,
                        loop=loop, root_hz=root, top=(whole, attack), files=files, float=x))
    return out


def root_number(n) -> float:
    """A note's root as a MIDI number with cents (60.05 is middle C, 5 cents sharp)."""
    hz = n["root_hz"] or midi_to_hz(n["midi"])
    return round(69.0 + 12.0 * np.log2(hz / 440.0), 2)


def levels():
    """Each instrument's level in the bank, in half dB: the balance (levels_c.json, found by
    calibrate.py) and the one gain that puts the valley at -20 LUFS (its `_bus`), together."""
    path = os.path.join(HERE, "levels_c.json")
    have = json.load(open(path)) if os.path.exists(path) else {}
    bus = have.get("_bus", 0.0)
    return {inst: round((have.get(inst, 0.0) + bus) * 2) / 2 for inst in PLAY}


def gmb(notes, lv) -> bytes:
    """music.gmb (PLAYER-SPEC.md 4)."""
    out = bytearray(b"GMB1")
    out += bytes([len(PLAY), len(notes)])
    for inst, _lo, _hi, _gm, _ring in sc.INSTRUMENTS:
        p = PLAY[inst]
        out += struct.pack("<BBHBb", FAMILIES.index(p["family"]), KINDS.index(p["kind"]),
                           int(round(p["release"] * 1000)), int(round(p["lead"] * 1000)), int(round(lv[inst] * 2)))
    for n in notes:
        a, b = n["loop"] if n["loop"] else (0, 0)
        out += struct.pack("<BBHHIII", FAMILIES.index(n["family"]), n["midi"], n["rate"],
                           int(round(root_number(n) * 100)), len(n["pcm"]), a, b)
    for n in notes:
        out += n["pcm"].astype("<i2").tobytes()
    return bytes(out)


def toml(notes, lv, blob: bytes) -> str:
    lines = ["# The note bank of the first set (gamengine, package C2, 2026-12-24).",
             "# Written by tools/bank.py from the fetched libraries: never edited by hand.",
             "",
             'form = "one channel, signed 16-bit little-endian PCM, %s"' % (
                 "22,050 Hz" if all(n["rate"] == RATE for n in notes) else "each note at its own rate"),
             f"notes = {len(notes)}",
             f"samples = {sum(len(n['pcm']) for n in notes)}",
             f"bytes = {sum(len(n['pcm']) for n in notes) * 2}          # the samples alone",
             f'gmb_bytes = {len(blob)}',
             f'gmb_sha256 = "{sha(blob)}"',
             ""]
    for inst, _lo, _hi, _gm, _ring in sc.INSTRUMENTS:
        p = PLAY[inst]
        lines += ["[[instrument]]", f'name = "{inst}"', f"number = {sc.INSTRUMENT_ID[inst]}",
                  f'family = "{p["family"]}"', f'kind = "{p["kind"]}"',
                  f"release_ms = {int(round(p['release'] * 1000))}", f"lead_ms = {int(round(p['lead'] * 1000))}",
                  f"level_db = {lv[inst]:.1f}", ""]
    for n in notes:
        a, b = n["loop"] if n["loop"] else (0, 0)
        data = wav_bytes(n["pcm"], n["rate"])
        lines += ["[[note]]", f'name = "{n["name"]}"', f'file = "{n["name"]}.wav"', f'family = "{n["family"]}"',
                  f"nominal = {n['midi']}                # the note it stands for: the nearest of a family is taken",
                  f"root = {root_number(n):.2f}               # its pitch as measured, a MIDI number with cents",
                  f"rate = {n['rate']}", f"samples = {len(n['pcm'])}", f"loop = [{a}, {b}]",
                  f"bytes = {len(n['pcm']) * 2}", f'sha256 = "{sha(data)}"',
                  "sources = [" + ", ".join('"' + os.path.relpath(f, sm.INST) + '"' for f in n["files"]) + "]", ""]
    return "\n".join(lines)


def sources(notes) -> str:
    files = sorted({f for n in notes for f in n["files"]})
    extra = [sm.CHOIR_TABLE]
    lines = [f"{sha(open(f, 'rb').read())}  {os.path.relpath(f, sm.INST)}" for f in files]
    lines += [f"{sha(open(f, 'rb').read())}  ../analysis/{os.path.basename(f)}" for f in extra]
    return "\n".join(lines) + "\n"


def build(out, uniform):
    os.makedirs(out, exist_ok=True)
    notes = cut_all(uniform)
    lv = levels()
    blob = gmb(notes, lv)
    for n in notes:
        open(os.path.join(out, n["name"] + ".wav"), "wb").write(wav_bytes(n["pcm"], n["rate"]))
    open(os.path.join(out, "music.gmb"), "wb").write(blob)
    open(os.path.join(out, "bank.toml"), "w").write(toml(notes, lv, blob))
    open(os.path.join(out, "SOURCES.sha256"), "w").write(sources(notes))
    total = sum(len(n["pcm"]) for n in notes)
    for n in notes:
        print(f"{n['name']:15s} {n['rate']:6d} Hz {len(n['pcm']):6d} samples {len(n['pcm']) / n['rate']:5.2f} s "
              f"{len(n['pcm']) * 2:7d} bytes  above 5.5 kHz {n['top'][0]:6.1f} dB (first 40 ms {n['top'][1]:6.1f})")
    print(f"{len(notes)} notes, {total:,} samples, {total * 2:,} bytes of samples; music.gmb {len(blob):,} bytes, "
          f"sha256 {sha(blob)}")
    return notes


def read_bank(out=OUT):
    """The bank as it is on disk: what seqmodel plays. [(name, family, nominal midi, root Hz,
    rate, float samples, loop or None)]"""
    blob = open(os.path.join(out, "music.gmb"), "rb").read()
    assert blob[:4] == b"GMB1"
    ni, nn = blob[4], blob[5]
    pos = 6
    insts = []
    for i in range(ni):
        fam, kind, rel, lead, lev = struct.unpack_from("<BBHBb", blob, pos)
        pos += 6
        insts.append(dict(name=sc.INSTRUMENTS[i][0], family=FAMILIES[fam], kind=KINDS[kind], release=rel / 1000.0,
                          lead=lead / 1000.0, level=lev / 2.0))
    rows = []
    for _ in range(nn):
        fam, midi, rate, root, count, a, b = struct.unpack_from("<BBHHIII", blob, pos)
        pos += 18
        rows.append((FAMILIES[fam], midi, rate, root / 100.0, count, a, b))
    notes = []
    for fam, midi, rate, root, count, a, b in rows:
        pcm = np.frombuffer(blob, dtype="<i2", count=count, offset=pos)
        pos += 2 * count
        notes.append(dict(family=fam, midi=midi, rate=rate, root_hz=midi_to_hz(root), samples=pcm.astype(np.float32) / 32768.0,
                          loop=(a, b) if b else None))
    assert pos == len(blob)
    return insts, notes


def verify(out):
    bad = 0
    for line in open(os.path.join(out, "SOURCES.sha256")):
        want, rel = line.rstrip("\n").split("  ", 1)
        got = sha(open(os.path.join(sm.INST, rel), "rb").read())
        if got != want:
            print(f"CHANGED: {rel}")
            bad += 1
    print(f"the libraries: {sum(1 for _ in open(os.path.join(out, 'SOURCES.sha256')))} files, {bad} changed")
    uniform = not any(l.startswith("rate = 11025") for l in open(os.path.join(out, "bank.toml")))
    notes = cut_all(uniform)
    for n in notes:
        have = open(os.path.join(out, n["name"] + ".wav"), "rb").read()
        if have != wav_bytes(n["pcm"], n["rate"]):
            print(f"DIFFERS: {n['name']}.wav")
            bad += 1
    blob = gmb(notes, levels())
    same = open(os.path.join(out, "music.gmb"), "rb").read() == blob
    bad += 0 if same else 1
    print(f"a fresh cut: {len(notes)} notes, music.gmb {'the same bytes' if same else 'DIFFERS'} ({sha(blob)})")
    insts, read = read_bank(out)
    assert len(read) == len(notes) and all(np.array_equal(np.round(r["samples"] * 32768).astype(np.int16), n["pcm"])
                                           for r, n in zip(read, notes)), "music.gmb does not read back"
    print("music.gmb reads back as the notes that were written")
    return bad


def c1():
    """The first sixteen, cut as C1 cut them (no evening of the level, all at 22,050 Hz, not
    yet in 16 bits), against the arrays C1 left in its cache: the same samples?"""
    notes = cut_all(uniform=True, flat=False, only=[n[0] for n in NOTES[:16]])
    worst = 0.0
    for n in notes:
        name = n["name"]
        have = np.load(os.path.join(C1_CACHE, name + ".npy"))
        mine = n["float"].astype(np.float32)
        same = len(have) == len(mine) and np.array_equal(have, mine)
        diff = float(np.max(np.abs(have - mine))) if len(have) == len(mine) else float("nan")
        worst = max(worst, diff if diff == diff else 1.0)
        print(f"{name:15s} C1 {len(have):6d} samples, this cut {len(mine):6d}: {'the same samples' if same else 'largest difference %.2e' % diff}")
    print(f"largest difference over the sixteen: {worst:.2e} of full scale")


def pick(notes, family, midi):
    """The player's rule: the note of the family whose nominal root is nearest; of two
    equally near, the lower."""
    cands = [n for n in notes if n["family"] == family]
    return min(cands, key=lambda n: (abs(n["midi"] - midi), n["midi"]))


def usage(notes):
    """What the scores of the set ask of every note."""
    use = {n["name"]: dict(count=0, lo=None, hi=None, pieces={}) for n in notes}
    by = {(n["family"], n["midi"]): n["name"] for n in notes}
    plays = [("valley", "valley.score", "danger-6.score"), ("city", "city.score", "danger-8.score"),
             ("dungeon", "dungeon.score", "danger-8.score"), ("title", "title.score", None),
             ("unlock", "sting-unlock.score", None), ("trial", "sting-trial.score", None),
             ("death", "sting-death.score", None)]
    for piece, path, layer in plays:
        s = sc.load(os.path.join(SCORES, path), os.path.join(SCORES, layer) if layer else None)
        for n in s.notes:
            inst = s.tracks[n.track].instrument
            p = PLAY[inst]
            if p["kind"] == "asis":
                z, shift = [m for m in notes if m["family"] == p["family"]][0], 0
            elif p["kind"] == "tuned":
                z = [m for m in notes if m["family"] == p["family"]][0]
                shift = n.midi - 60
            else:
                z = pick(notes, p["family"], n.midi)
                shift = n.midi - z["midi"]
            u = use[z["name"]]
            u["count"] += 1
            u["lo"] = shift if u["lo"] is None else min(u["lo"], shift)
            u["hi"] = shift if u["hi"] is None else max(u["hi"], shift)
            u["pieces"][piece] = u["pieces"].get(piece, 0) + 1
    return use


def table(out):
    notes = cut_all(uniform=not any(l.startswith("rate = 11025") for l in open(os.path.join(out, "bank.toml"))))
    use = usage(notes)
    print("| Note | Instrument | Root, as measured | Rate | Samples | Seconds | Loop (samples) | Bytes | Level: peak, RMS | Played | Re-pitched | Notes of the set |")
    print("|---|---|---|---|---|---|---|---|---|---|---|---|")
    total = 0
    for n in notes:
        x = n["pcm"].astype(np.float64) / 32768.0
        root = root_number(n)
        hz = n["root_hz"]
        a, b = n["loop"] if n["loop"] else (0, 0)
        seg = x[a:b] if b else x
        rms = 20 * np.log10(np.sqrt(np.mean(seg ** 2)))
        u = use[n["name"]]
        total += len(x) * 2
        pieces = ", ".join(f"{k} {v}" for k, v in u["pieces"].items())
        root_text = f"{sc.note_name(n['midi'])} {100 * (root - n['midi']):+.0f} cents ({hz:.2f} Hz)" if hz else "none (a drum)"
        print(f"| `{n['name']}` | {n['family']} | {root_text} | {n['rate']:,} | {len(x):,} | {len(x) / n['rate']:.2f} | "
              f"{'%d to %d' % (a, b) if b else 'none'} | {len(x) * 2:,} | {20 * np.log10(np.abs(x).max()):.1f}, {rms:.1f} dB | "
              f"{u['count']} | {u['lo']:+d} to {u['hi']:+d} | {pieces} |")
    print(f"| all {len(notes)} | | | | {sum(len(n['pcm']) for n in notes):,} | | | {total:,} | | | | |")


def main(argv):
    out = argv[argv.index("--out") + 1] if "--out" in argv else OUT
    cmd = argv[1] if len(argv) > 1 else ""
    if cmd == "build":
        build(out, "--mixed" not in argv)
    elif cmd == "verify":
        return 1 if verify(out) else 0
    elif cmd == "table":
        table(out)
    elif cmd == "c1":
        c1()
    else:
        print(__doc__)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
