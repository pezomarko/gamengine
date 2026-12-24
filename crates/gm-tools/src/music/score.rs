//! The score (MUSIC.md 13.4): one plain text file a piece, a layer or a sting, and the stream
//! it is written to. A port of the composer's `score.py` (package C2), parse and stream, which
//! must give the same bytes: its order of checks, its warnings, its rounding (a half to even,
//! as Python's `round`).

use std::collections::HashMap;
use std::fmt;

pub const TICKS_PER_UNIT: i64 = 48;
const LEVELS: [(&str, i64); 7] = [
    ("ppp", 28),
    ("pp", 40),
    ("p", 52),
    ("mp", 64),
    ("mf", 76),
    ("f", 90),
    ("ff", 104),
];
const NOTCH: i64 = 8;
const LAYERS: [&str; 3] = ["base", "danger", "holy"];
const KINDS: [&str; 3] = ["piece", "layer", "sting"];
/// Name, lowest and highest pitch a track of it may be written in.
const INSTRUMENTS: [(&str, i64, i64); 14] = [
    ("harp", 34, 96),
    ("flute", 60, 96),
    ("violins", 55, 96),
    ("violas", 48, 84),
    ("celli", 36, 76),
    ("basses", 28, 60),
    ("choir_women", 55, 81),
    ("choir_men", 43, 69),
    ("lowstrings", 28, 60),
    ("drum", 35, 50),
    ("oboe", 58, 91),
    ("bell", 48, 79),
    ("lute", 34, 96),
    ("handdrum", 48, 72),
];
const MODES: [(&str, [i64; 7]); 6] = [
    ("ionian", [0, 2, 4, 5, 7, 9, 11]),
    ("dorian", [0, 2, 3, 5, 7, 9, 10]),
    ("phrygian", [0, 1, 3, 5, 7, 8, 10]),
    ("lydian", [0, 2, 4, 6, 7, 9, 11]),
    ("mixolydian", [0, 2, 4, 5, 7, 9, 10]),
    ("aeolian", [0, 2, 3, 5, 7, 8, 10]),
];

/// A fraction, always in its lowest terms with a positive denominator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frac(i64, i64);

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs().max(1)
    } else {
        gcd(b, a % b)
    }
}

impl Frac {
    fn new(n: i64, d: i64) -> Frac {
        let g = gcd(n, d) * d.signum();
        Frac(n / g, d / g)
    }
    fn int(n: i64) -> Frac {
        Frac(n, 1)
    }
    /// "3", "1/2", as Python's `Fraction` reads them.
    fn parse(s: &str) -> Option<Frac> {
        let (n, d) = s.split_once('/').unwrap_or((s, "1"));
        let (n, d): (i64, i64) = (n.trim().parse().ok()?, d.trim().parse().ok()?);
        (d != 0).then(|| Frac::new(n, d))
    }
    fn add(self, o: Frac) -> Frac {
        Frac::new(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
    }
    fn mul(self, o: Frac) -> Frac {
        Frac::new(self.0 * o.0, self.1 * o.1)
    }
    fn div(self, o: Frac) -> Frac {
        Frac::new(self.0 * o.1, self.1 * o.0)
    }
    /// Python's `int()` of a fraction: towards zero.
    fn trunc(self) -> i64 {
        self.0 / self.1
    }
    fn whole(self) -> Option<i64> {
        (self.1 == 1).then_some(self.0)
    }
}

impl fmt::Display for Frac {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.1 == 1 {
            write!(f, "{}", self.0)
        } else {
            write!(f, "{}/{}", self.0, self.1)
        }
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    pub name: String,
    pub instrument: usize,
    pub layer: usize,
    pub gain_db: f64,
    pub pan: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Note {
    pub track: usize,
    pub start: i64,
    pub dur: i64,
    pub midi: i64,
    pub vel: i64,
    bar: i64,
}

/// A score parsed: its settings, tracks, notes and what was found worth a warning.
#[derive(Clone, Debug)]
pub struct Score {
    pub piece: String,
    centre: String,
    mode: usize,
    metre: (i64, i64),
    unit: Frac,
    pub tempo: f64,
    pub tempo_changes: Vec<(i64, f64)>,
    pub loop_bars: Option<(i64, i64)>,
    pub kind: usize,
    pub danger: Option<[i64; 3]>,
    pub gain_db: f64,
    pub plays: i64,
    pub rest_bars: i64,
    pub tracks: Vec<Track>,
    pub notes: Vec<Note>,
    pub bars: i64,
    pub warnings: Vec<String>,
}

pub fn note_name(midi: i64) -> String {
    const NAMES: [&str; 12] = [
        "C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B",
    ];
    format!(
        "{}{}",
        NAMES[midi.rem_euclid(12) as usize],
        midi.div_euclid(12) - 1
    )
}

/// `([A-G])([#b]?)(-?\d)`, whole.
pub fn parse_pitch(tok: &str) -> Result<i64, String> {
    let b = tok.as_bytes();
    let bad = || Err(format!("not a pitch: {tok:?}"));
    let Some(pc) = b.first().and_then(|c| "C D EF G A B".find(*c as char)) else {
        return bad();
    };
    if !b[0].is_ascii_uppercase() {
        return bad();
    }
    let mut i = 1;
    let acc = match b.get(1) {
        Some(b'#') => 1,
        Some(b'b') => -1,
        _ => 0,
    };
    if acc != 0 {
        i += 1;
    }
    let neg = b.get(i) == Some(&b'-');
    if neg {
        i += 1;
    }
    match (b.get(i), b.len() == i + 1) {
        (Some(d), true) if d.is_ascii_digit() => {
            let oct = i64::from(d - b'0') * if neg { -1 } else { 1 };
            Ok(12 * (oct + 1) + pc as i64 + acc)
        }
        _ => bad(),
    }
}

/// A `#` begins a comment unless it follows a note's letter (a sharp).
fn strip_comment(line: &str) -> &str {
    let b = line.as_bytes();
    let mut i = line.find('#');
    while let Some(k) = i {
        if k > 0 && b"ABCDEFG".contains(&b[k - 1]) {
            i = line[k + 1..].find('#').map(|j| j + k + 1);
        } else {
            break;
        }
    }
    i.map_or(line, |k| &line[..k])
}

/// A note's token: `(\[[^\]]+\]|r|[A-G][#b]?-?\d)(?::(\d+(?:/\d+)?))?(~?)(\.?)([+-]?)`, whole.
struct Token<'a> {
    what: &'a str,
    units: Option<&'a str>,
    tie: bool,
    short: bool,
    notch: i64,
}

fn token(tok: &str) -> Option<Token<'_>> {
    let b = tok.as_bytes();
    let what_end = if b.first() == Some(&b'[') {
        let close = tok.find(']')?;
        (close > 1).then_some(close + 1)?
    } else if b.first() == Some(&b'r') {
        1
    } else {
        // A pitch: a letter, an accidental, a minus, one digit.
        let mut i = 1;
        if !b.first().is_some_and(|c| (b'A'..=b'G').contains(c)) {
            return None;
        }
        if matches!(b.get(i), Some(b'#') | Some(b'b')) {
            i += 1;
        }
        if b.get(i) == Some(&b'-') {
            i += 1;
        }
        b.get(i).filter(|c| c.is_ascii_digit())?;
        i + 1
    };
    let mut i = what_end;
    let mut units = None;
    if b.get(i) == Some(&b':') {
        let s = i + 1;
        let mut j = s;
        while b.get(j).is_some_and(u8::is_ascii_digit) {
            j += 1;
        }
        if j == s {
            return None;
        }
        if b.get(j) == Some(&b'/') && b.get(j + 1).is_some_and(u8::is_ascii_digit) {
            j += 1;
            while b.get(j).is_some_and(u8::is_ascii_digit) {
                j += 1;
            }
        }
        units = Some(&tok[s..j]);
        i = j;
    }
    let mut flag = |c: u8| {
        let hit = b.get(i) == Some(&c);
        if hit {
            i += 1;
        }
        hit
    };
    let tie = flag(b'~');
    let short = flag(b'.');
    let notch = if flag(b'+') {
        NOTCH
    } else if flag(b'-') {
        -NOTCH
    } else {
        0
    };
    (i == b.len()).then_some(Token {
        what: &tok[..what_end],
        units,
        tie,
        short,
        notch,
    })
}

impl Score {
    fn bar_units(&self) -> Frac {
        Frac::new(self.metre.0, self.metre.1).div(self.unit)
    }

    pub fn bar_ticks(&self) -> Result<i64, String> {
        self.bar_units()
            .mul(Frac::int(TICKS_PER_UNIT))
            .whole()
            .ok_or_else(|| "a bar is not a whole number of ticks".to_string())
    }

    pub fn length_ticks(&self) -> Result<i64, String> {
        Ok(self.bars * self.bar_ticks()?)
    }

    pub fn loop_ticks(&self) -> Result<(i64, i64), String> {
        let bt = self.bar_ticks()?;
        Ok(match self.loop_bars {
            None => (0, self.length_ticks()?),
            Some((a, b)) => ((a - 1) * bt, b * bt),
        })
    }

    fn scale(&self) -> Vec<i64> {
        let root = parse_pitch(&format!("{}4", self.centre))
            .unwrap_or(60)
            .rem_euclid(12);
        MODES[self.mode].1.iter().map(|s| (root + s) % 12).collect()
    }
}

#[derive(Default)]
struct Sections {
    first: Option<i64>,
    name: String,
    /// Per track, in the order they first have lines in the section: its bars' tokens.
    bars: Vec<(usize, Vec<Vec<String>>)>,
    all: HashMap<usize, HashMap<i64, Vec<String>>>,
}

impl Sections {
    fn close(&mut self, s: &mut Score) -> Result<(), String> {
        let Some(first) = self.first.take() else {
            return Ok(());
        };
        let mut counts: Vec<usize> = self
            .bars
            .iter()
            .map(|(_, b)| b.len())
            .filter(|n| *n > 0)
            .collect();
        counts.dedup();
        counts.sort_unstable();
        counts.dedup();
        if counts.len() > 1 {
            let detail: Vec<String> = self
                .bars
                .iter()
                .map(|(t, b)| format!("{} {}", s.tracks[*t].name, b.len()))
                .collect();
            return Err(format!(
                "section {:?}: the tracks do not have the same number of bars ({})",
                self.name,
                detail.join(", ")
            ));
        }
        let n = counts.first().copied().unwrap_or(0) as i64;
        for (t, bars) in self.bars.drain(..) {
            for (i, toks) in bars.into_iter().enumerate() {
                self.all
                    .entry(t)
                    .or_default()
                    .insert(first + i as i64, toks);
            }
        }
        s.bars = s.bars.max(first + n - 1);
        Ok(())
    }
}

/// Parse a score, or the line it fails on and why.
pub fn parse(text: &str) -> Result<Score, String> {
    let mut s = Score {
        piece: String::new(),
        centre: "C".into(),
        mode: 0,
        metre: (4, 4),
        unit: Frac::new(1, 8),
        tempo: 120.0,
        tempo_changes: Vec::new(),
        loop_bars: None,
        kind: 0,
        danger: None,
        gain_db: 0.0,
        plays: 0,
        rest_bars: 0,
        tracks: Vec::new(),
        notes: Vec::new(),
        bars: 0,
        warnings: Vec::new(),
    };
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut sec = Sections::default();
    let mut pending_tempo: Vec<(i64, Frac, f64)> = Vec::new();
    for (n, raw) in text.lines().enumerate() {
        let line = strip_comment(raw).trim();
        if line.is_empty() {
            continue;
        }
        settle(&mut s, &mut index, &mut sec, &mut pending_tempo, line)
            .map_err(|e| format!("line {}: {e}", n + 1))?;
    }
    sec.close(&mut s)?;
    let bar_ticks = s.bar_ticks()?;
    for (bar, unit, upm) in pending_tempo {
        let tick = (bar - 1) * bar_ticks
            + unit
                .add(Frac::int(-1))
                .mul(Frac::int(TICKS_PER_UNIT))
                .trunc();
        s.tempo_changes.push((tick, upm));
    }
    notes(&mut s, &sec.all, bar_ticks)?;
    s.notes.sort_by_key(|n| (n.start, n.track, n.midi));
    checks(&mut s)?;
    Ok(s)
}

fn word<'a>(w: &[&'a str], i: usize) -> Result<&'a str, String> {
    w.get(i)
        .copied()
        .ok_or_else(|| "list index out of range".to_string())
}

fn num<T: std::str::FromStr>(w: &str) -> Result<T, String> {
    w.parse().map_err(|_| format!("not a number: {w:?}"))
}

fn settle(
    s: &mut Score,
    index: &mut HashMap<String, usize>,
    sec: &mut Sections,
    pending_tempo: &mut Vec<(i64, Frac, f64)>,
    line: &str,
) -> Result<(), String> {
    let w: Vec<&str> = line.split_whitespace().collect();
    let key = w[0];
    match key {
        "piece" => s.piece = word(&w, 1)?.to_string(),
        "centre" => s.centre = word(&w, 1)?.to_string(),
        "mode" => {
            let m = word(&w, 1)?;
            s.mode = MODES
                .iter()
                .position(|(n, _)| *n == m)
                .ok_or(format!("unknown mode {m:?}"))?;
        }
        "metre" => {
            let (a, b) = word(&w, 1)?.split_once('/').ok_or("a metre is N/M")?;
            s.metre = (num(a)?, num(b)?);
        }
        "unit" => s.unit = Frac::parse(word(&w, 1)?).ok_or("not a fraction")?,
        "tempo" => s.tempo = num(word(&w, 1)?)?,
        "loop" => s.loop_bars = Some((num(word(&w, 1)?)?, num(word(&w, 2)?)?)),
        "kind" => {
            let k = word(&w, 1)?;
            s.kind = KINDS
                .iter()
                .position(|n| *n == k)
                .ok_or(format!("unknown kind {k:?}"))?;
        }
        "danger" => {
            let p: Result<Vec<i64>, String> = w[1..w.len().min(4)]
                .iter()
                .map(|x| parse_pitch(x))
                .collect();
            let p = p?;
            if p.len() != 3 {
                return Err("expected: danger CENTRE FIFTH UNDER".into());
            }
            s.danger = Some([p[0], p[1], p[2]]);
        }
        "gain" => s.gain_db = num(word(&w, 1)?)?,
        "plays" => s.plays = num(word(&w, 1)?)?,
        "rest" => s.rest_bars = num(word(&w, 1)?)?,
        "at" => {
            // at BAR[.UNIT] tempo N   (UNIT counts from 1)
            let at = word(&w, 1)?;
            let (bar, unit) = at.split_once('.').unwrap_or((at, "1"));
            let ok = !bar.is_empty()
                && bar.bytes().all(|c| c.is_ascii_digit())
                && Frac::parse(unit).is_some()
                && unit.bytes().all(|c| c.is_ascii_digit() || c == b'/');
            if !ok || word(&w, 2)? != "tempo" {
                return Err("expected: at BAR[.UNIT] tempo N".into());
            }
            pending_tempo.push((
                num(bar)?,
                Frac::parse(unit).expect("checked"),
                num(word(&w, 3)?)?,
            ));
        }
        "track" => {
            let (name, instrument, layer) = (word(&w, 1)?, word(&w, 2)?, word(&w, 3)?);
            let instrument = INSTRUMENTS
                .iter()
                .position(|(n, ..)| *n == instrument)
                .ok_or(format!("unknown instrument {instrument:?}"))?;
            let layer = LAYERS
                .iter()
                .position(|n| *n == layer)
                .ok_or(format!("unknown layer {layer:?}"))?;
            let mut t = Track {
                name: name.to_string(),
                instrument,
                layer,
                gain_db: 0.0,
                pan: 0.0,
            };
            for pair in w[4..].chunks_exact(2) {
                match pair[0] {
                    "gain" => t.gain_db = num(pair[1])?,
                    "pan" => t.pan = num(pair[1])?,
                    k => return Err(format!("unknown track setting {k:?}")),
                }
            }
            index.insert(name.to_string(), s.tracks.len());
            s.tracks.push(t);
        }
        "==" => {
            sec.close(s)?;
            let (name, first) = (word(&w, 1)?, num::<i64>(word(&w, 2)?)?);
            if first != s.bars + 1 {
                return Err(format!(
                    "section {name:?} says bar {first}, but {} bars came before it",
                    s.bars
                ));
            }
            sec.name = name.to_string();
            sec.first = Some(first);
        }
        _ => {
            let Some(&t) = index.get(key) else {
                return Err(format!("unknown line: {key:?}"));
            };
            if sec.first.is_none() {
                return Err("music before the first section".into());
            }
            let body = line[key.len()..].trim().trim_matches('|');
            let bars: Vec<Vec<String>> = body
                .split('|')
                .map(|b| b.split_whitespace().map(str::to_string).collect())
                .collect();
            match sec.bars.iter_mut().find(|(k, _)| *k == t) {
                Some((_, have)) => have.extend(bars),
                None => sec.bars.push((t, bars)),
            }
        }
    }
    Ok(())
}

fn join_chords(toks: &[String], name: &str, bar: i64) -> Result<Vec<String>, String> {
    let (mut joined, mut buf): (Vec<String>, Option<Vec<&str>>) = (Vec::new(), None);
    for tok in toks {
        if let Some(b) = buf.as_mut() {
            b.push(tok);
            if tok.contains(']') {
                joined.push(b.join(" "));
                buf = None;
            }
        } else if tok.starts_with('[') && !tok.contains(']') {
            buf = Some(vec![tok]);
        } else {
            joined.push(tok.clone());
        }
    }
    if buf.is_some() {
        return Err(format!("{name} bar {bar}: a chord is not closed"));
    }
    Ok(joined)
}

fn notes(
    s: &mut Score,
    all: &HashMap<usize, HashMap<i64, Vec<String>>>,
    bar_ticks: i64,
) -> Result<(), String> {
    let scale = s.scale();
    let (centre, mode) = (s.centre.clone(), MODES[s.mode].0);
    for t in 0..s.tracks.len() {
        let (name, inst) = (
            s.tracks[t].name.clone(),
            INSTRUMENTS[s.tracks[t].instrument],
        );
        let mut vel = 76;
        // Pitch -> the index in `s.notes` of the note waiting for what it is tied to.
        let mut ties: Vec<(i64, usize)> = Vec::new();
        let mut prev: Option<Vec<String>> = None;
        for bar in 1..=s.bars {
            let Some(mut toks) = all.get(&t).and_then(|b| b.get(&bar)).cloned() else {
                prev = None;
                continue;
            };
            if toks == ["%"] {
                toks = prev
                    .clone()
                    .ok_or(format!("{name} bar {bar}: `%` with no bar before it"))?;
            }
            let mut pos = Frac::int(0);
            for tok in join_chords(&toks, &name, bar)? {
                if let Some(&(_, v)) = LEVELS.iter().find(|(l, _)| *l == tok) {
                    vel = v;
                    continue;
                }
                let m = token(&tok).ok_or(format!("{name} bar {bar}: cannot read {tok:?}"))?;
                let units = m
                    .units
                    .map_or(Some(Frac::int(1)), Frac::parse)
                    .ok_or("not a fraction")?;
                let ticks = units
                    .mul(Frac::int(TICKS_PER_UNIT))
                    .whole()
                    .ok_or(format!("{name} bar {bar}: {tok:?} is finer than a tick"))?;
                let start = (bar - 1) * bar_ticks + pos.mul(Frac::int(TICKS_PER_UNIT)).trunc();
                if m.what != "r" {
                    let pitches: Result<Vec<i64>, String> = m
                        .what
                        .trim_matches(['[', ']'])
                        .split_whitespace()
                        .map(parse_pitch)
                        .collect();
                    let v = (vel + m.notch).clamp(1, 127);
                    for p in pitches? {
                        if !scale.contains(&p.rem_euclid(12)) {
                            s.warnings.push(format!(
                                "{name} bar {bar}: {} is not in {centre} {mode}",
                                note_name(p)
                            ));
                        }
                        if !(inst.1..=inst.2).contains(&p) {
                            s.warnings.push(format!(
                                "{name} bar {bar}: {} is outside the {}'s range",
                                note_name(p),
                                inst.0
                            ));
                        }
                        let waiting = ties
                            .iter()
                            .position(|(q, _)| *q == p)
                            .map(|k| ties.remove(k).1);
                        let i = match waiting {
                            Some(i) if s.notes[i].start + s.notes[i].dur == start => {
                                s.notes[i].dur += ticks;
                                i
                            }
                            other => {
                                if let Some(i) = other {
                                    s.warnings.push(format!(
                                        "{name} bar {}: {} is tied to nothing",
                                        s.notes[i].bar,
                                        note_name(p)
                                    ));
                                }
                                s.notes.push(Note {
                                    track: t,
                                    start,
                                    dur: ticks,
                                    midi: p,
                                    vel: v,
                                    bar,
                                });
                                s.notes.len() - 1
                            }
                        };
                        if m.tie {
                            ties.push((p, i));
                        } else if m.short {
                            s.notes[i].dur = (s.notes[i].dur - ticks / 2).max(1);
                        }
                    }
                }
                pos = pos.add(units);
            }
            if pos != s.bar_units() {
                return Err(format!(
                    "{name} bar {bar}: {pos} units, the bar has {}",
                    s.bar_units()
                ));
            }
            prev = Some(toks);
        }
        for (p, i) in ties {
            s.warnings.push(format!(
                "{name} bar {}: {} is tied to nothing",
                s.notes[i].bar,
                note_name(p)
            ));
        }
    }
    Ok(())
}

fn checks(s: &mut Score) -> Result<(), String> {
    if let Some((a, b)) = s.loop_bars
        && !(1 <= a && a <= b && b <= s.bars)
    {
        return Err(format!(
            "loop ({a}, {b}) is outside the piece's {} bars",
            s.bars
        ));
    }
    if s.kind == 0 {
        if s.plays < 1 || s.rest_bars < 1 {
            s.warnings.push(
                "a piece says how often it plays and how long it rests: `plays N` and `rest BARS`"
                    .into(),
            );
        }
        if !(0..=255).contains(&s.rest_bars) || !(0..=255).contains(&s.plays) {
            return Err("plays and rest are 0 to 255".into());
        }
    } else if s.plays != 0 || s.rest_bars != 0 {
        s.warnings.push(format!(
            "a {} neither repeats by itself nor rests: no `plays`, no `rest`",
            KINDS[s.kind]
        ));
    }
    if !s.tempo_changes.is_empty() && s.kind == 0 {
        let (a, _) = s.loop_ticks()?;
        if !s.tempo_changes.iter().any(|(t, _)| *t == a) {
            s.warnings.push(format!(
                "the tempo changes: say the tempo at the loop's start (`at {} tempo N`), so that the \
                 reader has it when it jumps back",
                s.loop_bars.map_or(1, |l| l.0)
            ));
        }
    }
    let g = s.gain_db * 2.0;
    if (g - g.round_ties_even()).abs() > 1e-9 || !(-64.0..=63.5).contains(&s.gain_db) {
        return Err("gain is in half dB, -64 to 63.5".into());
    }
    let bu = s.bar_units();
    if bu.whole().is_none_or(|u| !(1..=255).contains(&u)) {
        return Err("a bar is a whole number of units, 1 to 255".into());
    }
    Ok(())
}

fn varint(out: &mut Vec<u8>, mut n: u64) {
    loop {
        let b = (n & 0x7f) as u8;
        n >>= 7;
        if n == 0 {
            out.push(b);
            return;
        }
        out.push(b | 0x80);
    }
}

fn round_i8(x: f64, what: &str) -> Result<u8, String> {
    let r = x.round_ties_even();
    if (-128.0..=127.0).contains(&r) {
        Ok(r as i8 as u8)
    } else {
        Err(format!("{what} of {x} does not fit a byte"))
    }
}

fn byte(n: i64, what: &str) -> Result<u8, String> {
    u8::try_from(n).map_err(|_| format!("{what} of {n} does not fit a byte"))
}

/// The stream a sequencer in the game reads (MUSIC.md 2), as `score.py stream` writes it.
pub fn to_stream(s: &Score) -> Result<Vec<u8>, String> {
    let danger = s.danger.unwrap_or([0, 0, 0]);
    let mut out = b"GMS2".to_vec();
    out.extend([byte(s.kind as i64, "the kind")?, TICKS_PER_UNIT as u8]);
    out.push(byte(s.bar_units().whole().unwrap_or(0), "units a bar")?);
    let tempo = s.tempo.round_ties_even();
    out.extend(
        u16::try_from(tempo as i64)
            .map_err(|_| "a tempo is 0 to 65,535")?
            .to_le_bytes(),
    );
    out.push(round_i8(s.gain_db * 2.0, "the gain")?);
    for d in danger {
        out.push(byte(d, "a danger note")?);
    }
    out.extend([byte(s.plays, "plays")?, byte(s.rest_bars, "rest")?]);
    let (mut a, mut b) = s.loop_ticks()?;
    if s.kind == 2 {
        (a, b) = (0, 0);
    }
    for v in [s.length_ticks()?, a, b] {
        varint(&mut out, v as u64);
    }
    out.push(byte(s.tracks.len() as i64, "the tracks")?);
    for t in &s.tracks {
        out.extend([t.instrument as u8, t.layer as u8]);
        out.push(round_i8(t.gain_db * 2.0, "a track's gain")?);
        out.push(round_i8(t.pan * 64.0, "a track's place")?);
    }
    // Notes and changes of tempo by tick, a change first (a stable sort, as Python's).
    let mut events: Vec<(i64, u8, Option<&Note>, f64)> =
        s.notes.iter().map(|n| (n.start, 1, Some(n), 0.0)).collect();
    events.extend(s.tempo_changes.iter().map(|&(t, upm)| (t, 0, None, upm)));
    events.sort_by_key(|e| (e.0, e.1));
    varint(&mut out, events.len() as u64);
    let mut last = 0;
    for (tick, _, note, upm) in events {
        varint(&mut out, (tick - last) as u64);
        last = tick;
        match note {
            None => {
                out.push(0x80);
                let t = u16::try_from(upm.round_ties_even() as i64)
                    .map_err(|_| "a tempo is 0 to 65,535")?;
                out.extend(t.to_le_bytes());
            }
            Some(n) => {
                out.extend([byte(n.track as i64, "a track")?, byte(n.midi, "a pitch")?]);
                varint(&mut out, n.dur as u64);
                out.push(byte(n.vel, "a level")?);
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_test_vectors_score_writes_the_pages_bytes() {
        let text = include_str!("../../../../assets/music/scores/test-vector.score");
        let s = parse(text).unwrap();
        assert!(s.warnings.is_empty(), "{:?}", s.warnings);
        let bytes = to_stream(&s).unwrap();
        assert_eq!(bytes.len(), 81);
        assert_eq!(&bytes[..4], b"GMS2");
        assert_eq!(bytes[30], 9, "nine events");
    }

    #[test]
    fn the_scores_tokens_read_as_the_composers_parser_reads_them() {
        assert_eq!(parse_pitch("C4"), Ok(60));
        assert_eq!(parse_pitch("F#4"), Ok(66));
        assert_eq!(parse_pitch("Bb3"), Ok(58));
        assert_eq!(parse_pitch("C-1"), Ok(0));
        assert!(parse_pitch("H4").is_err() && parse_pitch("C44").is_err());
        assert_eq!(
            strip_comment("vln | F#4 A4 | # a comment"),
            "vln | F#4 A4 | "
        );
        let t = token("A5:9/2~.+").unwrap();
        assert_eq!(
            (t.what, t.units, t.tie, t.short, t.notch),
            ("A5", Some("9/2"), true, true, 8)
        );
        assert_eq!(token("[D3 A3]:3").unwrap().what, "[D3 A3]");
        assert!(token("D3:").is_none() && token("D3x").is_none() && token("[]").is_none());
        let bad = "piece x\nmetre 6/8\nunit 1/8\ntrack h harp base\n== A 1\nh | D3:5 |\n";
        assert_eq!(parse(bad).unwrap_err(), "h bar 1: 5 units, the bar has 6");
    }
}
