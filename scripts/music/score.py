"""The score: one plain text file per piece, and everything that is made from it.

    python -I score.py check  PIECE.score            # parse, lint, print the facts
    python -I score.py midi   PIECE.score OUT.mid    # a Standard MIDI File (format 1)
    python -I score.py stream PIECE.score OUT.gms    # the note stream a sequencer plays
    python -I score.py dump   PIECE.gms              # read a stream back (the round trip)
    python -I score.py events PIECE.gms [RATE]       # every event with its time in samples
    python -I score.py play   PIECE.gms [RATE]       # what a player does with it, one sitting: the test vector

The format is described in SCORE-FORMAT.md beside the scores. In short:

    piece valley            centre D           mode dorian
    metre 6/8               unit 1/8           tempo 144      (units a minute)
    loop 1 36               (first and last bar of what repeats)
    plays 2                 rest 24            (times through, then bars of rest: PLAYER-SPEC.md 7)
    kind piece|layer|sting  danger D2 A2 C2    gain -1.5      (C2: PLAYER-SPEC.md 2)
    track NAME INSTRUMENT LAYER [gain DB] [pan -1..1]
    == SECTION FIRSTBAR
    NAME | D3 A3 D4 F4 D4 A3 | % | [D3 A3]:6 | mp F5:3 A5:2 G5:1 | r:6 |

A note is PITCH[:UNITS][~][.][+|-]; PITCH is scientific (C4 is middle C), UNITS may be a
fraction (1/2), `~` ties it to the next note of the same pitch, `.` plays half its length,
`+`/`-` one notch louder or softer. `[..]` is a chord, `r` a rest, `%` the bar before,
`pp p mp mf f ff` a level that holds until the next.
"""

from __future__ import annotations

import os
import re
import struct
import sys
from dataclasses import dataclass, field
from fractions import Fraction

TICKS_PER_UNIT = 48

MODES = {
    "ionian": [0, 2, 4, 5, 7, 9, 11],
    "dorian": [0, 2, 3, 5, 7, 9, 10],
    "phrygian": [0, 1, 3, 5, 7, 8, 10],
    "lydian": [0, 2, 4, 6, 7, 9, 11],
    "mixolydian": [0, 2, 4, 5, 7, 9, 10],
    "aeolian": [0, 2, 3, 5, 7, 8, 10],
}
PITCH_CLASS = {"C": 0, "D": 2, "E": 4, "F": 5, "G": 7, "A": 9, "B": 11}
NAMES = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
LEVELS = {"ppp": 28, "pp": 40, "p": 52, "mp": 64, "mf": 76, "f": 90, "ff": 104}
NOTCH = 8
LAYERS = ["base", "danger", "holy"]
KINDS = ["piece", "layer", "sting"]

# The instruments a score may name, in the order the stream numbers them, with the
# range each may be written in (sounding pitch, MIDI numbers) and a General MIDI
# program for the .mid file.
INSTRUMENTS = [
    # name,        lowest, highest, GM program (0-based), plucked or struck (rings)
    ("harp",        34, 96, 46, True),
    ("flute",       60, 96, 73, False),
    ("violins",     55, 96, 48, False),
    ("violas",      48, 84, 48, False),
    ("celli",       36, 76, 48, False),
    ("basses",      28, 60, 43, False),
    ("choir_women", 55, 81, 52, False),
    ("choir_men",   43, 69, 52, False),
    ("lowstrings",  28, 60, 45, True),
    ("drum",        35, 50, 47, True),
    # Package C2 (the City): appended, so that the numbers above stay what they were.
    ("oboe",        58, 91, 68, False),
    ("bell",        48, 79, 14, True),
    ("lute",        34, 96, 24, True),    # the harp's strings, stopped at the note's end
    ("handdrum",    48, 72, 116, True),   # the pitch tunes the one drum; C4 is as recorded
]
INSTRUMENT_ID = {name: i for i, (name, *_rest) in enumerate(INSTRUMENTS)}


def note_name(midi: int) -> str:
    return f"{NAMES[midi % 12]}{midi // 12 - 1}"


def parse_pitch(tok: str) -> int:
    m = re.fullmatch(r"([A-G])([#b]?)(-?\d)", tok)
    if not m:
        raise ValueError(f"not a pitch: {tok!r}")
    pc = PITCH_CLASS[m.group(1)] + {"#": 1, "b": -1, "": 0}[m.group(2)]
    return 12 * (int(m.group(3)) + 1) + pc


@dataclass
class Track:
    name: str
    instrument: str
    layer: str
    gain_db: float = 0.0
    pan: float = 0.0
    # The gain of the stream the track came from (the piece's own, or the layer's when a
    # layer was laid over a piece): set by `load`, applied by the player to every note of
    # the track (PLAYER-SPEC.md 5).
    stream_gain: float = 0.0


@dataclass
class Note:
    track: int
    start: int      # ticks from the beginning of bar 1
    dur: int        # ticks, as it sounds (a `.` has halved it)
    midi: int
    vel: int
    bar: int = 0    # for messages


@dataclass
class Score:
    piece: str = ""
    centre: str = "C"
    mode: str = "ionian"
    metre: tuple = (4, 4)
    unit: Fraction = Fraction(1, 8)
    tempo: float = 120.0                     # units a minute, at the start
    tempo_changes: list = field(default_factory=list)   # (tick, units a minute)
    loop: tuple | None = None                # (first bar, last bar), 1-based, inclusive
    kind: str = "piece"                      # piece (loops, rests), layer (rides a piece's clock), sting (once)
    danger: tuple | None = None              # MIDI numbers: centre, fifth, the note under the centre
    gain_db: float = 0.0                     # the piece's own level against the set's
    plays: int = 0                           # a piece: times through its loop before it comes to rest
    rest_bars: int = 0                       # a piece: bars of rest (at the tempo it starts with)
    tracks: list = field(default_factory=list)
    notes: list = field(default_factory=list)
    sections: list = field(default_factory=list)        # (name, first bar)
    bars: int = 0
    warnings: list = field(default_factory=list)

    # ---- derived
    @property
    def bar_units(self) -> Fraction:
        return Fraction(self.metre[0], self.metre[1]) / self.unit

    @property
    def bar_ticks(self) -> int:
        t = self.bar_units * TICKS_PER_UNIT
        assert t.denominator == 1
        return int(t)

    @property
    def length_ticks(self) -> int:
        return self.bars * self.bar_ticks

    @property
    def loop_ticks(self) -> tuple:
        if self.loop is None:
            return (0, self.length_ticks)
        return ((self.loop[0] - 1) * self.bar_ticks, self.loop[1] * self.bar_ticks)

    def tempo_map(self):
        """[(tick, units a minute)] from tick 0, in order."""
        return [(0, self.tempo)] + sorted(self.tempo_changes)

    def seconds_at(self, tick: float) -> float:
        """The time of a tick, through the tempo map."""
        t = 0.0
        tm = self.tempo_map()
        for i, (at, upm) in enumerate(tm):
            nxt = tm[i + 1][0] if i + 1 < len(tm) else float("inf")
            if tick <= at:
                break
            span = min(tick, nxt) - at
            t += span / TICKS_PER_UNIT * 60.0 / upm
        return t

    def scale(self) -> set:
        root = parse_pitch(self.centre + "4") % 12
        return {(root + s) % 12 for s in MODES[self.mode]}


class ScoreError(Exception):
    pass


def _strip_comment(line: str) -> str:
    i = line.find("#")
    # A sharp sign follows a letter A-G directly; a comment's `#` does not.
    while i > 0 and line[i - 1] in "ABCDEFG":
        i = line.find("#", i + 1)
    return line if i < 0 else line[:i]


def parse(text: str) -> Score:
    s = Score()
    track_index: dict[str, int] = {}
    # Per track: the bars written so far in the current section, the level, the tie.
    section_first = None
    section_name = None
    section_bars: dict[int, list] = {}
    level: dict[int, int] = {}
    prev_bar_tokens: dict[int, list] = {}
    all_bars: dict[int, dict[int, list]] = {}   # track -> bar number -> tokens
    pending_tempo: list = []

    def close_section():
        nonlocal section_first, section_bars
        if section_first is None:
            return
        counts = {len(b) for b in section_bars.values() if b}
        if len(counts) > 1:
            detail = ", ".join(f"{s.tracks[t].name} {len(b)}" for t, b in section_bars.items())
            raise ScoreError(f"section {section_name!r}: the tracks do not have the same number of bars ({detail})")
        n = counts.pop() if counts else 0
        for t, bars in section_bars.items():
            for i, toks in enumerate(bars):
                all_bars.setdefault(t, {})[section_first + i] = toks
        s.bars = max(s.bars, section_first + n - 1)
        section_first = None
        section_bars = {}

    for lineno, raw in enumerate(text.splitlines(), 1):
        line = _strip_comment(raw).strip()
        if not line:
            continue
        words = line.split()
        key = words[0]
        try:
            if key == "piece":
                s.piece = words[1]
            elif key == "centre":
                s.centre = words[1]
            elif key == "mode":
                if words[1] not in MODES:
                    raise ScoreError(f"unknown mode {words[1]!r}")
                s.mode = words[1]
            elif key == "metre":
                a, b = words[1].split("/")
                s.metre = (int(a), int(b))
            elif key == "unit":
                s.unit = Fraction(words[1])
            elif key == "tempo":
                s.tempo = float(words[1])
            elif key == "loop":
                s.loop = (int(words[1]), int(words[2]))
            elif key == "kind":
                if words[1] not in KINDS:
                    raise ScoreError(f"unknown kind {words[1]!r}")
                s.kind = words[1]
            elif key == "danger":
                s.danger = tuple(parse_pitch(w) for w in words[1:4])
                if len(s.danger) != 3:
                    raise ScoreError("expected: danger CENTRE FIFTH UNDER")
            elif key == "gain":
                s.gain_db = float(words[1])
            elif key == "plays":
                s.plays = int(words[1])
            elif key == "rest":
                s.rest_bars = int(words[1])
            elif key == "at":
                # at BAR.UNIT tempo N   (UNIT counts from 1)
                m = re.fullmatch(r"(\d+)(?:\.(\d+(?:/\d+)?))?", words[1])
                if not m or words[2] != "tempo":
                    raise ScoreError("expected: at BAR[.UNIT] tempo N")
                pending_tempo.append((int(m.group(1)), Fraction(m.group(2) or "1"), float(words[3])))
            elif key == "track":
                name, instrument, layer = words[1], words[2], words[3]
                if instrument not in INSTRUMENT_ID:
                    raise ScoreError(f"unknown instrument {instrument!r}")
                if layer not in LAYERS:
                    raise ScoreError(f"unknown layer {layer!r}")
                t = Track(name, instrument, layer)
                rest = words[4:]
                for k, v in zip(rest[0::2], rest[1::2]):
                    if k == "gain":
                        t.gain_db = float(v)
                    elif k == "pan":
                        t.pan = float(v)
                    else:
                        raise ScoreError(f"unknown track setting {k!r}")
                track_index[name] = len(s.tracks)
                level[len(s.tracks)] = LEVELS["mf"]
                s.tracks.append(t)
            elif key == "==":
                close_section()
                section_name, section_first = words[1], int(words[2])
                if section_first != s.bars + 1:
                    raise ScoreError(f"section {section_name!r} says bar {section_first}, but {s.bars} bars came before it")
                s.sections.append((section_name, section_first))
            elif key in track_index:
                if section_first is None:
                    raise ScoreError("music before the first section")
                t = track_index[key]
                body = line[len(key):].strip()
                bars = [b.strip() for b in body.strip("|").split("|")]
                section_bars.setdefault(t, []).extend(b.split() for b in bars)
            else:
                raise ScoreError(f"unknown line: {key!r}")
        except (ScoreError, ValueError, IndexError) as e:
            raise ScoreError(f"line {lineno}: {e}") from None
    close_section()

    bar_ticks = s.bar_ticks
    for bar, unit, upm in pending_tempo:
        tick = (bar - 1) * bar_ticks + int((unit - 1) * TICKS_PER_UNIT)
        s.tempo_changes.append((tick, upm))

    scale = s.scale()
    for t in range(len(s.tracks)):
        tr = s.tracks[t]
        lo, hi = INSTRUMENTS[INSTRUMENT_ID[tr.instrument]][1:3]
        vel = LEVELS["mf"]
        ties: dict[int, Note] = {}      # pitch -> a note waiting for what it is tied to
        prev_tokens = None
        for bar in range(1, s.bars + 1):
            toks = all_bars.get(t, {}).get(bar)
            if toks is None:
                prev_tokens = None
                continue
            if toks == ["%"]:
                if prev_tokens is None:
                    raise ScoreError(f"{tr.name} bar {bar}: `%` with no bar before it")
                toks = prev_tokens
            # Chords: join `[A B C]:n` back into one token.
            joined, buf = [], None
            for tok in toks:
                if buf is not None:
                    buf.append(tok)
                    if "]" in tok:
                        joined.append(" ".join(buf))
                        buf = None
                elif tok.startswith("[") and "]" not in tok:
                    buf = [tok]
                else:
                    joined.append(tok)
            if buf is not None:
                raise ScoreError(f"{tr.name} bar {bar}: a chord is not closed")
            pos = Fraction(0)
            for tok in joined:
                if tok in LEVELS:
                    vel = LEVELS[tok]
                    continue
                m = re.fullmatch(r"(\[[^\]]+\]|r|[A-G][#b]?-?\d)(?::(\d+(?:/\d+)?))?(~?)(\.?)([+-]?)", tok)
                if not m:
                    raise ScoreError(f"{tr.name} bar {bar}: cannot read {tok!r}")
                what, units, tie, short, notch = m.groups()
                units = Fraction(units) if units else Fraction(1)
                ticks = units * TICKS_PER_UNIT
                if ticks.denominator != 1:
                    raise ScoreError(f"{tr.name} bar {bar}: {tok!r} is finer than a tick")
                ticks = int(ticks)
                start = (bar - 1) * bar_ticks + int(pos * TICKS_PER_UNIT)
                if what != "r":
                    pitches = [parse_pitch(p) for p in what.strip("[]").split()]
                    v = max(1, min(127, vel + {"+": NOTCH, "-": -NOTCH, "": 0}[notch]))
                    for p in pitches:
                        if p % 12 not in scale:
                            s.warnings.append(f"{tr.name} bar {bar}: {note_name(p)} is not in {s.centre} {s.mode}")
                        if not lo <= p <= hi:
                            s.warnings.append(f"{tr.name} bar {bar}: {note_name(p)} is outside the {tr.instrument}'s range")
                        waiting = ties.pop(p, None)
                        if waiting is not None and waiting.start + waiting.dur == start:
                            n = waiting
                            n.dur += ticks
                        else:
                            if waiting is not None:
                                s.warnings.append(f"{tr.name} bar {waiting.bar}: {note_name(p)} is tied to nothing")
                            n = Note(t, start, ticks, p, v, bar)
                            s.notes.append(n)
                        if tie:
                            ties[p] = n
                        elif short:
                            n.dur = max(1, n.dur - ticks // 2)
                pos += units
            if pos != s.bar_units:
                raise ScoreError(f"{tr.name} bar {bar}: {pos} units, the bar has {s.bar_units}")
            prev_tokens = toks
        for p, n in ties.items():
            # (A tie over the loop's end into its beginning is written as two notes.)
            s.warnings.append(f"{tr.name} bar {n.bar}: {note_name(p)} is tied to nothing")
    s.notes.sort(key=lambda n: (n.start, n.track, n.midi))
    if s.loop is not None and not (1 <= s.loop[0] <= s.loop[1] <= s.bars):
        raise ScoreError(f"loop {s.loop} is outside the piece's {s.bars} bars")
    # Package C2: what the player needs said (PLAYER-SPEC.md 2 and 7).
    if s.kind == "piece":
        if s.plays < 1 or s.rest_bars < 1:
            s.warnings.append("a piece says how often it plays and how long it rests: `plays N` and `rest BARS`")
        if not 0 <= s.rest_bars <= 255 or not 0 <= s.plays <= 255:
            raise ScoreError("plays and rest are 0 to 255")
    elif s.plays or s.rest_bars:
        s.warnings.append(f"a {s.kind} neither repeats by itself nor rests: no `plays`, no `rest`")
    if s.tempo_changes and s.kind == "piece":
        a, _b = s.loop_ticks
        if not any(tick == a for tick, _upm in s.tempo_changes):
            s.warnings.append(f"the tempo changes: say the tempo at the loop's start (`at {s.loop[0] if s.loop else 1} tempo N`), "
                              "so that the reader has it when it jumps back")
    if abs(s.gain_db * 2 - round(s.gain_db * 2)) > 1e-9 or not -64 <= s.gain_db <= 63.5:
        raise ScoreError("gain is in half dB, -64 to 63.5")
    if int(s.bar_units) != s.bar_units or not 1 <= s.bar_units <= 255:
        raise ScoreError("a bar is a whole number of units, 1 to 255")
    return s


# ---------------------------------------------------------------- MIDI

def _vlq(n: int) -> bytes:
    out = [n & 0x7F]
    n >>= 7
    while n:
        out.append(0x80 | (n & 0x7F))
        n >>= 7
    return bytes(reversed(out))


def to_midi(s: Score) -> bytes:
    """A Standard MIDI File, format 1: a tempo track, then one track a score track."""
    # Ticks per quarter note: a unit of 1/8 is half a quarter.
    tpq = Fraction(TICKS_PER_UNIT) / (s.unit * 4)
    assert tpq.denominator == 1
    tpq = int(tpq)

    def chunk(events) -> bytes:
        body = bytearray()
        last = 0
        for tick, _order, data in sorted(events, key=lambda e: (e[0], e[1])):
            body += _vlq(tick - last) + data
            last = tick
        body += b"\x00\xff\x2f\x00"
        return b"MTrk" + struct.pack(">I", len(body)) + bytes(body)

    tracks = []
    meta = []
    name = s.piece.encode()
    meta.append((0, 0, b"\xff\x03" + _vlq(len(name)) + name))
    num, den = s.metre
    meta.append((0, 0, b"\xff\x58\x04" + bytes([num, den.bit_length() - 1, 36 if den == 8 else 24, 8])))
    for tick, upm in s.tempo_map():
        qpm = upm * float(s.unit * 4)          # quarter notes a minute
        us = int(round(60_000_000 / qpm))
        meta.append((tick, 1, b"\xff\x51\x03" + us.to_bytes(3, "big")))
    tracks.append(chunk(meta))
    channel = 0
    for ti, tr in enumerate(s.tracks):
        inst = INSTRUMENTS[INSTRUMENT_ID[tr.instrument]]
        ch = channel
        channel += 1
        if channel == 9:        # the General MIDI drum channel: left free
            channel += 1
        ev = []
        label = f"{tr.name} ({tr.instrument}, {tr.layer})".encode()
        ev.append((0, 0, b"\xff\x03" + _vlq(len(label)) + label))
        ev.append((0, 0, bytes([0xC0 | ch, inst[3]])))
        pan = int(round(64 + 63 * max(-1.0, min(1.0, tr.pan))))
        ev.append((0, 0, bytes([0xB0 | ch, 10, pan])))
        for n in s.notes:
            if n.track != ti:
                continue
            ev.append((n.start, 2, bytes([0x90 | ch, n.midi, n.vel])))
            ev.append((n.start + n.dur, 1, bytes([0x80 | ch, n.midi, 0])))
        tracks.append(chunk(ev))
    head = b"MThd" + struct.pack(">IHHH", 6, 1, len(tracks), tpq)
    return head + b"".join(tracks)


# ---------------------------------------------------------------- the stream

def _varint(n: int) -> bytes:
    out = bytearray()
    while True:
        b = n & 0x7F
        n >>= 7
        if n:
            out.append(b | 0x80)
        else:
            out.append(b)
            return bytes(out)


def to_stream(s: Score) -> bytes:
    """What the sequencer in the game reads: PLAYER-SPEC.md 2 describes every byte. A head
    of fifteen bytes; the length and the loop; the tracks; the events."""
    danger = s.danger or (0, 0, 0)
    out = bytearray(b"GMS2")
    out += bytes([KINDS.index(s.kind), TICKS_PER_UNIT, int(s.bar_units)])
    out += struct.pack("<H", int(round(s.tempo)))
    out += struct.pack("<b", int(round(s.gain_db * 2)))
    out += bytes(danger)
    out += bytes([s.plays, s.rest_bars])
    a, b = s.loop_ticks
    if s.kind == "sting":
        a, b = 0, 0
    out += _varint(s.length_ticks) + _varint(a) + _varint(b)
    out.append(len(s.tracks))
    for tr in s.tracks:
        gain = int(round(tr.gain_db * 2))
        pan = int(round(tr.pan * 64))
        out += struct.pack("<BBbb", INSTRUMENT_ID[tr.instrument], LAYERS.index(tr.layer), gain, pan)
    events = [(n.start, 1, n) for n in s.notes] + [(t, 0, upm) for t, upm in s.tempo_changes]
    events.sort(key=lambda e: (e[0], e[1]))
    out += _varint(len(events))
    last = 0
    for tick, kind, e in events:
        out += _varint(tick - last)
        last = tick
        if kind == 0:
            out += bytes([0x80]) + struct.pack("<H", int(round(e)))
        else:
            out += bytes([e.track, e.midi]) + _varint(e.dur) + bytes([e.vel])
    return bytes(out)


def from_stream(data: bytes) -> dict:
    """Read a stream back: the proof that it holds the piece."""
    assert data[:4] == b"GMS2", "not a GMS2 stream"
    kind, tpu, bar_units = data[4], data[5], data[6]
    tempo = struct.unpack_from("<H", data, 7)[0]
    gain = struct.unpack_from("<b", data, 9)[0]
    danger = tuple(data[10:13])
    plays, rest = data[13], data[14]
    pos = 15

    def varint():
        nonlocal pos
        n, shift = 0, 0
        while True:
            b = data[pos]
            pos += 1
            n |= (b & 0x7F) << shift
            shift += 7
            if not b & 0x80:
                return n

    length = varint()
    loop = (varint(), varint())
    ntracks = data[pos]
    pos += 1
    tracks = []
    for _ in range(ntracks):
        inst, layer, tgain, pan = struct.unpack_from("<BBbb", data, pos)
        pos += 4
        tracks.append({"instrument": INSTRUMENTS[inst][0], "layer": LAYERS[layer],
                       "gain_db": tgain / 2, "pan": pan / 64})
    count = varint()
    notes, tempos, events = [], [], []
    tick = 0
    for _ in range(count):
        tick += varint()
        head = data[pos]
        pos += 1
        if head & 0x80:
            assert head == 0x80, f"unknown event {head:#x}"
            upm = struct.unpack_from("<H", data, pos)[0]
            tempos.append((tick, upm))
            events.append(("tempo", tick, upm))
            pos += 2
        else:
            midi = data[pos]
            pos += 1
            dur = varint()
            vel = data[pos]
            pos += 1
            notes.append((head, tick, dur, midi, vel))
            events.append(("note", tick, head, midi, dur, vel))
    assert pos == len(data), (pos, len(data))
    return {"kind": KINDS[kind], "ticks_per_unit": tpu, "bar_units": bar_units, "tempo": tempo,
            "gain_db": gain / 2, "danger": danger, "plays": plays, "rest_bars": rest,
            "length": length, "loop": loop, "tracks": tracks, "notes": notes, "tempos": tempos,
            "events": events}


def sample_of_tick(d: dict, tick: int, rate: int) -> int:
    """The sample a tick falls on, counted from the stream's tick 0 through its changes of
    tempo: exact arithmetic, then the nearest sample (a half goes up). PLAYER-SPEC.md 3."""
    at, upm = 0, d["tempo"]
    total = Fraction(0)
    for t, new in d["tempos"]:
        if t >= tick:
            break
        total += Fraction((t - at) * rate * 60, upm * d["ticks_per_unit"])
        at, upm = t, new
    total += Fraction((tick - at) * rate * 60, upm * d["ticks_per_unit"])
    return int((total + Fraction(1, 2)) // 1)


def sitting(d: dict, rate: int) -> list:
    """What the reader of PLAYER-SPEC.md 3 and 7 does with a stream, from its first tick to
    the moment it begins again: [(sample, text)]. Times are exact fractions of a sample
    until they are printed; a half goes up."""
    tpu = d["ticks_per_unit"]
    a, b = d["loop"]
    length = d["length"]
    out = []
    now = Fraction(0)          # samples since the piece began
    tempo = d["tempo"]
    at = 0                     # the tick `now` stands at

    def to(tick):
        nonlocal now, at
        now += Fraction((tick - at) * rate * 60, tempo * tpu)
        at = tick

    def stamp():
        return int((now + Fraction(1, 2)) // 1)

    def run(lo, hi, label):
        nonlocal tempo, at
        for e in d["events"]:
            if not lo <= e[1] < hi:
                continue
            to(e[1])
            if e[0] == "tempo":
                tempo = e[2]
                out.append((stamp(), f"{label}: tick {e[1]}: tempo {e[2]}"))
            else:
                _k, tick, track, midi, dur, vel = e
                end = now + Fraction(dur * rate * 60, tempo * tpu)
                # (A change of tempo inside a note moves its end: the note is as long as its ticks.)
                t2, tempo2, at2 = now, tempo, tick
                for f in d["events"]:
                    if f[0] == "tempo" and tick < f[1] < tick + dur and lo <= f[1] < hi:
                        t2 += Fraction((f[1] - at2) * rate * 60, tempo2 * tpu)
                        at2, tempo2 = f[1], f[2]
                end = t2 + Fraction((tick + dur - at2) * rate * 60, tempo2 * tpu)
                out.append((stamp(), f"{label}: tick {tick}: note, track {track} ({d['tracks'][track]['instrument']}), "
                                     f"{note_name(midi)} ({midi}), level {vel}, {dur} ticks: ends at sample {int((end + Fraction(1, 2)) // 1)}"))
        to(hi)

    if d["kind"] == "sting" or b == 0:
        run(0, length, "once")
        out.append((stamp(), "the stream's end"))
        return out
    run(0, a, "before the loop")
    for n in range(max(1, d["plays"])):
        out.append((stamp(), f"pass {n + 1} of the loop begins (tick {a})"))
        at = a
        run(a, b, f"pass {n + 1}")
    out.append((stamp(), f"the loop's end (tick {b}); what stands after it is read once"))
    at = b
    run(b, length, "after the loop")
    out.append((stamp(), f"the stream's end (tick {length}); the rest begins: {d['rest_bars']} bars at the tempo {d['tempo']}"))
    now += Fraction(d["rest_bars"] * d["bar_units"] * tpu * rate * 60, d["tempo"] * tpu)
    out.append((stamp(), "the rest's end: the piece begins again from tick 0 at the tempo of its head"))
    return out


def overlay(host: Score, layer: Score) -> Score:
    """The host piece with a layer piece laid over it as the player lays it (PLAYER-SPEC.md
    8.2): the layer's round repeats on the host's clock, in step with the host's loop (its
    place is the host's tick less the loop's start, modulo the round), and its three
    pitches (centre, fifth, the note under the centre) become the host's. For the
    checks and the renderings; the game does it from the two streams."""
    import copy
    if host.danger is None or layer.danger is None:
        raise ScoreError("both the piece and the layer need a `danger` line")
    if host.bar_ticks != layer.bar_ticks:
        raise ScoreError("the layer is in another metre than the piece")
    out = copy.deepcopy(host)
    base = len(out.tracks)
    for tr in out.tracks:
        tr.stream_gain = host.gain_db
    for tr in copy.deepcopy(layer.tracks):
        tr.stream_gain = layer.gain_db        # a layer keeps its own gain over any piece
        out.tracks.append(tr)
    table = dict(zip(layer.danger, host.danger))
    shift = host.danger[0] - layer.danger[0]
    a, b = host.loop_ticks
    round_ticks = layer.length_ticks
    first = a
    while first > 0:
        first -= round_ticks
    start = first
    # Up to the loop's end and no further: what a piece plays after its loop is its close,
    # heard when it comes to rest, and a piece does not come to rest while an encounter is
    # engaged (PLAYER-SPEC.md 7).
    while start < b:
        for n in layer.notes:
            at = start + n.start
            if at < 0 or at >= b:
                continue
            midi = n.midi
            if layer.tracks[n.track].instrument not in ("drum", "handdrum"):
                midi = table.get(n.midi, n.midi + shift)
            out.notes.append(Note(base + n.track, at, n.dur, midi, n.vel, at // host.bar_ticks + 1))
        start += round_ticks
    out.notes.sort(key=lambda n: (n.start, n.track, n.midi))
    return out


def load(path: str, layer_path: str | None = None) -> Score:
    """A piece from its file, with a layer laid over it when one is named."""
    s = parse(open(path).read())
    for tr in s.tracks:
        tr.stream_gain = s.gain_db
    if layer_path:
        s = overlay(s, parse(open(layer_path).read()))
    return s


# ---------------------------------------------------------------- facts

def facts(s: Score) -> str:
    lines = []
    secs = s.seconds_at(s.length_ticks)
    a, b = s.loop_ticks
    lines.append(f"{s.kind} {s.piece}: {s.centre} {s.mode}, {s.metre[0]}/{s.metre[1]}, "
                 f"{s.tempo:g} units of {s.unit} a minute, {s.bars} bars, {secs:.2f} s; "
                 f"loop bars {s.loop[0] if s.loop else 1}-{s.loop[1] if s.loop else s.bars} "
                 f"({s.seconds_at(b) - s.seconds_at(a):.2f} s)")
    lines.append("sections: " + ", ".join(f"{n} from bar {b}" for n, b in s.sections))
    if s.tempo_changes:
        lines.append("tempo: " + ", ".join(f"{upm:g} from tick {t} (bar {t // s.bar_ticks + 1})" for t, upm in sorted(s.tempo_changes)))
    if s.danger:
        lines.append("the danger layer over it: " + " ".join(note_name(m) for m in s.danger) + " (centre, fifth, the note under the centre)")
    if s.gain_db:
        lines.append(f"its own level: {s.gain_db:+.1f} dB")
    if s.kind == "piece" and s.plays:
        rest = s.rest_bars * float(s.bar_units) * 60.0 / s.tempo
        lines.append(f"plays {s.plays} times through its loop, closes, rests {s.rest_bars} bars ({rest:.1f} s), and begins again")
    for i, tr in enumerate(s.tracks):
        ns = [n for n in s.notes if n.track == i]
        if ns:
            lo, hi = min(n.midi for n in ns), max(n.midi for n in ns)
            rng = f"{note_name(lo)}-{note_name(hi)}"
        else:
            rng = "-"
        lines.append(f"  {tr.name:10s} {tr.instrument:12s} {tr.layer:7s} gain {tr.gain_db:+5.1f} dB pan {tr.pan:+.2f}  "
                     f"{len(ns):4d} notes  {rng}")
    lines.append(f"notes: {len(s.notes)} ({', '.join(f'{l} {sum(1 for n in s.notes if s.tracks[n.track].layer == l)}' for l in LAYERS)})")
    for w in s.warnings:
        lines.append("warning: " + w)
    return "\n".join(lines)


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 2
    cmd, path = argv[1], argv[2]
    if cmd == "dump":
        d = from_stream(open(path, "rb").read())
        print({k: v for k, v in d.items() if k not in ("notes", "events")})
        print(f"{len(d['notes'])} notes; the first five: {d['notes'][:5]}")
        return 0
    if cmd == "play":
        d = from_stream(open(path, "rb").read())
        rate = int(argv[3]) if len(argv) > 3 else 22050
        print(f"# {os.path.basename(path)} at {rate} Hz: sample, what")
        for sample, text in sitting(d, rate):
            print(f"{sample:9d}  {text}")
        return 0
    if cmd == "events":
        d = from_stream(open(path, "rb").read())
        rate = int(argv[3]) if len(argv) > 3 else 22050
        print(f"# {path}: kind {d['kind']}, {d['ticks_per_unit']} ticks a unit, {d['bar_units']} units a bar, tempo {d['tempo']}, "
              f"gain {d['gain_db']:+.1f} dB, length {d['length']} ticks, loop {d['loop'][0]}-{d['loop'][1]}; times at {rate} Hz")
        print("# tick  sample  what")
        for e in d["events"]:
            if e[0] == "tempo":
                print(f"{e[1]:6d} {sample_of_tick(d, e[1], rate):8d}  tempo {e[2]}")
            else:
                _k, tick, track, midi, dur, vel = e
                a, b = sample_of_tick(d, tick, rate), sample_of_tick(d, tick + dur, rate)
                print(f"{tick:6d} {a:8d}  note track {track} ({d['tracks'][track]['instrument']}) {note_name(midi)} ({midi}) "
                      f"length {dur} ticks ({b - a} samples, ends at {b}) level {vel}")
        return 0
    try:
        s = parse(open(path).read())
    except ScoreError as e:
        print(f"{path}: {e}", file=sys.stderr)
        return 1
    if cmd == "check":
        print(facts(s))
        return 1 if s.warnings else 0
    if cmd == "midi":
        data = to_midi(s)
        open(argv[3], "wb").write(data)
        print(f"{argv[3]}: {len(data)} bytes")
        return 0
    if cmd == "stream":
        data = to_stream(s)
        open(argv[3], "wb").write(data)
        back = from_stream(data)
        want = [(n.track, n.start, n.dur, n.midi, n.vel) for n in s.notes]
        assert back["notes"] == want, "the stream does not read back as written"
        print(f"{argv[3]}: {len(data)} bytes, {len(want)} notes, read back the same")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv))
