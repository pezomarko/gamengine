"""Way (a): the score played by recorded instruments, outside the game.

    python -I sampler.py SCORE OUTDIR [--layers base,holy] [--name NAME] [--with LAYER.score] [--once]
                         [--balance OFFSETS.json]

`--with` lays a layer piece (the danger round) over the piece first. Without `--once` the
loop is rendered, round (below); with it the piece is rendered once through as the player
plays it: what comes before the loop, the loop, what comes after it, and what rings on
(the first beat is a quarter of a second into the file).

There is no fluidsynth on this machine, so this is a small sampler of its own: for every
note it takes the nearest recorded note of the instrument, turns it to the wanted pitch by
resampling (by the pitch it MEASURED in the recording, not by the file's name), shapes
its end, places it in the stereo picture and sends part of it to a reverb made here (an
impulse response built from decaying noise: nothing licensed). The choir is built from
the long tones of VocalSet with the WORLD vocoder, which moves a voice's pitch and leaves
its vowel where it was.

The piece is rendered round: what rings on past the last bar is laid over the first, so
the file's end meets its beginning as the second pass of the loop would.

Everything is seeded: the same score gives the same file.
"""

from __future__ import annotations

import json
import os
import re
import sys
import zlib
from fractions import Fraction

import numpy as np
import soundfile as sf
from scipy import signal

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import score as sc  # noqa: E402
from sampleinfo import midi_to_hz, yin_f0  # noqa: E402

SR = 44_100
PRE = 0.25      # seconds of silence before the first beat of a piece rendered once through
# The libraries, the analysis tables and the first study's arrays are kept outside the
# repository, in a cache named by GM_MUSIC_CACHE (by default ~/.cache/gamengine/music;
# docs/MUSIC.md 4.3 says what it holds).
CACHE = os.environ.get("GM_MUSIC_CACHE") or os.path.expanduser("~/.cache/gamengine/music")
INST = CACHE + "/instruments"
VSCO = INST + "/VSCO-2-CE"
VCSL = INST + "/VCSL"
VOCAL = INST + "/VocalSet/long_tones"
CHOIR_TABLE = CACHE + "/analysis/choir_zones.json"
ZONE_CACHE = CACHE + "/analysis/zones.json"

NOTE_RE = re.compile(r"_([A-G]#?)(-?\d)_")


def label_midi(name: str, octave_shift: int) -> int | None:
    m = NOTE_RE.search(name)
    if not m:
        return None
    return sc.parse_pitch(m.group(1) + m.group(2)) + 12 * octave_shift


def refine_f0(mono: np.ndarray, sr: int, expect_hz: float) -> float:
    """The pitch near where the label says it is: YIN's dip searched within a semitone
    of the expected lag, so that a strong second harmonic cannot win."""
    n = len(mono)
    frame = int(min(n // 2, max(4096, 8 * sr / expect_hz)))
    hop = sr // 100
    env = np.sqrt(np.convolve(mono ** 2, np.ones(hop) / hop, mode="same"))
    top = env.max()
    loud = np.nonzero(env > 0.25 * top)[0]
    a, b = int(loud[0]), int(loud[-1])
    found = []
    for start in np.linspace(a + 0.2 * (b - a), a + 0.6 * (b - a), 7).astype(int):
        seg = mono[start:start + frame]
        if len(seg) < frame:
            continue
        f, ap = yin_f0(seg, sr, expect_hz / 1.06, expect_hz * 1.06, thresh=0.3)
        if f > 0 and ap < 0.6:
            found.append(f)
    return float(np.median(found)) if found else expect_hz


def onset_seconds(mono: np.ndarray, sr: int, fraction: float = 0.1) -> float:
    hop = sr // 200
    frames = len(mono) // hop
    env = np.sqrt(np.mean(mono[:frames * hop].reshape(frames, hop) ** 2, axis=1) + 1e-20)
    loud = np.nonzero(env > env.max() * fraction)[0]
    return float(loud[0] * hop / sr) if len(loud) else 0.0


def strike_f0(mono: np.ndarray, sr: int, expect_hz: float) -> float:
    """A tubular bell's strike note: half the frequency of its partial an octave above
    (the strongest thing within a semitone of twice the named pitch, in its first second)."""
    on = int(onset_seconds(mono, sr) * sr)
    seg = mono[on + int(0.05 * sr):on + int(1.05 * sr)]
    nfft = 1 << 19
    spec = np.abs(np.fft.rfft(seg * np.hanning(len(seg)), nfft))
    freqs = np.fft.rfftfreq(nfft, 1 / sr)
    band = np.nonzero((freqs >= 2 * expect_hz / 1.06) & (freqs <= 2 * expect_hz * 1.06))[0]
    k = band[np.argmax(spec[band])]
    a, b, c = spec[k - 1], spec[k], spec[k + 1]
    shift = 0.5 * (a - c) / (a - 2 * b + c) if abs(a - 2 * b + c) > 1e-12 else 0.0
    return float((freqs[k] + shift * (freqs[1] - freqs[0])) / 2.0)


class Zone:
    def __init__(self, path, midi, f0, layer, onset):
        self.path, self.midi, self.f0, self.layer, self.onset = path, midi, f0, layer, onset
        self._data = None

    def data(self, hp_hz: float):
        if self._data is None:
            x, sr = sf.read(self.path, always_2d=True, dtype="float64")
            if x.shape[1] == 1:
                x = np.repeat(x, 2, axis=1)
            if hp_hz > 0:
                sos = signal.butter(2, hp_hz / (sr / 2), btype="high", output="sos")
                x = signal.sosfiltfilt(sos, x, axis=0)
            # The sections were recorded where they sit in an orchestra (the celli 8 dB to
            # the right). The score says where each line sits, so each recording is first
            # put in the middle: both sides to the same power.
            e = np.mean(x ** 2, axis=0) + 1e-20
            x = x * (np.sqrt(e.mean() / e))[None, :]
            self._data = (x, sr)
        return self._data


def discover(folder, pattern, octave_shift, layer_of):
    """Every sample of a folder whose name matches: its labelled note, its layer."""
    out = []
    for name in sorted(os.listdir(folder)):
        if not re.search(pattern, name):
            continue
        midi = label_midi(name, octave_shift)
        if midi is None:
            continue
        out.append((os.path.join(folder, name), midi, layer_of(name)))
    return out


def layer_by(tag_soft, tag_loud):
    return lambda name: "soft" if tag_soft in name else ("loud" if tag_loud in name else None)


# Each instrument: where its samples are, how they are named, how a note is shaped.
#   kind      sustain: held as long as the note, then released; pluck: rings out; hit: a drum
#   release   seconds of fade after the note's end
#   hp        a high-pass under the instrument's lowest note (room rumble in the recordings)
#   lead      seconds the sample starts before the beat (a slow bow speaks late)
#   keep      seconds of the recording kept before its own onset
#   send      share sent to the reverb
#   width     how much of the recording's own stereo width is kept
#   level     dB, set so that the instruments balance (measured: BALANCE in the notes)
LIBRARY = {
    "harp": dict(folder=VCSL + "/Chordophones/Composite Chordophones/Folk Harp", pattern=r"^EWHarp_Normal_",
                 shift=1, layers=layer_by("_v2_", "_v3_"), kind="pluck", release=0.0, hp=60.0,
                 lead=0.0, keep=0.004, send=0.26, width=0.7, level=0.0, ring=5.0),
    "flute": dict(folder=VSCO + "/Woodwinds/Flute/susvib", pattern=r"^LDFlute_susvib_.*_v1_1\.wav$",
                  shift=1, layers=lambda n: "soft", kind="sustain", release=0.14, hp=180.0,
                  lead=0.03, keep=0.03, send=0.34, width=0.5, level=0.0),
    "violins": dict(folder=VSCO + "/Strings/Violin Section/susVib", pattern=r"^VlnEns_susVib_",
                    shift=1, layers=layer_by("_v1", "_v2"), kind="sustain", release=0.5, hp=150.0,
                    lead=0.10, keep=0.12, send=0.38, width=0.8, level=0.0),
    "violas": dict(folder=VSCO + "/Strings/Viola Section/susvib", pattern=r"^ViolaEns_susvib_",
                   shift=1, layers=layer_by("_v1_", "_v2_"), kind="sustain", release=0.5, hp=100.0,
                   lead=0.10, keep=0.12, send=0.36, width=0.8, level=0.0),
    "celli": dict(folder=VSCO + "/Strings/Cello Section/susvib", pattern=r"^susvib_.*_1\.wav$",
                  shift=1, layers=layer_by("_v1_", "_v3_"), kind="sustain", release=0.5, hp=50.0,
                  lead=0.10, keep=0.12, send=0.30, width=0.8, level=0.0),
    "basses": dict(folder=VSCO + "/Strings/Solo Contrabass/SusVib", pattern=r"^BKCtbss_SusVib_",
                   shift=1, layers=layer_by("_v1_", "_v3_"), kind="sustain", release=0.5, hp=30.0,
                   lead=0.08, keep=0.06, send=0.20, width=0.5, level=0.0),
    "lowstrings": dict(folder=VSCO + "/Strings/Cello Section/susvib", pattern=r"^susvib_.*_v3_1\.wav$",
                       shift=1, layers=lambda n: "loud", kind="sustain", release=0.16, hp=50.0,
                       lead=0.02, keep=0.01, send=0.22, width=0.8, level=0.0),
    # Package C2 (the City). The reed: the oboe's louder take (its soft take lies 30 dB over
    # its own room noise, the loud one 45). One take a note: it is one player.
    "oboe": dict(folder=VSCO + "/Woodwinds/Oboe/Vib", pattern=r"^Oboe_Vib_.*_v3_Main\.wav$",
                 shift=1, layers=lambda n: "soft", kind="sustain", release=0.14, hp=200.0,
                 lead=0.03, keep=0.03, send=0.34, width=0.5, level=0.0),
    # The tower's bell: tubular bells, the softer strokes. Their names give the pitch that
    # is heard (the strike note), which no partial has: `f0="strike"` takes half of the
    # partial an octave above it (the fourth mode), measured.
    "bell": dict(folder=VCSL + "/Idiophones/Struck Idiophones/Tubular Bells 2", pattern=r"^TB_hit_.*_v2_\d\.wav$",
                 shift=0, layers=lambda n: "soft", kind="pluck", release=0.0, hp=100.0,
                 lead=0.0, keep=0.004, send=0.40, width=0.7, level=0.0, ring=6.0, f0="strike"),
    # The plucked ground: the harp's strings stopped when the note ends (`damp`: the
    # seconds the hand takes to stop the string).
    "lute": dict(folder=VCSL + "/Chordophones/Composite Chordophones/Folk Harp", pattern=r"^EWHarp_Normal_",
                 shift=1, layers=layer_by("_v2_", "_v3_"), kind="pluck", release=0.0, hp=60.0,
                 lead=0.0, keep=0.004, send=0.22, width=0.7, level=0.0, ring=5.0, damp=0.18),
}

DRUM = dict(folder=VCSL + "/Membranophones/Struck Membranophones/Bass Drum 2",
            hits=[(47, ["bassdrum_hit_pp1.wav", "bassdrum_hit_pp2.wav"]),
                  (69, ["bassdrum_hit_mp1.wav", "bassdrum_hit_mp2.wav"]),
                  (88, ["bassdrum_hit_mf1.wav", "bassdrum_hit_mf2.wav"]),
                  (127, ["bassdrum_hit_f.wav"])],
            decay=2.2, send=0.30, width=0.6, level=0.0, hp=25.0)

# The market's hand drum: the small frame drum, struck; two takes in turn. The score's
# pitch tunes it: C4 is the drum as recorded.
HANDDRUM = dict(folder=VCSL + "/Membranophones/Struck Membranophones/Frame Drum",
                files=["HDrumS_Hit_v3_rr1_Sum.wav", "HDrumS_Hit_v3_rr2_Sum.wav"],
                decay=0.9, send=0.24, width=0.6, level=0.0, hp=60.0)

CHOIR = dict(release=0.55, attack=0.28, send=0.50, level=0.0, voices=7, reach=7)

# The balance, in dB, found by measuring every group's loudness and setting it against
# the flute (VALLEY-THEME-NOTES.md, "The balance"). Filled in by --calibrate's output.
LEVELS_DB = {
    "harp": 0.0, "flute": 0.0, "violins": 0.0, "violas": 0.0, "celli": 0.0, "basses": 0.0,
    "choir_women": 0.0, "choir_men": 0.0, "lowstrings": 0.0, "drum": 0.0,
    "oboe": 0.0, "bell": 0.0, "lute": 0.0, "handdrum": 0.0,
}
_levels_file = os.path.join(os.path.dirname(os.path.abspath(__file__)), "levels_a.json")
if os.path.exists(_levels_file):
    LEVELS_DB.update(json.load(open(_levels_file)))


def load_zones() -> dict:
    """Every instrument's zones with measured pitch and onset (cached: it takes a while)."""
    if os.path.exists(ZONE_CACHE):
        table = json.load(open(ZONE_CACHE))
    else:
        table = {}
    out = {}
    changed = False
    for name, spec in LIBRARY.items():
        zones = []
        for path, midi, layer in discover(spec["folder"], spec["pattern"], spec["shift"], spec["layers"]):
            if layer is None:
                continue
            if path not in table:
                x, sr = sf.read(path, always_2d=True, dtype="float64")
                mono = x.mean(axis=1)
                f0 = (strike_f0 if spec.get("f0") == "strike" else refine_f0)(mono, sr, midi_to_hz(midi))
                table[path] = {"f0": f0, "onset": onset_seconds(mono, sr), "seconds": len(mono) / sr}
                changed = True
            zones.append(Zone(path, midi, table[path]["f0"], layer, table[path]["onset"]))
        out[name] = zones
    if changed:
        with open(ZONE_CACHE, "w") as f:
            json.dump(table, f, indent=1)
    return out


def resample_to(x: np.ndarray, ratio: float) -> np.ndarray:
    """Play `x` `ratio` times as fast (and so that much higher), by a polyphase filter."""
    frac = Fraction(1.0 / ratio).limit_denominator(640)
    return signal.resample_poly(x, frac.numerator, frac.denominator, axis=0)


def pan_gains(pan: float):
    a = (max(-1.0, min(1.0, pan)) + 1.0) * np.pi / 4
    return np.cos(a) * np.sqrt(2.0), np.sin(a) * np.sqrt(2.0)


def place(x: np.ndarray, pan: float, width: float) -> np.ndarray:
    mid = (x[:, 0] + x[:, 1]) * 0.5
    side = (x[:, 0] - x[:, 1]) * 0.5 * width
    gl, gr = pan_gains(pan)
    return np.stack([(mid + side) * gl, (mid - side) * gr], axis=1)


def vel_gain(vel: int) -> float:
    """A note's level from its velocity: 40 dB between 1 and 127, as a sampler does."""
    return (vel / 127.0) ** 2


class Sampler:
    def __init__(self, seed_text: str):
        self.zones = load_zones()
        self.rng = np.random.default_rng(zlib.crc32(seed_text.encode()))
        self.cache: dict = {}
        self.choir_table = json.load(open(CHOIR_TABLE)) if os.path.exists(CHOIR_TABLE) else []
        self.world_cache: dict = {}
        self.drum_turn = 0
        self.hand_turn = 0

    # ---- recorded instruments
    def _shifted(self, inst: str, zone: Zone, midi: int) -> np.ndarray:
        key = (zone.path, midi)
        if key not in self.cache:
            spec = LIBRARY[inst]
            x, sr = zone.data(spec["hp"])
            start = max(0, int((zone.onset - spec["keep"]) * sr))
            x = x[start:]
            ratio = midi_to_hz(midi) / zone.f0 * (sr / SR)
            self.cache[key] = resample_to(x, ratio)
        return self.cache[key]

    def _pick(self, inst: str, midi: int, layer: str) -> Zone:
        zones = [z for z in self.zones[inst] if z.layer == layer] or self.zones[inst]
        # The nearest; of two equally near, the higher one played down (darker, not thinner).
        return min(zones, key=lambda z: (abs(z.midi - midi), -z.midi))

    def note(self, inst: str, midi: int, vel: int, dur: float) -> tuple[np.ndarray, float]:
        """A note as stereo samples and the seconds it starts before its beat."""
        if inst == "drum":
            return self._drum(vel), 0.0
        if inst == "handdrum":
            return self._handdrum(midi, vel), 0.0
        if inst.startswith("choir"):
            return self._choir(inst, midi, vel, dur), CHOIR["attack"] * 0.5
        spec = LIBRARY[inst]
        have = {z.layer for z in self.zones[inst]}
        if "soft" in have and "loud" in have and spec["kind"] == "pluck":
            # One string, one recording: two takes of a plucked note laid over each other
            # beat against each other and hollow the note out (found by measurement).
            mix = [("soft" if vel < 80 else "loud", 1.0)]
        elif "soft" in have and "loud" in have:
            # A section is many players: its soft and loud takes are mixed by the level.
            w = float(np.clip((vel - 56) / 40.0, 0.0, 1.0))
            mix = [("soft", np.sqrt(1 - w)), ("loud", np.sqrt(w))]
        else:
            mix = [(next(iter(have)), 1.0)]
        out = None
        for layer, weight in mix:
            if weight <= 0.0:
                continue
            x = self._shifted(inst, self._pick(inst, midi, layer), midi)
            if spec["kind"] == "pluck" and "damp" in spec:
                # A stopped string: it rings for the note's length and is then damped.
                fade = int(spec["damp"] * SR)
                n = min(len(x), int(dur * SR) + fade)
                y = x[:n].copy()
                fade = min(fade, n)
                y[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade))[:, None] ** 2
            elif spec["kind"] == "pluck":
                n = min(len(x), int(spec["ring"] * SR))
                y = x[:n].copy()
                fade = int(0.4 * SR)
                if n > fade:
                    y[-fade:] *= np.cos(np.linspace(0, np.pi / 2, fade))[:, None] ** 2
            else:
                n = int((dur + spec["lead"] + spec["release"]) * SR)
                y = self._held(x, n)
                rel = int(spec["release"] * SR)
                y[-rel:] *= np.cos(np.linspace(0, np.pi / 2, rel))[:, None] ** 2
            edge = int(0.004 * SR)
            y[:edge] *= np.linspace(0, 1, edge)[:, None]
            out = y * weight if out is None else self._add(out, y * weight)
        return out * vel_gain(vel), spec["lead"]

    @staticmethod
    def _add(a, b):
        if len(a) < len(b):
            a, b = b, a
        a = a.copy()
        a[:len(b)] += b
        return a

    @staticmethod
    def _held(x: np.ndarray, n: int) -> np.ndarray:
        """`n` samples of a held note: the recording, and when it is too short its middle
        again and again, joined by equal-power crossfades."""
        if len(x) >= n + int(0.3 * SR):
            return x[:n].copy()
        a, b = int(0.35 * len(x)), int(0.85 * len(x))
        xf = min(int(0.3 * SR), (b - a) // 3)
        out = x[:b].copy()
        fade_in = np.sin(np.linspace(0, np.pi / 2, xf))[:, None]
        fade_out = np.cos(np.linspace(0, np.pi / 2, xf))[:, None]
        while len(out) < n:
            piece = x[a:b].copy()
            out[-xf:] = out[-xf:] * fade_out + piece[:xf] * fade_in
            out = np.concatenate([out, piece[xf:]])
        return out[:n].copy()

    # ---- the drum
    def _drum(self, vel: int) -> np.ndarray:
        for limit, files in DRUM["hits"]:
            if vel <= limit:
                break
        name = files[self.drum_turn % len(files)]
        self.drum_turn += 1
        key = ("drum", name)
        if key not in self.cache:
            x, sr = sf.read(os.path.join(DRUM["folder"], name), always_2d=True, dtype="float64")
            sos = signal.butter(2, DRUM["hp"] / (sr / 2), btype="high", output="sos")
            x = signal.sosfiltfilt(sos, x, axis=0)
            on = max(0, int((onset_seconds(x.mean(axis=1), sr, 0.05) - 0.003) * sr))
            x = x[on:on + int(DRUM["decay"] * sr)]
            if sr != SR:
                x = resample_to(x, sr / SR)
            # A big drum rings for ten seconds in its hall: this one is shut in two.
            n = len(x)
            x = x * np.exp(-np.arange(n) / (0.55 * SR))[:, None]
            x[-int(0.05 * SR):] *= np.linspace(1, 0, int(0.05 * SR))[:, None]
            x /= np.max(np.abs(x)) + 1e-12
            self.cache[key] = x
        # The recorded dynamics carry the timbre; the level is the velocity's.
        return self.cache[key] * vel_gain(vel)

    # ---- the hand drum
    def _handdrum(self, midi: int, vel: int) -> np.ndarray:
        name = HANDDRUM["files"][self.hand_turn % len(HANDDRUM["files"])]
        self.hand_turn += 1
        key = ("handdrum", name, midi)
        if key not in self.cache:
            x, sr = sf.read(os.path.join(HANDDRUM["folder"], name), always_2d=True, dtype="float64")
            sos = signal.butter(2, HANDDRUM["hp"] / (sr / 2), btype="high", output="sos")
            x = signal.sosfiltfilt(sos, x, axis=0)
            on = max(0, int((onset_seconds(x.mean(axis=1), sr, 0.05) - 0.003) * sr))
            x = x[on:on + int(HANDDRUM["decay"] * sr)]
            x = resample_to(x, 2.0 ** ((midi - 60) / 12.0) * (sr / SR))
            x[-int(0.05 * SR):] *= np.linspace(1, 0, int(0.05 * SR))[:, None]
            # Every pitch of the one drum to the same peak: a higher stroke is not a louder one.
            x /= np.max(np.abs(x)) + 1e-12
            self.cache[key] = x
        return self.cache[key] * vel_gain(vel)

    # ---- the choir
    def _world(self, row: dict):
        """A held note of one singer as WORLD's parameters (pitch, spectrum, breath)."""
        import pyworld
        key = (row["file"], row["start"])
        if key not in self.world_cache:
            x, sr = sf.read(os.path.join(VOCAL, row["file"]), always_2d=True, dtype="float64")
            x = np.ascontiguousarray(x.mean(axis=1)[row["start"]:row["end"]])
            lo, hi = (90.0, 420.0) if row["sex"] == "m" and row["singer"] != "m9" else (200.0, 800.0)
            f0, t = pyworld.harvest(x, sr, f0_floor=lo, f0_ceil=hi, frame_period=5.0)
            sp = pyworld.cheaptrick(x, f0, t, sr)
            ap = pyworld.d4c(x, f0, t, sr)
            voiced = f0 > 0
            if voiced.sum() < 40:
                self.world_cache[key] = None
            else:
                med = float(np.median(f0[voiced]))
                # Unvoiced gaps inside a held note are slips of the tracker: bridged.
                f0 = np.where(voiced, f0, med)
                # Only frames near the note's own pitch (an octave slip is thrown out).
                ok = np.abs(1200 * np.log2(f0 / med)) < 150
                f0 = np.where(ok, f0, med)
                self.world_cache[key] = (f0, sp, ap, sr, med)
        return self.world_cache[key]

    def _choir(self, inst: str, midi: int, vel: int, dur: float) -> np.ndarray:
        import pyworld
        women = inst == "choir_women"
        target = midi_to_hz(midi)
        rows = [r for r in self.choir_table
                if r["technique"] == "straight" and r["vowel"] in ("o", "u")
                and r["wobble_cents"] <= 30.0 and r["seconds"] >= 1.0
                and ((r["sex"] == "f" or r["singer"] == "m9") == women)
                and abs(12 * np.log2(r["f0"] / target)) <= CHOIR["reach"]]
        # The nearest notes first, one take a singer and vowel, a fixed number of voices.
        rows.sort(key=lambda r: (round(abs(12 * np.log2(r["f0"] / target))), r["singer"], r["vowel"]))
        chosen, seen = [], set()
        for r in rows:
            k = (r["singer"], r["vowel"])
            if k in seen:
                continue
            seen.add(k)
            chosen.append(r)
            if len(chosen) == CHOIR["voices"]:
                break
        n = int((dur + CHOIR["attack"] * 0.5 + CHOIR["release"]) * SR)
        out = np.zeros((n, 2))
        made = 0
        for i, r in enumerate(chosen):
            w = self._world(r)
            if w is None:
                continue
            f0, sp, ap, sr, med = w
            frames = int(np.ceil(n / SR / 0.005)) + 2
            # The held note's frames there and back, as many times as the length asks.
            span = len(f0)
            start = int(self.rng.integers(0, span))
            idx = (start + np.arange(frames)) % (2 * span - 2)
            idx = np.where(idx >= span, 2 * span - 2 - idx, idx)
            detune = 2.0 ** (self.rng.normal(0.0, 4.0) / 1200.0)
            y = pyworld.synthesize(np.ascontiguousarray(f0[idx] * (target / med) * detune),
                                   np.ascontiguousarray(sp[idx]), np.ascontiguousarray(ap[idx]), sr, 5.0)
            if sr != SR:
                y = resample_to(y, sr / SR)
            y = y[:n]
            if len(y) < n:
                y = np.pad(y, (0, n - len(y)))
            y = y / (np.sqrt(np.mean(y ** 2)) + 1e-9)
            # Each singer comes in and goes out a little by themselves.
            att = int((CHOIR["attack"] + self.rng.uniform(-0.08, 0.10)) * SR)
            rel = int((CHOIR["release"] + self.rng.uniform(-0.12, 0.0)) * SR)
            late = int(self.rng.uniform(0.0, 0.05) * SR)
            env = np.ones(n)
            env[:late] = 0.0
            env[late:late + att] = np.sin(np.linspace(0, np.pi / 2, att)) ** 2
            env[n - rel:] = np.cos(np.linspace(0, np.pi / 2, rel)) ** 2
            y = y * env
            where = -0.7 + 1.4 * ((i * 0.618034) % 1.0)      # spread across the stage
            gl, gr = pan_gains(where)
            out[:, 0] += y * gl
            out[:, 1] += y * gr
            made += 1
        if made:
            out /= np.sqrt(made)
        return out * 0.05 * vel_gain(vel)


def make_reverb(seed: int = 7, seconds: float = 3.2) -> np.ndarray:
    """A hall as an impulse response, made here: a few early reflections and a tail of
    noise that dies sooner the higher it is (2.3 s at 250 Hz, 1.9 at 1 kHz, 0.9 at 6 kHz).
    Two channels with different noise, so that the tail is wide."""
    rng = np.random.default_rng(seed)
    n = int(seconds * SR)
    t = np.arange(n) / SR
    bands = [(90, 180, 2.1), (180, 355, 2.3), (355, 710, 2.2), (710, 1400, 1.9), (1400, 2800, 1.6),
             (2800, 5600, 1.15), (5600, 11000, 0.75), (11000, 20000, 0.45)]
    ir = np.zeros((n, 2))
    for ch in range(2):
        noise = rng.standard_normal(n)
        spec = np.fft.rfft(noise)
        freqs = np.fft.rfftfreq(n, 1 / SR)
        for lo, hi, t60 in bands:
            mask = (freqs >= lo) & (freqs < hi)
            band = np.fft.irfft(np.where(mask, spec, 0), n)
            # Darker as well as shorter towards the top: a hall, not a tiled room.
            tilt = (1000.0 / np.sqrt(lo * hi)) ** 0.35
            ir[:, ch] += band * np.exp(-6.9078 * t / t60) * tilt
        # The tail swells in over 60 ms instead of starting at full.
        swell = int(0.06 * SR)
        ir[:swell, ch] *= np.linspace(0, 1, swell) ** 2
        # Early reflections: a handful of single echoes in the first 90 ms.
        for k in range(9):
            at = int(rng.uniform(0.012, 0.090) * SR)
            ir[at, ch] += rng.choice([-1.0, 1.0]) * 0.9 * np.exp(-at / SR / 0.05) * 6.0
    pre = int(0.022 * SR)
    ir = np.concatenate([np.zeros((pre, 2)), ir])[:n]
    ir /= np.sqrt(np.sum(ir ** 2, axis=0, keepdims=True))
    return ir


def render(s: sc.Score, layers: list, stems: bool = False, once: bool = False):
    """The piece as stereo samples, one loop long, rendered round. With `stems`, also a
    dict of each instrument group's share. With `once`, the whole piece from its first
    tick to its last and what rings after it, not round: `PRE` seconds of silence, then
    the piece."""
    smp = Sampler(s.piece)
    a_tick, b_tick = s.loop_ticks
    if once:
        t0, t1 = 0.0, s.seconds_at(s.length_ticks)
        playing = s.notes
        lead = int(PRE * SR)
    else:
        t0, t1 = s.seconds_at(a_tick), s.seconds_at(b_tick)
        # (What lies before the loop or after it is not part of the loop: C2.)
        playing = [n for n in s.notes if a_tick <= n.start < b_tick]
        lead = int(0.5 * SR)
    loop_n = int(round((t1 - t0) * SR))
    tail = int(9.0 * SR)
    total = lead + loop_n + tail
    groups: dict = {}
    sends: dict = {}
    human = {"harp": 0.007, "flute": 0.006, "violins": 0.012, "violas": 0.012, "celli": 0.012,
             "basses": 0.010, "lowstrings": 0.006, "drum": 0.004,
             "oboe": 0.006, "lute": 0.007, "bell": 0.004, "handdrum": 0.005}
    for n in playing:
        tr = s.tracks[n.track]
        if tr.layer not in layers:
            continue
        inst = tr.instrument
        start = s.seconds_at(n.start) - t0
        dur = s.seconds_at(n.start + n.dur) - s.seconds_at(n.start)
        vel = int(np.clip(n.vel + smp.rng.normal(0, 3.0), 1, 127))
        y, early = smp.note(inst, n.midi, vel, dur)
        jitter = float(np.clip(smp.rng.normal(0, human.get(inst, 0.0)), -0.02, 0.02))
        at = lead + int(round((start - early + jitter) * SR))
        spec = LIBRARY.get(inst) or (DRUM if inst == "drum" else HANDDRUM if inst == "handdrum" else None)
        width = spec["width"] if spec else 1.0
        send = spec["send"] if spec else CHOIR["send"]
        gain = 10 ** ((tr.gain_db + LEVELS_DB[inst]) / 20.0)
        y = place(y, tr.pan, width) * gain
        g = groups.setdefault(inst, np.zeros((total, 2)))
        w = sends.setdefault(inst, np.zeros((total, 2)))
        if at < 0:
            y = y[-at:]
            at = 0
        end = min(total, at + len(y))
        g[at:end] += y[:end - at]
        w[at:end] += y[:end - at] * send
    ir = make_reverb()
    out_groups = {}
    for inst in groups:
        wet = np.stack([signal.fftconvolve(sends[inst][:, c], ir[:, c])[:total] for c in range(2)], axis=1)
        # A little of each side's reverb on the other: a wide but joined room.
        wet = wet * 0.85 + wet[:, ::-1] * 0.15
        full = groups[inst] + wet
        if once:
            out_groups[inst] = full
            continue
        # Round: what is before the loop's start and after its end is laid inside it.
        loop = full[lead:lead + loop_n].copy()
        loop[:tail] += full[lead + loop_n:lead + loop_n + tail][:loop_n]
        loop[loop_n - lead:] += full[:lead]
        out_groups[inst] = loop
    mix = sum(out_groups.values())
    return (mix, out_groups) if stems else (mix, None)


def write_wav(path: str, x: np.ndarray, rate: int = SR):
    sf.write(path, x, rate, subtype="PCM_16")


def main(argv):
    path, outdir = argv[1], argv[2]
    layers = (argv[argv.index("--layers") + 1] if "--layers" in argv else "base").split(",")
    name = argv[argv.index("--name") + 1] if "--name" in argv else None
    s = sc.load(path, argv[argv.index("--with") + 1] if "--with" in argv else None)
    if "--balance" in argv:
        # (C2) This piece's offsets on the set's levels: calibrate.py --like.
        offsets = argv[argv.index("--balance") + 1]
        if os.path.exists(offsets):
            for inst, db in json.load(open(offsets)).items():
                LEVELS_DB[inst] = LEVELS_DB.get(inst, 0.0) + db
    mix, groups = render(s, layers, stems=True, once="--once" in argv)
    name = name or f"{s.piece}-a-{'+'.join(layers)}"
    os.makedirs(outdir, exist_ok=True)
    np.save(os.path.join(outdir, name + ".mix.npy"), mix.astype(np.float32))
    for inst, g in groups.items():
        np.save(os.path.join(outdir, f"{name}.stem.{inst}.npy"), g.astype(np.float32))
    peak = float(np.max(np.abs(mix)))
    print(f"{name}: {len(mix) / SR:.3f} s, peak {20 * np.log10(peak + 1e-12):.1f} dBFS (before the master gain), "
          f"groups: {', '.join(sorted(groups))}")


if __name__ == "__main__":
    main(sys.argv)
