//! Effect recipes (FEEL.md 4, LOOK.md 13.14, CONTENT.md 3): what each beat of an ability
//! draws, as `assets/content/fx.toml` writes it and the bundle's manifest carries it. A
//! recipe is a key and its beats; a beat is its layers, drawn in order; a layer is one
//! shape of the effects' small vocabulary, anchored somewhere, in tones of an ink, with
//! sizes that are terms of the row's own numbers and of the beat's own time.
//!
//! One reading for everybody: the content check (`gm_content::fx`) and the client's
//! interpreter (`gm-client`'s `fx`) both read a layer with [`Layer::parse`] and a term with
//! [`Term::parse`], so what the check accepts is what the client draws. A layer travels as
//! its fields in text (a name and a value each), as the table has them: a client reads
//! what it knows of a newer table, layer by layer.
//!
//! The arithmetic of a term is fixed here, to the order of its operations, because the
//! recipes of the verbs (`verb/<verb>`, what a row that names no recipe is drawn by) draw
//! what the client drew before the effects were content, to the bit.

/// The beats a recipe may dress: the sound's eighteen (`crate::sound::Beat`, the same
/// moments by the same names) and `stands`, an area on the floor while it is there, which
/// has a look and no sound of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Beat {
    Windup,
    Strike,
    Recovery,
    Cast,
    Release,
    Travel,
    Impact,
    ImpactBody,
    Hit,
    Caught,
    Mark,
    Pulse,
    Ends,
    Cut,
    Refused,
    Open,
    Parried,
    Whiff,
    Stands,
}

pub const BEATS: usize = 19;

/// What a beat's layers stand on and take their numbers from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Subject {
    /// A body acting: its feet, its facing, its pose; a blow's reach, arc and times.
    Body,
    /// A bolt in flight: its place, its way, its size and speed.
    Bolt,
    /// Where a bolt ended or an area lies: its place and its size.
    Place,
    /// Where a blow landed.
    Hit,
}

impl Beat {
    pub const ALL: [Beat; BEATS] = [
        Beat::Windup,
        Beat::Strike,
        Beat::Recovery,
        Beat::Cast,
        Beat::Release,
        Beat::Travel,
        Beat::Impact,
        Beat::ImpactBody,
        Beat::Hit,
        Beat::Caught,
        Beat::Mark,
        Beat::Pulse,
        Beat::Ends,
        Beat::Cut,
        Beat::Refused,
        Beat::Open,
        Beat::Parried,
        Beat::Whiff,
        Beat::Stands,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Beat::Windup => "windup",
            Beat::Strike => "strike",
            Beat::Recovery => "recovery",
            Beat::Cast => "cast",
            Beat::Release => "release",
            Beat::Travel => "travel",
            Beat::Impact => "impact",
            Beat::ImpactBody => "impact_body",
            Beat::Hit => "hit",
            Beat::Caught => "caught",
            Beat::Mark => "mark",
            Beat::Pulse => "pulse",
            Beat::Ends => "ends",
            Beat::Cut => "cut",
            Beat::Refused => "refused",
            Beat::Open => "open",
            Beat::Parried => "parried",
            Beat::Whiff => "whiff",
            Beat::Stands => "stands",
        }
    }

    pub fn named(name: &str) -> Option<Beat> {
        Beat::ALL.into_iter().find(|b| b.name() == name)
    }

    /// Whether the beat's look lasts as long as what it dresses (a wind-up while it winds
    /// up, a cast while it is cast, a bolt while it flies, an area while it lies, a mark
    /// while it holds, a guard while it is up): drawn anew each frame from what is there,
    /// with no time of its own to say. The others are moments: made on their tick, they
    /// stay for the time the beat says (`lasts`).
    pub fn lasting(self) -> bool {
        matches!(
            self,
            Beat::Windup
                | Beat::Recovery
                | Beat::Cast
                | Beat::Travel
                | Beat::Mark
                | Beat::Open
                | Beat::Stands
        )
    }

    /// What the beat's layers stand on.
    pub fn subject(self) -> Subject {
        match self {
            Beat::Travel => Subject::Bolt,
            Beat::Release | Beat::Impact | Beat::ImpactBody | Beat::Stands => Subject::Place,
            Beat::Hit | Beat::Caught => Subject::Hit,
            _ => Subject::Body,
        }
    }

    /// Whether it is a moment of what stays a while, on a body (a status) or at a place (an
    /// area): each of its pulses, and its end.
    pub fn of_a_stay(self) -> bool {
        matches!(self, Beat::Pulse | Beat::Ends)
    }

    /// Whether it is a beat of a blow: its wind-up, its strike, its recovery.
    pub fn of_a_blow(self) -> bool {
        matches!(self, Beat::Windup | Beat::Strike | Beat::Recovery)
    }

    /// Whether what the beat dresses has a reach and an arc of its own, about a facing: a
    /// blow (its wedge), and an area where it lies (a cone's length and angle about the
    /// way it was cast; a disc's radius, all round). A blow turned aside has its answer's.
    pub fn has_an_arc(self) -> bool {
        self.of_a_blow() || self.subject() == Subject::Place || self == Beat::Parried
    }

    /// The beat's own span, when the row gives it one: what a ramp runs over that names no
    /// other (a wind-up's ramps over the wind-up, a cast's over the cast). A moment's is
    /// its `lasts`.
    pub fn span(self) -> Option<Unit> {
        match self {
            Beat::Windup => Some(Unit::Windup),
            Beat::Cast => Some(Unit::Cast),
            _ => None,
        }
    }
}

/// The row's own numbers a term may scale by: a blow's reach (and an area's: how far it
/// goes from where it lies, a cone's length, a disc's radius), a bolt's or an area's
/// radius, a bolt's speed, and the row's times in seconds (its wind-up, its active window,
/// `sweep`, the least a blade is seen to pass in: the active window and no less than
/// [`SWEEP_SECS`], its cast, and how long an area waits before it strikes).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Unit {
    One,
    Reach,
    Radius,
    Speed,
    Windup,
    Active,
    Sweep,
    Cast,
    /// How long after an area is laid it strikes (the row's `delay_ms`).
    Delay,
}

/// A blade passes in at least this long, however short the active window (three frames
/// would not be seen).
pub const SWEEP_SECS: f32 = 0.10;
/// The least span a ramp runs over: a wind-up of no time is full at once.
pub const LEAST_SPAN: f32 = 0.02;

impl Unit {
    pub const NAMED: [Unit; 8] = [
        Unit::Reach,
        Unit::Radius,
        Unit::Speed,
        Unit::Windup,
        Unit::Active,
        Unit::Sweep,
        Unit::Cast,
        Unit::Delay,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Unit::One => "",
            Unit::Reach => "reach",
            Unit::Radius => "radius",
            Unit::Speed => "speed",
            Unit::Windup => "windup",
            Unit::Active => "active",
            Unit::Sweep => "sweep",
            Unit::Cast => "cast",
            Unit::Delay => "delay",
        }
    }

    pub fn named(name: &str) -> Option<Unit> {
        Unit::NAMED.into_iter().find(|u| u.name() == name)
    }

    /// Whether it is one of the row's times.
    pub fn is_time(self) -> bool {
        matches!(
            self,
            Unit::Windup | Unit::Active | Unit::Sweep | Unit::Cast | Unit::Delay
        )
    }

    /// Whether a beat's subject has this number.
    pub fn of(self, beat: Beat) -> bool {
        match self {
            Unit::One => true,
            Unit::Reach => beat.has_an_arc(),
            Unit::Windup | Unit::Active | Unit::Sweep => beat.of_a_blow(),
            Unit::Cast => matches!(beat, Beat::Cast | Beat::Cut),
            Unit::Delay => matches!(beat, Beat::Release | Beat::Stands) || beat.of_a_stay(),
            Unit::Radius => {
                matches!(beat.subject(), Subject::Bolt | Subject::Place) || beat.of_a_stay()
            }
            Unit::Speed => beat.subject() == Subject::Bolt,
        }
    }
}

/// The row's own numbers, as the frame gives them for the thing a beat dresses; what the
/// thing has none of is 0. An area's `reach` is how far it goes from where it lies and its
/// `arc_deg` its cone's whole angle (360 for a disc).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    pub reach: f32,
    pub arc_deg: f32,
    pub radius: f32,
    pub speed: f32,
    pub windup: f32,
    pub active: f32,
    pub cast: f32,
    pub delay: f32,
}

impl Row {
    pub fn of(&self, unit: Unit) -> f32 {
        match unit {
            Unit::One => 1.0,
            Unit::Reach => self.reach,
            Unit::Radius => self.radius,
            Unit::Speed => self.speed,
            Unit::Windup => self.windup,
            Unit::Active => self.active,
            Unit::Sweep => self.active.max(SWEEP_SECS),
            Unit::Cast => self.cast,
            Unit::Delay => self.delay,
        }
    }
}

/// How a ramp goes from its first value to its second over its span (SORCERESS-KIT.md
/// 0.6): evenly, slow then fast, fast then slow.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Curve {
    #[default]
    Lin,
    In,
    Out,
    /// Up fast, then down: from nothing to the first value over the first quarter of the
    /// span (`out`), then from the first value to the second over the rest (`in`).
    Flare,
}

impl Curve {
    pub const ALL: [Curve; 4] = [Curve::Lin, Curve::In, Curve::Out, Curve::Flare];

    pub fn name(self) -> &'static str {
        match self {
            Curve::Lin => "lin",
            Curve::In => "in",
            Curve::Out => "out",
            Curve::Flare => "flare",
        }
    }

    pub fn named(name: &str) -> Option<Curve> {
        Curve::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The share of the way at `p` of the span, 0 to 1.
    pub fn at(self, p: f32) -> f32 {
        match self {
            Curve::Lin => p,
            Curve::In => p * p,
            Curve::Out => 1.0 - (1.0 - p) * (1.0 - p),
            // (Of the second part; `Term::at` makes the first.)
            Curve::Flare => {
                let q = ((p - 0.25) / 0.75).max(0.0);
                q * q
            }
        }
    }
}

/// A quantity: a number of units, or so many times one of the row's own numbers, which
/// may be taken as no less than `least` first.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Qty {
    pub k: f32,
    pub unit: Unit,
    pub least: Option<f32>,
}

impl Qty {
    pub const fn units(k: f32) -> Qty {
        Qty {
            k,
            unit: Unit::One,
            least: None,
        }
    }

    fn is_nothing(&self) -> bool {
        self.unit == Unit::One && self.k == 0.0
    }

    pub fn of(&self, row: &Row) -> f32 {
        if self.unit == Unit::One {
            return self.k;
        }
        let x = row.of(self.unit);
        self.least.map_or(x, |least| x.max(least)) * self.k
    }
}

/// How long: seconds, or one of the row's times.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Span {
    /// The beat's own span (`Beat::span`, or a moment's `lasts`).
    Own,
    Secs(f32),
    Of(Unit),
}

impl Span {
    fn of(self, row: &Row, own: f32) -> f32 {
        match self {
            Span::Own => own,
            Span::Secs(s) => s,
            Span::Of(unit) => row.of(unit),
        }
    }
}

/// A term: a value of a layer, which may change over the beat. As the kits write one
/// (SORCERESS-KIT.md 0.6: "a -> b curve over T"):
///
/// ```text
/// [C +] A [-> B] [lin|in|out] [over SPAN] [after SPAN] [loop RATE] [limit LO HI]
/// A, B:  NUMBER | [NUMBER x] UNIT [least NUMBER]      UNIT: reach radius speed windup active sweep cast delay
/// SPAN:  SECONDS | windup | active | sweep | cast | delay
/// ```
///
/// Its value: with no `->`, `A`; else `A * (1 - p) + B * p`, where `p` is the curve of
/// how far the beat's time has come through the span (`(t - after) / over`, held to 0..1;
/// with no `over`, the beat's own span), or with `loop` the fraction of `t * RATE`, round
/// and round. A side that is 0 is left out of the sum (so `0 -> B` is `B * p` and `A -> 0`
/// is `A * (1 - p)`, to the bit). Then `C` is added, then the whole is held within `limit`.
/// A quantity of a row's number is that number (no less than `least`) times its factor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Term {
    pub plus: f32,
    pub a: Qty,
    pub b: Option<Qty>,
    pub curve: Curve,
    pub over: Span,
    pub after: Option<Span>,
    /// Loops a second; 0: no loop.
    pub rate: f32,
    pub limit: Option<(f32, f32)>,
    /// `flicker`: times a flame's flicker, ten a second, each copy out of step with the
    /// next (SORCERESS-KIT.md 0.6).
    pub flicker: bool,
    /// `along`: the ramp runs along a swept arc, from its tail to its leading edge, not
    /// over time.
    pub along: bool,
}

impl Term {
    pub const fn constant(v: f32) -> Term {
        Term {
            plus: 0.0,
            a: Qty::units(v),
            b: None,
            curve: Curve::Lin,
            over: Span::Own,
            after: None,
            rate: 0.0,
            limit: None,
            flicker: false,
            along: false,
        }
    }

    /// A flame's flicker for the copy `k` at the beat's time `t`: 0.6 to 1.
    pub fn flickers(t: f32, k: u8) -> f32 {
        0.80 + 0.20 * (std::f32::consts::TAU * 10.0 * t + 2.4 * k as f32).sin()
    }

    /// Its value at a place `u` along a swept arc (0 its tail, 1 its leading edge) for a
    /// term that runs `along`; else its value at the beat's time.
    pub fn along(&self, row: &Row, t: f32, own: f32, u: f32) -> f32 {
        match (&self.b, self.along) {
            (Some(b), true) => self.a.of(row) * (1.0 - u) + b.of(row) * u + self.plus,
            _ => self.at(row, t, own),
        }
    }

    /// Whether it is the same at every moment.
    pub fn is_constant(&self) -> bool {
        self.b.is_none()
    }

    /// How far through its span the term is at the beat's time `t`: 0 to 1, by its curve.
    pub fn progress(&self, row: &Row, t: f32, own: f32) -> f32 {
        let p = if self.rate > 0.0 {
            (t * self.rate).fract()
        } else {
            let since = match self.after {
                Some(after) => t - after.of(row, own),
                None => t,
            };
            (since / self.over.of(row, own).max(LEAST_SPAN)).clamp(0.0, 1.0)
        };
        self.curve.at(p)
    }

    /// Its value at the beat's time `t` (seconds), for the row's numbers; `own` is the
    /// beat's own span in seconds.
    pub fn at(&self, row: &Row, t: f32, own: f32) -> f32 {
        let mut v = match &self.b {
            None => self.a.of(row),
            Some(b) => {
                let p = self.progress(row, t, own);
                if self.curve == Curve::Flare {
                    // Up to the first value in the first quarter, then on to the second.
                    let first = match self.rate > 0.0 {
                        true => (t * self.rate).fract(),
                        false => (t / self.over.of(row, own).max(LEAST_SPAN)).clamp(0.0, 1.0),
                    };
                    let up = Curve::Out.at((first / 0.25).min(1.0));
                    self.a.of(row) * up * (1.0 - p) + b.of(row) * p
                } else if self.a.is_nothing() {
                    b.of(row) * p
                } else if b.is_nothing() {
                    self.a.of(row) * (1.0 - p)
                } else {
                    self.a.of(row) * (1.0 - p) + b.of(row) * p
                }
            }
        };
        if self.plus != 0.0 {
            v += self.plus;
        }
        if let Some((lo, hi)) = self.limit {
            v = v.clamp(lo, hi);
        }
        v
    }

    /// The units and times of the row it reads.
    pub fn units(&self) -> Vec<Unit> {
        let mut units = vec![self.a.unit];
        units.extend(self.b.map(|b| b.unit));
        for span in [Some(self.over), self.after].into_iter().flatten() {
            if let Span::Of(unit) = span {
                units.push(unit);
            }
        }
        units.retain(|u| *u != Unit::One);
        units
    }

    /// Whether it needs a span of its own to run over: a ramp that names neither `over`
    /// nor `loop`.
    pub fn runs_over_the_beat(&self) -> bool {
        self.b.is_some() && self.rate == 0.0 && self.over == Span::Own && !self.along
    }

    /// The least and the most it can be for row numbers within `0..=most` (a bound for the
    /// check, not the interpreter's arithmetic).
    pub fn bounds(&self, most: f32) -> (f32, f32) {
        let of = |q: &Qty| -> (f32, f32) {
            if q.unit == Unit::One {
                return (q.k, q.k);
            }
            let lo = q.least.unwrap_or(0.0).max(0.0) * q.k;
            let hi = most.max(q.least.unwrap_or(0.0)) * q.k;
            (lo.min(hi), lo.max(hi))
        };
        let (mut lo, mut hi) = of(&self.a);
        if let Some(b) = &self.b {
            let (blo, bhi) = of(b);
            (lo, hi) = (lo.min(blo), hi.max(bhi));
        }
        (lo, hi) = (lo + self.plus, hi + self.plus);
        if let Some((l, h)) = self.limit {
            (lo, hi) = (lo.clamp(l, h), hi.clamp(l, h));
        }
        (lo, hi)
    }

    /// A term read from its text.
    pub fn parse(text: &str) -> Result<Term, Problem> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let number = |w: Option<&&str>| -> Result<f32, Problem> {
            let w = w.ok_or(Problem::Ends)?;
            w.parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| Problem::Word(w.to_string()))
        };
        let mut i = 0;
        let mut term = Term::constant(0.0);
        if words.get(1) == Some(&"+") {
            term.plus = number(words.first())?;
            i = 2;
        }
        let qty = |i: &mut usize| -> Result<Qty, Problem> {
            let w = *words.get(*i).ok_or(Problem::Ends)?;
            let mut q = match Unit::named(w) {
                Some(unit) => Qty {
                    k: 1.0,
                    unit,
                    least: None,
                },
                None => {
                    let k = number(Some(&w))?;
                    if words.get(*i + 1) == Some(&"x") {
                        *i += 2;
                        let u = *words.get(*i).ok_or(Problem::Ends)?;
                        let unit = Unit::named(u).ok_or_else(|| Problem::Word(u.to_string()))?;
                        Qty {
                            k,
                            unit,
                            least: None,
                        }
                    } else {
                        Qty::units(k)
                    }
                }
            };
            *i += 1;
            if words.get(*i) == Some(&"least") {
                if q.unit == Unit::One {
                    return Err(Problem::Word("least".to_string()));
                }
                q.least = Some(number(words.get(*i + 1))?);
                *i += 2;
            }
            Ok(q)
        };
        term.a = qty(&mut i)?;
        if words.get(i) == Some(&"->") {
            i += 1;
            term.b = Some(qty(&mut i)?);
        }
        let span = |w: Option<&&str>| -> Result<Span, Problem> {
            let w = w.ok_or(Problem::Ends)?;
            match Unit::named(w) {
                Some(unit) if unit.is_time() => Ok(Span::Of(unit)),
                Some(_) => Err(Problem::Word(w.to_string())),
                None => match number(Some(w))? {
                    s if s > 0.0 => Ok(Span::Secs(s)),
                    _ => Err(Problem::Word(w.to_string())),
                },
            }
        };
        while let Some(w) = words.get(i) {
            match *w {
                "over" => (term.over, i) = (span(words.get(i + 1))?, i + 2),
                "after" => (term.after, i) = (Some(span(words.get(i + 1))?), i + 2),
                "loop" => match number(words.get(i + 1))? {
                    rate if rate > 0.0 => (term.rate, i) = (rate, i + 2),
                    _ => return Err(Problem::Word(words[i + 1].to_string())),
                },
                "limit" => {
                    let (lo, hi) = (number(words.get(i + 1))?, number(words.get(i + 2))?);
                    if lo > hi {
                        return Err(Problem::Word(words[i + 2].to_string()));
                    }
                    (term.limit, i) = (Some((lo, hi)), i + 3);
                }
                "flicker" => (term.flicker, i) = (true, i + 1),
                "along" => (term.along, i) = (true, i + 1),
                w => match Curve::named(w) {
                    Some(curve) => (term.curve, i) = (curve, i + 1),
                    None => return Err(Problem::Word(w.to_string())),
                },
            }
        }
        // (A curve, a span, a delay and a loop are a ramp's.)
        let ramps = term.curve != Curve::Lin
            || term.over != Span::Own
            || term.after.is_some()
            || term.rate > 0.0;
        if term.b.is_none() && (ramps || term.along) {
            return Err(Problem::NoRamp);
        }
        Ok(term)
    }
}

/// What is wrong with a term or a layer, for the check's sentence.
#[derive(Clone, Debug, PartialEq)]
pub enum Problem {
    /// A term ends where a number, a unit or a span must follow.
    Ends,
    /// A word a term does not have there.
    Word(String),
    /// A curve, `over`, `after` or `loop` on a value that does not change (no `->`).
    NoRamp,
    /// A field the shape does not take.
    Field(String),
    /// A field said twice.
    Twice(String),
    /// A field the shape needs.
    Missing(&'static str),
    /// A field's value is not what the field takes: the field, the value, what it takes.
    Value(&'static str, String, &'static str),
    /// A value out of its range: the field, the value, the range in words.
    Range(&'static str, f32, &'static str),
    /// Two fields that cannot both be said.
    Both(&'static str, &'static str),
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let terms = "a term is `[C +] A [-> B] [lin|in|out] [over SPAN] [after SPAN] [loop \
                     RATE] [limit LO HI]`";
        match self {
            Problem::Ends => write!(
                f,
                "a term ends where a number, a unit or a span must follow ({terms})"
            ),
            Problem::Word(w) => write!(
                f,
                "`{w}` is not what a term has there ({terms}; the units: {}; the curves: {})",
                Unit::NAMED.map(Unit::name).join(", "),
                Curve::ALL.map(Curve::name).join(", ")
            ),
            Problem::NoRamp => write!(
                f,
                "a curve, `over`, `after` or `loop` is said of a value that does not change (no `->`)"
            ),
            Problem::Field(name) => write!(f, "`{name}` is no field of this shape"),
            Problem::Twice(name) => write!(f, "`{name}` is said twice"),
            Problem::Missing(name) => write!(f, "no `{name}`, which this shape needs"),
            Problem::Value(name, value, takes) => write!(f, "{name} `{value}` is not {takes}"),
            Problem::Range(name, value, range) => write!(f, "{name} {value} is not {range}"),
            Problem::Both(a, b) => write!(f, "`{a}` and `{b}` cannot both be said"),
        }
    }
}

/// The shapes a layer may be: the effects' vocabulary (LOOK.md 13.14). Each is unlit,
/// coloured, see-through triangles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Shape {
    /// A flat piece of ring on the floor.
    Sector,
    /// A band standing on an arc.
    Band,
    /// The two straight sides of the row's arc, as lines on the floor.
    Edges,
    /// A wall standing on a circle.
    Wall,
    /// A diamond facing the eye, bright in the middle.
    Glint,
    /// A bolt's streak, back along its way: never longer than it has flown.
    Trail,
    /// Streaks out from a point, in the plane facing the eye.
    Rays,
    /// A flame: a triangle facing the eye, its base one colour and its tip another, over a
    /// darker copy of itself a quarter larger (SORCERESS-KIT.md 0.5).
    Tongue,
    /// A ring facing the eye, of `n` streaks end to end; some may be left out.
    Ring,
    /// So many particles, each born at the anchor in its turn and flying its own way out
    /// of it (inside the row's arc, or all round), for a life of its own.
    Particles,
    /// A picture facing the eye, see-through, that flashes: what stands for the ability shown
    /// large over the body that used it (a shield).
    Emblem,
    /// What a swung weapon leaves in the air: a ribbon through where its head has been in the
    /// last `life` seconds, as the pose had it in each frame, thinning and fading with its age.
    Swath,
    /// No triangles: the acting body itself is drawn in the ink while the beat lasts, as much
    /// as `alpha` and `fade` say (`tinted`): what a state does to the look of who is in it.
    Tint,
    /// Lightning from whoever struck to where his blow landed: `n` broken streaks (a `bolt`'s)
    /// from the striker's chest to the anchor, `half` either side. None where the frame does
    /// not know the striker.
    Link,
    /// A thin moon of light, its horns laid back, bulging the way its anchor goes (a bolt's way,
    /// else the body's facing): what a cut leaves in the air, or the cut itself in flight.
    Crescent,
    /// A knife, its handle in the first colour and its blade in the second: turning end over
    /// end about its middle along its way (`spin`), or, without, its point at the anchor, stuck
    /// there the way it came.
    Knife,
    /// An arrow or a crossbow's bolt: a shaft in the first colour, three vanes in the second and
    /// a head in the first ink's edge tone (its steel). Flying (`at = "bolt"`) its point is at
    /// the anchor and it lies along its way; else it is stuck there the way it came, and one
    /// stuck in a body goes with that body. `width` how far its vanes stand out; `sway` the
    /// degrees it quivers by when stuck and how many times a second, dying away.
    Arrow,
    /// The outline of the acting body as it stood when the beat was made, facing the eye, its
    /// inside in the first colour and its edge in the second: what a quick body leaves behind.
    Ghost,
    /// A cut: a thin line across the anchor, pointed at both ends and facing the eye, along the
    /// way the weapon that struck there was moving (across the blow's own way where nobody
    /// knows), its glow in the first colour and its heart in the second.
    Cut,
}

/// What an emblem shows: each a flat mesh of the client's (`fx/emblem.rs`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Picture {
    /// A knight's shield: its field in the first colour, its rim and boss in the second.
    #[default]
    Shield,
    /// A tiger's head seen from the front, its jaws open: its coat in the first colour (what is
    /// dark of it a shade of the same), what is white of it and its outline in the second.
    Tiger,
    /// A boot in profile, its toe to the left, with one wing at the ankle: its leather in the
    /// first colour, the wing, its outline and the streaks behind it in the second.
    Boot,
    /// A round seal with a mouth sewn shut across it: its field in the first colour (the mouth a
    /// dark shade of the same), its rim, the lips and the thread in the second.
    Seal,
    /// A war banner on its pole, blown out to the right and cut in two tails: the cloth in the
    /// first colour, its device, its hem and the pole in the second.
    Banner,
    /// An angry flame of five points: its body in the first colour, its heart and the slant of
    /// its two eyes in the second.
    Wrath,
}

impl Picture {
    pub const ALL: [Picture; 6] = [
        Picture::Shield,
        Picture::Tiger,
        Picture::Boot,
        Picture::Seal,
        Picture::Banner,
        Picture::Wrath,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Picture::Shield => "shield",
            Picture::Tiger => "tiger",
            Picture::Boot => "boot",
            Picture::Seal => "seal",
            Picture::Banner => "banner",
            Picture::Wrath => "wrath",
        }
    }

    pub fn named(name: &str) -> Option<Picture> {
        Picture::ALL.into_iter().find(|p| p.name() == name)
    }
}

/// What each particle of a layer is drawn as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Each {
    /// A diamond facing the eye, `r` across and `length` long (as long as across without),
    /// turning: a mote, a crystal.
    #[default]
    Mote,
    /// A thin diamond lying along its way, `length` long and `r` across at its waist, its
    /// tail in the first colour and its head in the second: a shard, a spark, a drop.
    Shard,
    /// A soft six-sided round facing the eye, the first colour in its middle and the
    /// second at its rim: a puff of mist, of smoke, of dust.
    Puff,
    /// A spike standing in the ground: from where its way begins, `r` either side there, to
    /// a point at `out` less `fall` along it (it sinks back the way it came); one half of it
    /// in the shade. The foot in the first colour, the tip in the second.
    Spike,
    /// A broken streak along its way, `length` long and `r` either side, bent at random at
    /// its joints and with one fork; bent another way every `BOLT_LAG`: a spark's arc. Its
    /// tail in the first colour, its head in the second.
    Bolt,
    /// An arrow `length` long and `r` either side at its shaft, lying the way it flies: the
    /// shaft in the first colour, the fletching at its tail in the second. One that comes in
    /// to where its way begins (`out` runs down to 0) and stays there stands stuck as it fell.
    Arrow,
    /// A living stalk grown out of the ground along its way, `out` less `fall` long, `r` either
    /// side at its foot and thin at its tip, winding round its way once every `length` units at
    /// the distance `coil` says, with leaves: a vine, a tendril round what stands there. The
    /// stalk in the first colour, its tip and the leaves in the second.
    Vine,
    /// A cane of a briar: a vine's stalk with thorns standing off it all along and few leaves.
    /// The wood in the first colour (its thorns paler), the tip and the leaves in the second.
    Briar,
    /// A tongue of flame lying along its way: broad near its foot, `r` either side, and
    /// running out to a point `length` before it. Its heart in the first colour, its edge in
    /// the second.
    Flame,
    /// A crystal grown out of the ground along its way as a spike is (`out` less `fall` of it
    /// is out): a five-sided prism, `r` from its middle to its corners, to a point over its
    /// upper third, each facet lit by the way it faces. The foot in the first colour, the
    /// point in the second.
    Crystal,
    /// A broken slab of rock standing upright, `length` tall and `r` either side, its broad face
    /// to the layer's middle, wherever along its way it is; what of it is under the ground its
    /// way begins at is not seen. Its faces lit by the way they face, foot and top as above.
    Slab,
    /// A streak of wind: a ribbon through where it has itself been in the last `WISP_SECS`, `r`
    /// either side at its broadest and thin at both ends, so that one whose way turns
    /// (`swirl`) is bent as it flew. Its tail in the first colour, its head in the second.
    Wisp,
    /// A lump of rock in the air, `r` from its middle to its corners, tumbling end over end
    /// (`spin`): no two alike, its faces between the two colours and lit by the way they face.
    Rock,
    /// A splinter of something hard, as far as `length` either way along its own axis (`r`
    /// without) and `r` across, tumbling: eight faces, coloured and lit as a rock's. Gravel,
    /// broken ice.
    Chip,
    /// A rose's thorn from where its way begins, `r` either side at its round foot, to a point at
    /// `out` less `fall` along it, bent up by `length` (`spin` rolls it about its way); one side
    /// of it in the shade. The foot in the first colour, the point in the second.
    Thorn,
    /// A chip of stone in the air, `r` from its middle to its farthest side, turning over as it
    /// goes (`spin`): a broken block, no two alike, each side lit by the way it faces from the
    /// second colour in the shade to the first in the light.
    Stone,
    /// A ball of smoke facing the eye, `r` across to its soft rim, lit from above: its crown in
    /// the first colour, its foot in the second. What is thick and has a body (a cloud, the
    /// smoke of a fire), where a `puff` is a thin haze of one tone.
    Billow,
}

impl Each {
    pub const ALL: [Each; 17] = [
        Each::Mote,
        Each::Shard,
        Each::Puff,
        Each::Spike,
        Each::Bolt,
        Each::Arrow,
        Each::Vine,
        Each::Briar,
        Each::Flame,
        Each::Crystal,
        Each::Slab,
        Each::Wisp,
        Each::Rock,
        Each::Chip,
        Each::Thorn,
        Each::Stone,
        Each::Billow,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Each::Mote => "mote",
            Each::Shard => "shard",
            Each::Puff => "puff",
            Each::Spike => "spike",
            Each::Bolt => "bolt",
            Each::Arrow => "arrow",
            Each::Vine => "vine",
            Each::Briar => "briar",
            Each::Flame => "flame",
            Each::Crystal => "crystal",
            Each::Slab => "slab",
            Each::Wisp => "wisp",
            Each::Rock => "rock",
            Each::Chip => "chip",
            Each::Thorn => "thorn",
            Each::Stone => "stone",
            Each::Billow => "billow",
        }
    }

    pub fn named(name: &str) -> Option<Each> {
        Each::ALL.into_iter().find(|e| e.name() == name)
    }

    /// The vertices one of them is drawn with (a crystal, a slab and a rock: the most, for the faces
    /// turned from the eye are left out).
    pub fn vertices(self) -> usize {
        match self {
            Each::Mote => 12,
            Each::Shard => 6,
            Each::Puff => 18,
            Each::Spike => 6,
            Each::Bolt => (BOLT_PARTS as usize + 2) * 6,
            Each::Arrow => 21,
            Each::Vine => (VINE_PARTS as usize + VINE_LEAVES as usize) * 6,
            Each::Briar => {
                (BRIAR_PARTS as usize + BRIAR_LEAVES as usize) * 6 + BRIAR_THORNS as usize * 3
            }
            Each::Flame => 12,
            Each::Crystal => 33,
            Each::Slab => 18,
            Each::Wisp => WISP_PARTS as usize * 6,
            Each::Rock => 42,
            Each::Chip => 12,
            Each::Thorn => THORN_PARTS as usize * 12 + 6,
            Each::Stone => 18,
            Each::Billow => 54,
        }
    }
}

impl Shape {
    pub const ALL: [Shape; 19] = [
        Shape::Sector,
        Shape::Band,
        Shape::Edges,
        Shape::Wall,
        Shape::Glint,
        Shape::Trail,
        Shape::Rays,
        Shape::Tongue,
        Shape::Ring,
        Shape::Particles,
        Shape::Emblem,
        Shape::Swath,
        Shape::Tint,
        Shape::Link,
        Shape::Crescent,
        Shape::Knife,
        Shape::Arrow,
        Shape::Ghost,
        Shape::Cut,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Shape::Sector => "sector",
            Shape::Band => "band",
            Shape::Edges => "edges",
            Shape::Wall => "wall",
            Shape::Glint => "glint",
            Shape::Trail => "trail",
            Shape::Rays => "rays",
            Shape::Tongue => "tongue",
            Shape::Ring => "ring",
            Shape::Particles => "particles",
            Shape::Emblem => "emblem",
            Shape::Swath => "swath",
            Shape::Tint => "tint",
            Shape::Link => "link",
            Shape::Crescent => "crescent",
            Shape::Knife => "knife",
            Shape::Arrow => "arrow",
            Shape::Ghost => "ghost",
            Shape::Cut => "cut",
        }
    }

    pub fn named(name: &str) -> Option<Shape> {
        Shape::ALL.into_iter().find(|s| s.name() == name)
    }

    /// The fields a layer of this shape may say besides those every layer may (`at`, `ink`,
    /// `alpha`, `fade`, `for`, `lift`), and whether it needs each.
    fn fields(self) -> &'static [(&'static str, bool)] {
        match self {
            Shape::Sector => &[
                ("arc", true),
                ("r", true),
                ("r0", false),
                ("width", false),
                ("sweep", false),
                ("taper", false),
                ("step", false),
                ("turn", false),
            ],
            Shape::Band => &[
                ("arc", true),
                ("r", true),
                ("z", true),
                ("sweep", false),
                ("taper", false),
                ("step", false),
                ("sweeps", false),
                ("tip", false),
                ("turn", false),
            ],
            Shape::Edges => &[("r", true), ("width", true)],
            Shape::Wall => &[("r", true), ("height", true)],
            Shape::Glint => &[
                ("r", true),
                ("n", false),
                ("round", false),
                ("out", false),
                ("turn", false),
                ("spin", false),
            ],
            Shape::Trail => &[("length", true), ("half", true), ("stays", false)],
            Shape::Rays => &[
                ("n", true),
                ("r", true),
                ("half", true),
                ("from", false),
                ("length", false),
                ("turn", false),
            ],
            Shape::Tongue => &[
                ("height", true),
                ("half", true),
                ("dark", false),
                ("lean", false),
                ("n", false),
                ("round", false),
                ("out", false),
                ("turn", false),
                ("spin", false),
            ],
            Shape::Ring => &[
                ("n", true),
                ("r", true),
                ("half", true),
                ("turn", false),
                ("skip", false),
            ],
            Shape::Particles => &[
                ("n", true),
                ("out", true),
                ("r", true),
                ("life", true),
                ("each", false),
                ("arc", false),
                ("pitch", false),
                ("born", false),
                ("again", false),
                ("fall", false),
                ("length", false),
                ("spin", false),
                ("vary", false),
                ("seed", false),
                ("base", false),
                ("spread", false),
                ("toward", false),
                ("after", false),
                ("every", false),
                ("coil", false),
                ("sway", false),
                ("swirl", false),
                ("behind", false),
                ("way", false),
                ("clear", false),
                ("sudden", false),
            ],
            Shape::Emblem => &[
                ("picture", true),
                ("r", true),
                ("out", false),
                ("ahead", false),
                ("height", false),
                ("flash", false),
                ("apart", false),
            ],
            Shape::Swath => &[
                ("life", true),
                ("half", true),
                ("from", false),
                ("lead", false),
                ("narrows", false),
                ("cools", false),
                ("pointed", false),
                ("root", false),
                ("slim", false),
                ("keen", false),
                ("swells", false),
            ],
            Shape::Cut => &[
                ("length", true),
                ("half", true),
                ("out", false),
                ("turn", false),
                ("sweep", false),
            ],
            Shape::Tint => &[("thin", false)],
            Shape::Ghost => &[],
            Shape::Link => &[
                ("n", true),
                ("half", true),
                ("seed", false),
                ("stays", false),
            ],
            Shape::Crescent => &[
                ("r", true),
                ("half", true),
                ("length", false),
                ("turn", false),
                ("lean", false),
                ("sweep", false),
            ],
            Shape::Knife => &[("length", true), ("half", true), ("spin", false)],
            Shape::Arrow => &[
                ("length", true),
                ("half", true),
                ("width", false),
                ("sway", false),
            ],
        }
    }

    /// Whether the shape is drawn about the row's own arc, which a blow and an area have.
    pub fn needs_the_row_s_arc(self) -> bool {
        self == Shape::Edges
    }
}

/// Where a layer stands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Anchor {
    /// The acting body's feet.
    Feet,
    /// Its chest: where a blade passes.
    Chest,
    /// Over its head, 66 units up: where a mark on a body hangs.
    Over,
    /// Its eye, 46 units over its feet: where the zone measures an arc from.
    Eye,
    /// Where its bolts begin: the eye and 16 forward, 4 right, 2 down.
    Spawn,
    /// Its left and its right palm, as its pose has them (the `prop_l` and `prop_r`
    /// pivots).
    PalmL,
    PalmR,
    /// Between its two palms, as its pose has them: where both hands hold one thing out
    /// (a staff level before the chest), and what leaves the body from there.
    Hands,
    /// The far end of what its right hand holds, as its pose has it: a hammer's head,
    /// whatever its length.
    Tip,
    /// A point of the table (`[[point]]`): of what a hand holds, as the pose has it.
    Point(String),
    /// A bolt's place now.
    Bolt,
    /// Where a bolt ended, or where an area lies.
    Impact,
    /// Where a blow landed.
    Hit,
}

/// How far over a body's feet its eye is, and over its head a mark hangs.
pub const EYE_UP: f32 = 46.0;
pub const OVER_UP: f32 = 66.0;
/// Where a body's bolts begin, from its eye: forward, left, up (`resolve_origin`).
pub const SPAWN_OFF: [f32; 3] = [16.0, -4.0, -2.0];

impl Anchor {
    pub const NAMED: [Anchor; 12] = [
        Anchor::Feet,
        Anchor::Chest,
        Anchor::Over,
        Anchor::Eye,
        Anchor::Spawn,
        Anchor::PalmL,
        Anchor::PalmR,
        Anchor::Hands,
        Anchor::Tip,
        Anchor::Bolt,
        Anchor::Impact,
        Anchor::Hit,
    ];

    pub fn name(&self) -> &str {
        match self {
            Anchor::Feet => "feet",
            Anchor::Chest => "chest",
            Anchor::Over => "over",
            Anchor::Eye => "eye",
            Anchor::Spawn => "spawn",
            Anchor::PalmL => "palm_l",
            Anchor::PalmR => "palm_r",
            Anchor::Hands => "hands",
            Anchor::Tip => "tip",
            Anchor::Point(key) => key,
            Anchor::Bolt => "bolt",
            Anchor::Impact => "impact",
            Anchor::Hit => "hit",
        }
    }

    /// An anchor by its name; a name that is none of the anchors' is a point's key.
    pub fn named(name: &str) -> Option<Anchor> {
        let found = Anchor::NAMED.into_iter().find(|a| a.name() == name);
        let key = |name: &str| {
            !name.is_empty()
                && name
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '/')
        };
        found.or_else(|| key(name).then(|| Anchor::Point(name.to_string())))
    }

    /// What has this anchor.
    pub fn subject(&self) -> Subject {
        match self {
            Anchor::Bolt => Subject::Bolt,
            Anchor::Impact => Subject::Place,
            Anchor::Hit => Subject::Hit,
            _ => Subject::Body,
        }
    }

    /// Whether it is read from the pose a body is drawn in.
    pub fn posed(&self) -> bool {
        matches!(
            self,
            Anchor::PalmL | Anchor::PalmR | Anchor::Hands | Anchor::Tip | Anchor::Point(_)
        )
    }
}

/// An ink's three tones (IDENTITY.md 2): the core, light and hot; the main ink; the edge,
/// dark.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Tone {
    Core,
    #[default]
    Main,
    Edge,
}

impl Tone {
    pub fn letter(self) -> &'static str {
        match self {
            Tone::Core => "C",
            Tone::Main => "M",
            Tone::Edge => "E",
        }
    }

    pub fn lettered(letter: &str) -> Option<Tone> {
        [Tone::Core, Tone::Main, Tone::Edge]
            .into_iter()
            .find(|t| t.letter() == letter)
    }
}

/// The inks that are chosen by what a layer is drawn for, not named: `side` (whose it is:
/// `side/own`, `side/ally`, `side/foe`), `intent` (an area that hurts or helps:
/// `intent/harm`, `intent/help`), `aspect` (the colour the client drew a damage in before
/// the identity: `aspect/<element>`, `aspect/steel` for a blow, `aspect/unknown` where the
/// ability is not known) and `element` (the identity's ink of the damage: its element's,
/// or its kind's for a blow).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Chosen {
    Side,
    Intent,
    Aspect,
    Element,
}

/// The elements and the kinds of a blow, as inks are named for them (`gm_core::vocab::
/// DamageType`'s names, in its order).
pub const DAMAGES: [&str; 9] = [
    "slash", "pierce", "blunt", "fire", "water", "grass", "electric", "ground", "air",
];
/// How many of `DAMAGES` are kinds of a blow, before the elements.
pub const KINDS: usize = 3;

impl Chosen {
    pub const ALL: [Chosen; 4] = [
        Chosen::Side,
        Chosen::Intent,
        Chosen::Aspect,
        Chosen::Element,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Chosen::Side => "side",
            Chosen::Intent => "intent",
            Chosen::Aspect => "aspect",
            Chosen::Element => "element",
        }
    }

    pub fn named(name: &str) -> Option<Chosen> {
        Chosen::ALL.into_iter().find(|c| c.name() == name)
    }

    /// The keys of the inks it chooses among, in the order of its cases (`Look::case`).
    pub fn inks(self) -> Vec<String> {
        match self {
            Chosen::Side => ["own", "ally", "foe"].map(|s| format!("side/{s}")).to_vec(),
            Chosen::Intent => ["harm", "help"].map(|s| format!("intent/{s}")).to_vec(),
            Chosen::Aspect => DAMAGES[KINDS..]
                .iter()
                .copied()
                .chain(["steel", "unknown"])
                .map(|s| format!("aspect/{s}"))
                .collect(),
            Chosen::Element => DAMAGES.map(str::to_string).to_vec(),
        }
    }
}

/// The ink a layer names: an ink of the table by its key, or one chosen by what the layer
/// is drawn for; and which of its tones.
#[derive(Clone, Debug, PartialEq)]
pub struct Ink {
    pub key: String,
    pub chosen: Option<Chosen>,
    pub tone: Tone,
}

impl Ink {
    /// `key`, `key.C`, `key.M` or `key.E`; without a letter the main tone.
    pub fn parse(text: &str) -> Option<Ink> {
        let (key, tone) = match text.rsplit_once('.') {
            Some((key, letter)) => (key, Tone::lettered(letter)?),
            None => (text, Tone::Main),
        };
        (!key.is_empty()).then(|| Ink {
            key: key.to_string(),
            chosen: Chosen::named(key),
            tone,
        })
    }
}

/// Whose a thing is: what `for` names, and what `side` chooses by.
pub const SIDES: [&str; 3] = ["own", "ally", "foe"];
/// Every side.
pub const EVERYBODY: u8 = 0b111;

/// The arc a sector or a band is drawn over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arc {
    /// The row's own arc, about the body's facing.
    Row,
    /// All round.
    Round,
}

/// What a ring's inner edge is: the centre, a radius of its own, or the outer radius less
/// a width (and no less than the centre).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Inner {
    Centre,
    Radius(Term),
    Width(Term),
}

/// The widest a floor shape may be drawn, the tallest a standing one, the longest a
/// moment lasts, and the most copies of one layer: bounds for the check. A size that is so
/// many times one of the row's numbers is checked with that number at `ROW_MOST` (the
/// rows' own check holds their numbers; this one holds a factor to sense).
pub const MAX_UNITS: f32 = 4096.0;
pub const ROW_MOST: f32 = 256.0;
/// The longest time a table says. A particle that lives so long lives as long as its beat
/// does: what stands while an area lies, or while a status is worn.
pub const MAX_LASTS: f32 = 30.0;
pub const MAX_COPIES: u8 = 64;
/// The most particles of one layer, and how long before now a particle is asked where it
/// was (what a shard lies along), in seconds.
pub const MAX_PARTICLES: u8 = 96;
pub const PARTICLE_LAG: f32 = 0.03;
/// The most flashes of an emblem, and how long one takes to come and to go, in seconds.
pub const MAX_FLASHES: usize = 4;
pub const FLASH_TIMES: (f32, f32) = (0.03, 0.13);
/// The straight parts of a `bolt` (its fork has two more), and how long it keeps a shape.
pub const BOLT_PARTS: u8 = 10;
pub const BOLT_LAG: f32 = 0.1;
/// The parts a `vine` is bent at, and its leaves.
pub const VINE_PARTS: u8 = 14;
pub const VINE_LEAVES: u8 = 4;
/// The same of a `briar`, and its thorns.
pub const BRIAR_PARTS: u8 = 8;
pub const BRIAR_LEAVES: u8 = 3;
pub const BRIAR_THORNS: u8 = 7;
/// How many pieces a thorn is drawn in from its foot to its point.
pub const THORN_PARTS: u8 = 4;
/// How many pieces a wisp is drawn in, and how far back along its own way it reaches, in
/// seconds.
pub const WISP_PARTS: u8 = 6;
pub const WISP_SECS: f32 = 0.16;

/// One layer of a beat, as read.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    pub shape: Shape,
    pub at: Anchor,
    /// Its first and second colour: a sector's inner and outer edge, a band's foot and
    /// top, a wall's, a streak's tail and head; a glint's is the first.
    pub ink: [Ink; 2],
    /// How much each covers, 0 to 1, before `fade` and `taper`.
    pub alpha: [f32; 2],
    /// Its strength over the beat: times both alphas.
    pub fade: Option<Term>,
    /// The sides it is drawn for, a bit each in `SIDES`' order.
    pub sides: u8,
    /// How far over its anchor it lies, and how far over that.
    pub lift: [f32; 2],
    pub arc: Arc,
    /// The share of the arc covered, from its right edge to its left.
    pub sweep: Option<Term>,
    pub r: Term,
    pub inner: Inner,
    /// A band's foot and top, over its anchor.
    pub z: [Term; 2],
    /// Along a swept arc, from its tail (0) to its leading edge (1): times `lo + hi * u * u`.
    pub taper: Option<[f32; 2]>,
    pub width: Term,
    pub height: Term,
    pub length: Term,
    pub half: Term,
    pub n: u8,
    /// Where a ray begins, as a share of its length from the middle.
    pub from: f32,
    /// How far the first ray, or the whole arc of a sector or a band, is turned leftward,
    /// in radians (the table says degrees).
    pub turn: f32,
    /// Degrees of arc one segment of a sector or a band covers: 7.5, or 15 for the large.
    pub step: f32,
    /// A band swept from its left edge to its right (`sweeps = "left"`).
    pub leftward: bool,
    /// Degrees over which a band thins to a point at each of its ends.
    pub tip: f32,
    /// Copies laid round their anchor on the floor (`round = "floor"`); else in the plane
    /// facing the eye.
    pub floor: bool,
    /// How far from the anchor each copy stands.
    pub out: Term,
    /// How fast the copies go round, in turns a second.
    pub spin: f32,
    /// How much a tongue's dark copy covers (its ink's edge tone); 0: none.
    pub dark: f32,
    /// Degrees a tongue leans away from its anchor.
    pub lean: f32,
    /// The pieces of a ring left out, a bit each.
    pub skip: u64,
    /// How far from its anchor it stands, in the body's frame: forward, left, up.
    pub off: [f32; 3],
    /// What each particle is drawn as.
    pub each: Each,
    /// The least and the most a particle's way rises over the level, in degrees.
    pub pitch: [f32; 2],
    /// How long the particles are born over, one after another, and how long each lives:
    /// seconds, or of the row's times.
    pub born: Term,
    pub life: Term,
    /// Born again every `born`, each time on another way: a stream while its beat lasts.
    pub again: bool,
    /// How long after the beat begins the first is born, in seconds.
    pub after: f32,
    /// With `again`, how long from one round of births to the next where it is not `born`
    /// itself: a burst of them, and then a wait. 0: `born`.
    pub every: f32,
    /// Gone at once where what its beat stands for ends, when all else of it thins away or
    /// sinks over the `ends`: what warns of a blast is not there in it.
    pub sudden: bool,
    /// Between which angles all their ways go, degrees left of the facing, wherever each
    /// begins (rain on a slant, a volley); without, each its own way out of the middle.
    pub toward: Option<[f32; 2]>,
    /// How far a particle has sunk under its way, over its life.
    pub fall: Term,
    /// The shares by which the particles differ, each by its lot: how far it flies, how
    /// large it is, how long it lives (0: all alike; 0.4: down to six tenths).
    pub vary: [f32; 3],
    /// What the lots are drawn by: another seed, other ways.
    pub seed: u16,
    /// How far from the anchor, level, each particle's way begins: the term's value at the
    /// moment of its birth, so that one that grows over the births is a ring running out.
    pub base: Term,
    /// `spread = "disc"`: they begin all over the round inside `base`, evenly and from the
    /// middle out in the order of their births; else (`rim`) at `base` itself.
    pub disc: bool,
    /// How far from its way a vine winds round it: at its foot, and from one winding up.
    pub coil: [f32; 2],
    /// How far a particle's way sways to and fro about where its way begins, in degrees, and
    /// how many times a second, each by its own lot: what stands in a wind.
    pub sway: [f32; 2],
    /// What an emblem shows, and when it flashes, in seconds of its beat (`MAX_FLASHES` at
    /// most). `r` is half its height, `out` how far it stands from its anchor toward the
    /// eye, `height` how far it has risen over it.
    pub picture: Picture,
    pub flash: Vec<f32>,
    /// How far an emblem has gone the way the body faces.
    pub ahead: Term,
    /// How far the pieces of a shield have come apart: 0 whole, a little cracked, 1 flown.
    pub apart: Term,
    /// How much of the player's own body a `tint` leaves out, a sieve one sees the world
    /// through: 0 none of it. Nobody else's body is thinned by a recipe.
    pub thin: Term,
    /// How far a particle's way, and the place it begins at, go round the anchor over its
    /// life, in degrees leftward: a spiral.
    pub swirl: f32,
    /// Of a bolt's flight (`travel`): each particle stays in the air where the bolt was as it
    /// was born, and lives on there when the bolt has ended (drops, smoke).
    pub behind: bool,
    /// Within so many units of the eye no particle of the layer is drawn, and half as far again
    /// it has come back to its own strength: what flies past the eye of a First Person caster is
    /// not seen as large as a door.
    pub clear: f32,
    /// How long a trail, or a `link` of a flight, stays in the air after its bolt has ended, in
    /// seconds, fading.
    pub stays: f32,
    /// How much of the weapon's way before the beat began a swath shows too, in seconds: a
    /// blow is fastest as its wind-up runs out. 0: none of it.
    pub lead: f32,
    /// How far a swath's inner side has drawn up to the head by the end of its life, as a
    /// share: 0 a ribbon as broad at its tail, 1 a crescent that ends in a point.
    pub narrows: f32,
    /// By which share of a swath's life the second colour has gone from its own tone to the
    /// ink's main one; from there it goes to the edge tone at the end. 0: it keeps its tone.
    pub cools: f32,
    /// Over which share of a swath's life its band grows from a point at the head to its whole
    /// breadth: what a thrust's point leaves. 0: whole from the head on.
    pub pointed: f32,
    /// Where on the pose a swath's inner side begins, when it is not the right palm: the heel of
    /// a blade that does not lie along its haft (`from` is then a share of the way from there).
    pub root: Option<Anchor>,
    /// The most of how far a swath's head has come from its tail that its depth and its band
    /// come to, as a share: a sweep just begun is a sliver that grows into a crescent and never
    /// a sheet. 0: no such bound.
    pub slim: f32,
    /// The share of a swath's depth beside its head that carries the head's light; what is
    /// further in is a faint sheet. 0: the light falls evenly all the way in.
    pub keen: f32,
    /// How much of the head's way from where a swath begins it takes to grow from a point to
    /// its whole breadth, in units: a broad one else begins with a square end. 0: none.
    pub swells: f32,
    /// Drawn only where the body's right hand holds nothing (`hand = "bare"`): what a beast's
    /// or a fist's blow shows where a weapon's would show its `swath`.
    pub bare: bool,
    /// The particles' forward is the way the weapon that struck was moving (`way = "blade"`).
    pub blade: bool,
}

impl Layer {
    /// A layer from its fields as the table has them: each a name and its value in text (a
    /// list's values joined by ` | `). The beat says which anchors and which of the row's
    /// numbers there are; `lasts` whether the beat has a span for a ramp that names none.
    pub fn parse(fields: &[(&str, &str)], beat: Beat, lasts: bool) -> Result<Layer, Problem> {
        let mut seen: Vec<&str> = Vec::new();
        for (name, _) in fields {
            if seen.contains(name) {
                return Err(Problem::Twice(name.to_string()));
            }
            seen.push(name);
        }
        let get = |name: &str| fields.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        let shape = get("shape").ok_or(Problem::Missing("shape"))?;
        let shape = Shape::named(shape)
            .ok_or_else(|| Problem::Value("shape", shape.to_string(), "a shape of the effects"))?;
        const EVERY: [&str; 9] = [
            "shape", "at", "ink", "alpha", "fade", "for", "lift", "off", "hand",
        ];
        for (name, _) in fields {
            if !EVERY.contains(name) && !shape.fields().iter().any(|(f, _)| f == name) {
                return Err(Problem::Field(name.to_string()));
            }
        }
        for (name, needed) in shape.fields() {
            if *needed && get(name).is_none() {
                return Err(Problem::Missing(name));
            }
        }
        // (A particle's ramps run over its own life: a span whatever the beat.)
        let lasts = lasts || shape == Shape::Particles;
        let at = get("at").ok_or(Problem::Missing("at"))?;
        // (A release is an area landing at its place, or a bolt leaving a body: either's. So
        // are a pulse and an end: a status's on its bearer, an area's where it lies.)
        let stands = |a: &Anchor| {
            a.subject() == beat.subject()
                || (beat == Beat::Release && a.subject() == Subject::Body)
                || (beat.of_a_stay() && a.subject() == Subject::Place)
        };
        let at = Anchor::named(at)
            .filter(stands)
            .ok_or_else(|| Problem::Value("at", at.to_string(), "an anchor this beat has"))?;
        let list = |name: &'static str| -> Vec<&str> {
            get(name).map_or(Vec::new(), |v| v.split('|').map(str::trim).collect())
        };
        // The inks: one for both colours, or one each.
        let inks = list("ink");
        let ink = |text: &str| {
            Ink::parse(text).ok_or_else(|| {
                Problem::Value(
                    "ink",
                    text.to_string(),
                    "an ink's key, or `key.C`, `.M`, `.E`",
                )
            })
        };
        let ink = match inks[..] {
            [] => return Err(Problem::Missing("ink")),
            [one] => [ink(one)?, ink(one)?],
            [first, second] => [ink(first)?, ink(second)?],
            _ => {
                return Err(Problem::Value("ink", inks.join(" | "), "one ink or two"));
            }
        };
        let number = |name: &'static str, text: &str| -> Result<f32, Problem> {
            text.parse::<f32>()
                .ok()
                .filter(|v| v.is_finite())
                .ok_or_else(|| Problem::Value(name, text.to_string(), "a number"))
        };
        let pair =
            |name: &'static str, default: [f32; 2], both: bool| -> Result<[f32; 2], Problem> {
                match list(name)[..] {
                    [] => Ok(default),
                    [one] if both => Ok([number(name, one)?; 2]),
                    [one] => Ok([number(name, one)?, default[1]]),
                    [first, second] => Ok([number(name, first)?, number(name, second)?]),
                    _ => Err(Problem::Value(
                        name,
                        list(name).join(" | "),
                        "one number or two",
                    )),
                }
            };
        let within = |name: &'static str,
                      (lo, hi): (f32, f32),
                      range: &'static str|
         -> Result<f32, Problem> {
            match get(name) {
                None => Ok(0.0),
                Some(text) => match number(name, text)? {
                    v if (lo..=hi).contains(&v) => Ok(v),
                    v => Err(Problem::Range(name, v, range)),
                },
            }
        };
        let alpha = pair("alpha", [1.0; 2], true)?;
        for a in alpha {
            if !(0.0..=1.0).contains(&a) {
                return Err(Problem::Range("alpha", a, "from 0 to 1"));
            }
        }
        let lift = pair("lift", [0.0; 2], false)?;
        for l in lift {
            if l.abs() > 256.0 {
                return Err(Problem::Range("lift", l, "within 256 units of the anchor"));
            }
        }
        let term = |name: &'static str, text: &str| Layer::term(name, text, beat, lasts);
        let ranged = |name: &'static str,
                      default: f32,
                      (lo, hi): (f32, f32),
                      range: &'static str|
         -> Result<Term, Problem> {
            let Some(text) = get(name) else {
                return Ok(Term::constant(default));
            };
            let term = term(name, text)?;
            let (least, most) = term.bounds(ROW_MOST);
            match [least, most].into_iter().find(|v| !(lo..=hi).contains(v)) {
                Some(v) => Err(Problem::Range(name, v, range)),
                None => Ok(term),
            }
        };
        let size = |name: &'static str| ranged(name, 0.0, (0.0, MAX_UNITS), "from 0 to 4096 units");
        let share = |name: &'static str| -> Result<Option<Term>, Problem> {
            match get(name) {
                None => Ok(None),
                Some(_) => ranged(name, 1.0, (0.0, 1.0), "from 0 to 1").map(Some),
            }
        };
        let arc = match get("arc") {
            None | Some("round") => Arc::Round,
            Some("row") => Arc::Row,
            Some(other) => {
                return Err(Problem::Value(
                    "arc",
                    other.to_string(),
                    "`row` (the row's own arc) or `round`",
                ));
            }
        };
        if (arc == Arc::Row || shape.needs_the_row_s_arc()) && !beat.has_an_arc() {
            return Err(Problem::Value(
                if arc == Arc::Row { "arc" } else { "shape" },
                if arc == Arc::Row { "row" } else { shape.name() }.to_string(),
                "of this beat: only a blow and an area have an arc of their own",
            ));
        }
        let sweep = share("sweep")?;
        if sweep.is_some() && arc != Arc::Row && !matches!(shape, Shape::Crescent | Shape::Cut) {
            return Err(Problem::Value(
                "sweep",
                get("sweep").unwrap_or_default().to_string(),
                "said of the row's arc (`arc = \"row\"`)",
            ));
        }
        let inner = match (get("r0"), get("width")) {
            (Some(_), Some(_)) if shape == Shape::Sector => {
                return Err(Problem::Both("r0", "width"));
            }
            (Some(_), _) => Inner::Radius(size("r0")?),
            (None, Some(_)) if shape == Shape::Sector => Inner::Width(size("width")?),
            _ => Inner::Centre,
        };
        let z = match list("z")[..] {
            [] => [Term::constant(0.0); 2],
            [foot, top] => {
                let high = (-MAX_UNITS, MAX_UNITS);
                let read = |text: &str| -> Result<Term, Problem> {
                    let term = term("z", text)?;
                    let (least, most) = term.bounds(ROW_MOST);
                    match [least, most]
                        .into_iter()
                        .find(|v| !(high.0..=high.1).contains(v))
                    {
                        Some(v) => Err(Problem::Range("z", v, "within 4096 units")),
                        None => Ok(term),
                    }
                };
                [read(foot)?, read(top)?]
            }
            _ => {
                return Err(Problem::Value(
                    "z",
                    list("z").join(" | "),
                    "a foot and a top",
                ));
            }
        };
        let taper = match get("taper") {
            None => None,
            Some(_) => {
                let t = pair("taper", [0.0, 1.0], false)?;
                if list("taper").len() != 2 || t.iter().any(|v| !(0.0..=1.0).contains(v)) {
                    return Err(Problem::Value(
                        "taper",
                        list("taper").join(" | "),
                        "two numbers from 0 to 1: at the tail, and what the leading edge adds",
                    ));
                }
                Some(t)
            }
        };
        let n = match get("n") {
            None => 1,
            Some(text) => match (text.parse::<u8>(), shape == Shape::Particles) {
                (Ok(n), false) if (1..=MAX_COPIES).contains(&n) => n,
                (Ok(n), true) if (1..=MAX_PARTICLES).contains(&n) => n,
                (_, false) => {
                    return Err(Problem::Value(
                        "n",
                        text.to_string(),
                        "a whole number from 1 to 64",
                    ));
                }
                (_, true) => {
                    return Err(Problem::Value(
                        "n",
                        text.to_string(),
                        "a whole number from 1 to 96: the most particles of a layer",
                    ));
                }
            },
        };
        let flight = Flight::parse(fields, beat)?;
        let picture = match get("picture") {
            None => Picture::default(),
            Some(text) => Picture::named(text).ok_or_else(|| {
                Problem::Value("picture", text.to_string(), "a picture of the emblems'")
            })?,
        };
        let mut flash = Vec::new();
        for text in list("flash") {
            match number("flash", text)? {
                at if (0.0..=MAX_LASTS).contains(&at) => flash.push(at),
                at => return Err(Problem::Range("flash", at, "from 0 to 30 seconds")),
            }
        }
        if flash.len() > MAX_FLASHES {
            return Err(Problem::Value(
                "flash",
                list("flash").join(" | "),
                "four moments at most",
            ));
        }
        let from = match get("from") {
            None => 0.0,
            Some(text) => match number("from", text)? {
                v if (0.0..1.0).contains(&v) => v,
                v => return Err(Problem::Range("from", v, "from 0 to under 1")),
            },
        };
        let turn = match get("turn") {
            None => 0.0,
            Some(text) => match number("turn", text)? {
                v if (-360.0..=360.0).contains(&v) => v.to_radians(),
                v => return Err(Problem::Range("turn", v, "within a whole turn, in degrees")),
            },
        };
        let sides = match list("for")[..] {
            [] => EVERYBODY,
            ref names => {
                let mut sides = 0;
                for name in names {
                    let i = SIDES.iter().position(|s| s == name).ok_or_else(|| {
                        Problem::Value("for", name.to_string(), "`own`, `ally` or `foe`")
                    })?;
                    sides |= 1 << i;
                }
                sides
            }
        };
        Ok(Layer {
            shape,
            at,
            ink,
            alpha,
            fade: share("fade")?,
            sides,
            lift,
            arc,
            sweep,
            r: size("r")?,
            inner,
            z,
            taper,
            width: size("width")?,
            height: size("height")?,
            length: size("length")?,
            half: size("half")?,
            n,
            from,
            turn,
            step: match get("step") {
                None => 7.5,
                Some(text) => match number("step", text)? {
                    v if v == 7.5 || v == 15.0 => v,
                    v => return Err(Problem::Range("step", v, "7.5 or 15 degrees")),
                },
            },
            leftward: match get("sweeps") {
                None | Some("right") => false,
                Some("left") => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "sweeps",
                        other.to_string(),
                        "`left` or `right`: the edge the sweep begins at",
                    ));
                }
            },
            tip: within("tip", (0.0, 90.0), "from 0 to 90 degrees")?,
            floor: match get("round") {
                None | Some("eye") => false,
                Some("floor") => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "round",
                        other.to_string(),
                        "`eye` (the plane facing the eye) or `floor`",
                    ));
                }
            },
            out: size("out")?,
            spin: within("spin", (-20.0, 20.0), "within 20 turns a second")?,
            dark: within("dark", (0.0, 1.0), "from 0 to 1")?,
            lean: within("lean", (-90.0, 90.0), "within 90 degrees")?,
            skip: {
                let mut skip = 0;
                for piece in list("skip") {
                    match piece.parse::<u8>() {
                        Ok(i) if i < n => skip |= 1 << i,
                        _ => {
                            return Err(Problem::Value(
                                "skip",
                                piece.to_string(),
                                "a piece of the ring, counted from 0",
                            ));
                        }
                    }
                }
                skip
            },
            off: match list("off")[..] {
                [] => [0.0; 3],
                [x, y, z] => {
                    let off = [number("off", x)?, number("off", y)?, number("off", z)?];
                    match off.into_iter().find(|v| v.abs() > 256.0) {
                        Some(v) => {
                            return Err(Problem::Range("off", v, "within 256 units of the anchor"));
                        }
                        None => off,
                    }
                }
                _ => {
                    return Err(Problem::Value(
                        "off",
                        list("off").join(" | "),
                        "three numbers: forward, left, up",
                    ));
                }
            },
            each: flight.each,
            pitch: flight.pitch,
            born: flight.born,
            life: flight.life,
            again: flight.again,
            after: flight.after,
            every: flight.every,
            sudden: flight.sudden,
            toward: flight.toward,
            fall: flight.fall,
            vary: flight.vary,
            seed: flight.seed,
            base: size("base")?,
            disc: match get("spread") {
                None | Some("rim") => false,
                Some("disc") => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "spread",
                        other.to_string(),
                        "`rim` (at `base`) or `disc` (all over the round inside it)",
                    ));
                }
            },
            coil: flight.coil,
            sway: flight.sway,
            picture,
            flash,
            ahead: size("ahead")?,
            apart: ranged("apart", 0.0, (0.0, 1.0), "from 0 to 1")?,
            thin: ranged("thin", 0.0, (0.0, 0.8), "from 0 to 0.8")?,
            swirl: within("swirl", (-1440.0, 1440.0), "within four turns")?,
            behind: match get("behind") {
                None | Some("false") => false,
                Some("true") if beat == Beat::Travel => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "behind",
                        other.to_string(),
                        "`true` or `false`, of a `travel`",
                    ));
                }
            },
            clear: within("clear", (0.0, 200.0), "from 0 to 200 units of the eye")?,
            stays: within("stays", (0.0, 2.0), "from 0 to 2 seconds")?,
            lead: within("lead", (0.0, 0.3), "from 0 to 0.3 seconds")?,
            narrows: within("narrows", (0.0, 1.0), "from 0 to 1")?,
            cools: within("cools", (0.0, 0.9), "from 0 to 0.9")?,
            pointed: within("pointed", (0.0, 0.9), "from 0 to 0.9")?,
            root: get("root")
                .map(|v| {
                    (Anchor::named(v).filter(Anchor::posed))
                        .ok_or_else(|| Problem::Value("root", v.into(), "a place of the pose"))
                })
                .transpose()?,
            slim: within("slim", (0.0, 2.0), "from 0 to 2")?,
            keen: within("keen", (0.0, 0.9), "from 0 to 0.9")?,
            swells: within("swells", (0.0, 200.0), "from 0 to 200 units")?,
            bare: match get("hand") {
                None => false,
                Some("bare") if beat.of_a_blow() && beat.subject() == Subject::Body => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "hand",
                        other.to_string(),
                        "`bare`, of a blow's `windup` or `strike`",
                    ));
                }
            },
            blade: match get("way") {
                None => false,
                Some("blade") if beat.subject() == Subject::Hit => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "way",
                        other.to_string(),
                        "`blade` (the way the weapon that struck was moving), of a hit",
                    ));
                }
            },
        })
    }

    /// How brightly an emblem flashes at the beat's time `t`: 0, up to 1 at each of its
    /// moments, and back.
    pub fn flashes(&self, t: f32) -> f32 {
        let (comes, goes) = FLASH_TIMES;
        let one = |at: &f32| match t - at {
            d if d < 0.0 => 1.0 + d / comes,
            d => 1.0 - d / goes,
        };
        self.flash.iter().map(one).fold(0.0, f32::max)
    }

    /// What a `tint` in the ink `rgb` multiplies the body's own colours by, at so much of its
    /// strength: the ink at four times its light, so that a channel at a quarter leaves the
    /// body's as it is, one over it lights it and one under it takes from it (a dark cloth
    /// shows no colour that is not lit up in it).
    pub fn tinted(&self, rgb: [f32; 3], strength: f32) -> [f32; 3] {
        let k = (self.alpha[0] * strength).clamp(0.0, 1.0);
        rgb.map(|c| 1.0 + (4.0 * c - 1.0) * k)
    }

    /// A term of a field: read, of numbers this beat's thing has, with a span to run over
    /// (`spanned`: the beat has one for a ramp that names none).
    fn term(name: &'static str, text: &str, beat: Beat, spanned: bool) -> Result<Term, Problem> {
        let term = Term::parse(text).map_err(|p| match p {
            Problem::Word(w) => Problem::Value(name, w, "a word of a term there"),
            Problem::Ends => Problem::Value(name, text.to_string(), "a whole term"),
            Problem::NoRamp => Problem::Value(
                name,
                text.to_string(),
                "a ramp (a curve, `over`, `after` and `loop` need `->`)",
            ),
            other => other,
        })?;
        if let Some(unit) = term.units().into_iter().find(|u| !u.of(beat)) {
            return Err(Problem::Value(
                name,
                unit.name().to_string(),
                "a number this beat's thing has",
            ));
        }
        if term.runs_over_the_beat() && beat.span().is_none() && !spanned {
            return Err(Problem::Value(
                name,
                text.to_string(),
                "a ramp with a span (`over` or `loop`: this beat has no time of its own)",
            ));
        }
        Ok(term)
    }

    /// Particle `k` of a layer of particles at the beat's time `t` (seconds), for the
    /// row's numbers: where it is on its way, or nothing before it is born and after its
    /// life. The one arithmetic of it, for the check's tests and for the client's frame:
    /// every number its lot's (`lot`), none kept from the frame before.
    ///
    /// It is born at `born * (k + lot) / n` (one after another, evenly), and with `again`
    /// once more every `born` after, each round by other lots. Its way leaves the anchor
    /// `yaw` degrees left of the facing (each in a part of its own of the row's arc, or of
    /// the whole round: any `n` fills it evenly) and `pitch` degrees over the level. Its
    /// terms run over its own life: `out` along its way, `fall` under it, `r` and `length`
    /// its size, `fade` its strength. By its lots it flies, is as large and lives up to
    /// `vary` less than the layer says: none flies farther than `out`. With a `base` its way
    /// begins that far out from the anchor on the level, the same `yaw` round; with `toward`
    /// it goes from there where they all go.
    pub fn particle(&self, k: u8, row: &Row, t: f32) -> Option<Particle> {
        let born = self.born.at(row, 0.0, 0.0).max(0.0);
        let birth = born * (k as f32 + lot(self.seed, k, 0, 0)) / self.n.max(1) as f32;
        let since = t - self.after - birth;
        if since < 0.0 {
            return None;
        }
        let (round, age) = if self.again {
            let every = born.max(self.every).max(LEAST_SPAN);
            let round = (since / every).floor();
            (round as u32, since - round * every)
        } else {
            (0, since)
        };
        let lot = |i: u8| lot(self.seed, k, round, i);
        let life = (self.life.at(row, 0.0, 0.0) * (1.0 - self.vary[2] * lot(1))).max(LEAST_SPAN);
        if age >= life && life < MAX_LASTS {
            return None;
        }
        // Each has a part of the arc of its own, and its lot's place inside it: the arc is
        // filled evenly whatever `n`, and no two fly one way. The parts are taken a stride
        // apart, so that those born one after another leave ways apart.
        let n = self.n.max(1) as u32;
        let part = (k as u32 * stride(n)) % n;
        let share = (part as f32 + 0.1 + 0.8 * lot(2)) / n as f32;
        let yaw = match self.arc {
            Arc::Row => (share - 0.5) * row.arc_deg,
            Arc::Round => share * 360.0,
        };
        let swirled = self.swirl * age / life;
        let pitch = self.pitch[0] + (self.pitch[1] - self.pitch[0]) * lot(3);
        let far = 1.0 - self.vary[0] * lot(4);
        let size = 1.0 - self.vary[1] * lot(5);
        let at = |age: f32| {
            (
                self.out.at(row, age, life) * far,
                self.fall.at(row, age, life),
            )
        };
        let (out, fall) = at(age);
        // A shard is no longer than it is far out: it grows out of its anchor, and its
        // tail never lies behind it (through the body that breathes it).
        let length = self.length.at(row, age, life) * size;
        let length = match self.each {
            Each::Shard | Each::Bolt => length.min(out.abs()),
            Each::Mote
            | Each::Puff
            | Each::Spike
            | Each::Arrow
            | Each::Vine
            | Each::Briar
            | Each::Flame
            | Each::Crystal
            | Each::Slab
            | Each::Wisp
            | Each::Rock
            | Each::Chip
            | Each::Thorn
            | Each::Stone
            | Each::Billow => length,
        };
        let base = self.base.at(row, birth, born);
        let base = match self.disc {
            true => base * ((k as f32 + lot(8)) / n as f32).sqrt(),
            false => base,
        };
        Some(Particle {
            base,
            bent: (age / BOLT_LAG) as u32,
            yaw: yaw + swirled,
            way: swirled
                + self
                    .toward
                    .map_or(yaw, |[from, to]| from + (to - from) * lot(9)),
            age,
            pitch,
            out,
            fall,
            was: match self.each {
                Each::Shard | Each::Arrow | Each::Flame => at((age - PARTICLE_LAG).max(0.0)),
                _ => (out, fall),
            },
            r: self.r.at(row, age, life) * size,
            length,
            fade: self.fade.map_or(1.0, |f| f.at(row, age, life)),
            turn: match self.each {
                // (Its point is bent up: from behind, as its own thrower sees it, too.)
                Each::Thorn => self.spin * age,
                _ => lot(6) + self.spin * age * if lot(7) < 0.5 { -1.0 } else { 1.0 },
            },
        })
    }

    /// Whether every particle of the layer has lived by the beat's time `t`: the last was
    /// born at `born` and lives `life` at most, and they are not born `again`. A frame
    /// asks before it asks for each.
    pub fn spent(&self, row: &Row, t: f32) -> bool {
        let born = self.born.at(row, 0.0, 0.0).max(0.0);
        let life = self.life.at(row, 0.0, 0.0).max(LEAST_SPAN);
        !self.again && life < MAX_LASTS && t - self.after >= born + life
    }

    /// The most vertices a layer of particles is drawn with in a frame: all of them alive.
    pub fn particles_vertices(&self) -> usize {
        match self.shape {
            Shape::Particles => self.n as usize * self.each.vertices(),
            _ => 0,
        }
    }
}

/// A particle of a layer at a moment of its beat (`Layer::particle`), in the frame of what
/// its layer stands on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Particle {
    /// Where round the anchor its way begins (`base`) and, without a `toward`, goes:
    /// degrees left of the facing.
    pub yaw: f32,
    /// Its way: degrees left of the facing, and degrees over the level.
    pub way: f32,
    pub pitch: f32,
    /// How far along its way it is, and how far it has sunk under it.
    pub out: f32,
    pub fall: f32,
    /// The same `PARTICLE_LAG` before: what a shard and an arrow lie along (the others' is
    /// where they are).
    pub was: (f32, f32),
    /// Its size now: across, and along.
    pub r: f32,
    pub length: f32,
    /// Its strength now: times both alphas.
    pub fade: f32,
    /// How far it has turned, in turns.
    pub turn: f32,
    /// How far from the anchor, level, its way begins.
    pub base: f32,
    /// Which of its shapes a bolt has now, counted from 0.
    pub bent: u32,
    /// How long ago it was born, in seconds.
    pub age: f32,
}

/// How many parts of the arc apart two particles born one after another fly: the golden
/// section of `n`, or the next number that shares no divisor with it (so that every part
/// is taken once).
fn stride(n: u32) -> u32 {
    let shared = |mut a: u32, mut b: u32| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    let near = ((n as f32 * 0.618_034).round() as u32).max(1);
    (near..=n).find(|s| shared(*s, n) == 1).unwrap_or(1)
}

/// A particle's lot: a number from 0 to under 1 for the layer's `seed`, the particle `k`,
/// the `round` of its births and which of its numbers it is for (`i`). Whole numbers
/// mixed (the `lowbias32` finisher), so the same on every machine and in every build.
pub fn lot(seed: u16, k: u8, round: u32, i: u8) -> f32 {
    let mut x = ((seed as u32) << 16) ^ ((k as u32) << 8) ^ i as u32;
    x = x.wrapping_add(round.wrapping_mul(0x9e37_79b9)) ^ 0x6d2b_79f5;
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

/// The fields of a layer of particles that no other shape has, as read.
struct Flight {
    each: Each,
    pitch: [f32; 2],
    born: Term,
    life: Term,
    again: bool,
    after: f32,
    every: f32,
    sudden: bool,
    toward: Option<[f32; 2]>,
    fall: Term,
    vary: [f32; 3],
    seed: u16,
    coil: [f32; 2],
    sway: [f32; 2],
}

impl Flight {
    /// How long: a term that does not change, in seconds or of the beat's row's times,
    /// from `least` to 30 seconds.
    fn time(
        name: &'static str,
        text: Option<&str>,
        beat: Beat,
        least: f32,
    ) -> Result<Term, Problem> {
        let Some(text) = text else {
            return Ok(Term::constant(0.0));
        };
        let term = Term::parse(text).map_err(|p| match p {
            Problem::Word(w) => Problem::Value(name, w, "a word of a term there"),
            _ => Problem::Value(name, text.to_string(), "a whole term"),
        })?;
        let fits =
            term.is_constant() && term.units().into_iter().all(|u| u.is_time() && u.of(beat));
        if !fits {
            return Err(Problem::Value(
                name,
                text.to_string(),
                "seconds, or of this beat's row's times (`0.1 + 0.5 x cast`)",
            ));
        }
        let (lo, hi) = term.bounds(MAX_LASTS);
        match [lo, hi]
            .into_iter()
            .find(|v| !(least..=MAX_LASTS).contains(v))
        {
            Some(v) if least > 0.0 => Err(Problem::Range(
                name,
                v,
                "from 0.02 to 30 seconds, whatever the row's time",
            )),
            Some(v) => Err(Problem::Range(name, v, "from 0 to 30 seconds")),
            None => Ok(term),
        }
    }

    fn parse(fields: &[(&str, &str)], beat: Beat) -> Result<Flight, Problem> {
        let get = |name: &str| fields.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        let numbers = |name: &'static str, n: usize, range: (f32, f32), takes: &'static str| {
            let Some(text) = get(name) else {
                return Ok(vec![0.0; n]);
            };
            let read: Option<Vec<f32>> = text
                .split('|')
                .map(|v| v.trim().parse::<f32>().ok().filter(|v| v.is_finite()))
                .collect();
            match read {
                Some(v) if v.len() == n && v.iter().all(|x| (range.0..=range.1).contains(x)) => {
                    Ok(v)
                }
                _ => Err(Problem::Value(name, text.to_string(), takes)),
            }
        };
        let each = match get("each") {
            None => Each::Mote,
            Some(text) => Each::named(text).ok_or_else(|| {
                Problem::Value(
                    "each",
                    text.to_string(),
                    "`mote`, `shard`, `puff`, `spike`, `bolt`, `arrow`, `vine`, `briar`, `flame`, \
                     `crystal`, `slab`, `wisp`, `rock`, `chip`, `thorn`, `stone` or `billow`",
                )
            })?,
        };
        let long = matches!(
            each,
            Each::Shard
                | Each::Bolt
                | Each::Arrow
                | Each::Vine
                | Each::Briar
                | Each::Flame
                | Each::Slab
        );
        if long && get("shape") == Some("particles") && get("length").is_none() {
            return Err(Problem::Missing("length"));
        }
        let pitch = numbers(
            "pitch",
            2,
            (-90.0, 135.0),
            "two numbers from -90 to 135 degrees: the least and the most a way rises (over 90 \
             it leans back over the middle)",
        )?;
        if pitch[0] > pitch[1] {
            return Err(Problem::Range("pitch", pitch[1], "no less than its first"));
        }
        let vary = numbers(
            "vary",
            3,
            (0.0, 1.0),
            "three shares from 0 to 1: of how far, how large, how long",
        )?;
        let again = match get("again") {
            None | Some("false") => false,
            Some("true") => true,
            Some(other) => {
                return Err(Problem::Value(
                    "again",
                    other.to_string(),
                    "`true` or `false`",
                ));
            }
        };
        if (again || get("every").is_some()) && get("born").is_none() {
            return Err(Problem::Missing("born"));
        }
        if get("every").is_some() && !again {
            return Err(Problem::Missing("again"));
        }
        let secs = "seconds from 0 to 30";
        let after = numbers("after", 1, (0.0, MAX_LASTS), secs)?[0];
        let every = numbers("every", 1, (0.0, MAX_LASTS), secs)?[0];
        let ways = "two numbers within a whole turn: between which degrees left of the facing";
        let toward = numbers("toward", 2, (-360.0, 360.0), ways)?;
        let toward = get("toward").map(|_| [toward[0], toward[1]]);
        let fall = match get("fall") {
            None => Term::constant(0.0),
            Some(text) => {
                let term = Layer::term("fall", text, beat, true)?;
                let (lo, hi) = term.bounds(ROW_MOST);
                if let Some(v) = [lo, hi].into_iter().find(|v| v.abs() > MAX_UNITS) {
                    return Err(Problem::Range("fall", v, "within 4096 units"));
                }
                term
            }
        };
        Ok(Flight {
            each,
            pitch: [pitch[0], pitch[1]],
            born: Flight::time(
                "born",
                get("born"),
                beat,
                if again { LEAST_SPAN } else { 0.0 },
            )?,
            life: Flight::time("life", get("life"), beat, LEAST_SPAN)?,
            again,
            after,
            every,
            sudden: match get("sudden") {
                None | Some("false") => false,
                Some("true") if beat == Beat::Stands => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "sudden",
                        other.to_string(),
                        "`true` or `false`, of a `stands`",
                    ));
                }
            },
            toward,
            fall,
            vary: [vary[0], vary[1], vary[2]],
            coil: match numbers(
                "coil",
                2,
                (0.0, 64.0),
                "two numbers from 0 to 64: how far from \
                 its way it winds, at its foot and from one winding up",
            )?[..]
            {
                [foot, on] => [foot, on],
                _ => [0.0; 2],
            },
            sway: match numbers(
                "sway",
                2,
                (0.0, 30.0),
                "two numbers from 0 to 30: degrees, and times a second",
            )?[..]
            {
                [far, often] => [far, often],
                _ => [0.0; 2],
            },
            seed: match get("seed") {
                None => 0,
                Some(text) => text.parse::<u16>().map_err(|_| {
                    Problem::Value("seed", text.to_string(), "a whole number from 0 to 65535")
                })?,
            },
        })
    }
}

/// How long a moment's beat lasts, read from its `lasts`: a term of the row's times that
/// does not change (`0.35`, `0.24 + sweep`).
pub fn lasts(text: &str, beat: Beat) -> Result<Term, Problem> {
    let term = Term::parse(text).map_err(|p| match p {
        Problem::Word(w) => Problem::Value("lasts", w, "a word of a term there"),
        _ => Problem::Value("lasts", text.to_string(), "a whole term"),
    })?;
    let fits = term.is_constant() && term.units().into_iter().all(|u| u.is_time() && u.of(beat));
    if !fits {
        return Err(Problem::Value(
            "lasts",
            text.to_string(),
            "seconds, or seconds and one of this beat's row's times (`0.24 + sweep`)",
        ));
    }
    let (least, most) = term.bounds(MAX_LASTS);
    if least <= 0.0 || most > 2.0 * MAX_LASTS {
        return Err(Problem::Range(
            "lasts",
            least.min(most),
            "over 0 and at most 30 seconds",
        ));
    }
    Ok(term)
}

/// A colour as an ink of the table is written, sRGB 0 to 255, in linear light as a vertex
/// takes it (the frame is an sRGB surface: the effects blend in linear light). By the
/// arithmetic every machine agrees on (`det`): the manifest carries the result.
pub fn linear(srgb: [f32; 3]) -> [f32; 3] {
    srgb.map(|c| {
        let c = c / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            crate::det::pow((c + 0.055) / 1.055, 2.4)
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROW: Row = Row {
        reach: 72.0,
        arc_deg: 90.0,
        radius: 128.0,
        speed: 1200.0,
        windup: 0.15,
        active: 0.06,
        cast: 0.4,
        delay: 1.3,
    };

    fn term(text: &str) -> Term {
        Term::parse(text).unwrap_or_else(|p| panic!("`{text}`: {p}"))
    }

    /// The beats are the sound's where they are the same moment (FEEL.md 2), by the same
    /// names, and one more that only a look has. Four are only heard yet (the Soldier's
    /// kit, SOUND.md 2.1, format 11): a look for them is the effects' next package's.
    #[test]
    fn the_beats_are_the_sound_s_and_one_more() {
        let heard: Vec<&str> = crate::sound::Beat::ALL
            .into_iter()
            .map(crate::sound::Beat::name)
            .filter(|n| Beat::named(n).is_none())
            .collect();
        assert_eq!(heard, ["blocked", "broken", "miss", "reload"]);
        let only: Vec<&str> = Beat::ALL
            .into_iter()
            .map(Beat::name)
            .filter(|n| crate::sound::Beat::named(n).is_none())
            .collect();
        assert_eq!(only, ["stands"]);
        assert!(Beat::Windup.lasting() && Beat::Stands.lasting() && !Beat::Strike.lasting());
        for (i, beat) in Beat::ALL.into_iter().enumerate() {
            assert_eq!(beat as usize, i);
        }
    }

    /// LOOK.md 13.14: a term's value, in the order of its operations. These are the
    /// expressions the client drew by before the recipes, to the bit: a wind-up filling its
    /// wedge, a rim's width, a slash fading after its sweep, an area's ring running out,
    /// a burst's wall coming down, a spark's rays.
    #[test]
    fn a_term_is_the_arithmetic_the_effects_drew_by() {
        let bits = |v: f32| v.to_bits();
        for t in [0.0_f32, 0.016, 0.05, 0.1, 0.149, 0.2, 0.3333, 0.34, 1.7] {
            // The wedge's filled part: the reach times the share of the wind-up run.
            let filled = (t / ROW.windup.max(0.02)).clamp(0.0, 1.0);
            let own = ROW.windup;
            assert_eq!(
                bits(term("0 -> reach").at(&ROW, t, own)),
                bits(ROW.reach * filled)
            );
            // A rim's width, and a blade's height either way.
            let rim = (ROW.reach * 0.03).clamp(1.0, 2.5);
            assert_eq!(
                bits(term("0.03 x reach limit 1 2.5").at(&ROW, t, own)),
                bits(rim)
            );
            let tall = (ROW.reach * 0.09).clamp(4.0, 8.0);
            let low = term("-0.09 x reach limit -8 -4").at(&ROW, t, own);
            assert_eq!(bits(low), bits(-tall));
            // The slash: swept in the active time (no less than a tenth), gone after.
            let sweep = ROW.active.max(0.10);
            let lead = (t / sweep).clamp(0.0, 1.0);
            let gone = ((t - sweep) / 0.24).clamp(0.0, 1.0);
            assert_eq!(bits(term("0 -> 1 over sweep").at(&ROW, t, 0.0)), bits(lead));
            let fade = term("0.9 -> 0 after sweep over 0.24").at(&ROW, t, 0.0);
            assert_eq!(bits(fade * 0.05), bits(0.05 * ((1.0 - gone) * 0.9)));
            let fade = term("1 -> 0 after sweep over 0.24").at(&ROW, t, 0.0);
            assert_eq!(bits(fade), bits(1.0 - gone));
            assert_eq!(
                bits(term("0.24 + sweep").at(&ROW, t, 0.0)),
                bits(sweep + 0.24)
            );
            // An area's ring, round and round; a burst growing, its wall coming down.
            let wave = (t * 0.9).fract();
            assert_eq!(
                bits(term("0 -> radius loop 0.9").at(&ROW, t, 0.0)),
                bits(ROW.radius * wave)
            );
            assert_eq!(
                bits(term("1 -> 0 loop 0.9").at(&ROW, t, 0.0) * 0.55),
                bits(0.55 * (1.0 - wave))
            );
            if t < 0.35 {
                let s = t / 0.35;
                let grown = 1.0 - (1.0 - s) * (1.0 - s);
                assert_eq!(
                    bits(term("0 -> radius out").at(&ROW, t, 0.35)),
                    bits(ROW.radius * grown)
                );
                assert_eq!(
                    bits(term("30 -> 0 over 0.7").at(&ROW, t, 0.35)),
                    bits(30.0 * (1.0 - s * 0.5))
                );
                assert_eq!(
                    bits(term("1 -> 0").at(&ROW, t, 0.35) * 0.75),
                    bits(0.75 * (1.0 - s))
                );
            }
            // A spark: its rays run out, its middle shrinks.
            if t < 0.22 {
                let s = t / 0.22;
                assert_eq!(
                    bits(term("6 + 0 -> 22").at(&ROW, t, 0.22)),
                    bits(6.0 + 22.0 * s)
                );
                assert_eq!(
                    bits(term("3 + 9 -> 0").at(&ROW, t, 0.22)),
                    bits(9.0 * (1.0 - s) + 3.0)
                );
            }
        }
        // A bolt's streak and head, for sizes under and over the least they are drawn at.
        for radius in [1.5_f32, 2.0, 2.2, 2.5, 3.0, 12.0] {
            let row = Row { radius, ..ROW };
            let at = |text: &str| bits(term(text).at(&row, 0.3, 0.0));
            assert_eq!(at("1.2 x radius least 2"), bits(radius.max(2.0) * 1.2));
            assert_eq!(at("5 x radius least 2.5"), bits(radius.max(2.5) * 5.0));
            assert_eq!(at("2.4 x radius least 2.5"), bits(radius.max(2.5) * 2.4));
        }
        for speed in [0.0_f32, 150.0, 900.0, 1400.0, 5000.0] {
            let row = Row { speed, ..ROW };
            assert_eq!(
                bits(term("0.07 x speed limit 14 96").at(&row, 0.0, 0.0)),
                bits((speed * 0.07).clamp(14.0, 96.0))
            );
        }
        // A spark's first ray: 0.4 of a radian, written in degrees.
        let fields = [
            ("shape", "rays"),
            ("at", "hit"),
            ("ink", "spark"),
            ("n", "6"),
            ("r", "6 + 0 -> 22"),
            ("half", "1.2"),
            ("turn", "22.918312"),
        ];
        let rays = Layer::parse(&fields, Beat::Hit, true).unwrap();
        assert_eq!(rays.turn.to_bits(), 0.4_f32.to_bits());
    }

    /// A term reads as the kits write one, and says what is wrong with one that does not.
    #[test]
    fn a_term_reads_as_the_kits_write_it() {
        let t = term("3 + 0.5 x reach least 40 -> 12 out over 0.3 after windup loop 2 limit 1 60");
        assert_eq!(t.plus, 3.0);
        assert_eq!(
            t.a,
            Qty {
                k: 0.5,
                unit: Unit::Reach,
                least: Some(40.0)
            }
        );
        assert_eq!(t.b, Some(Qty::units(12.0)));
        assert_eq!(
            (t.curve, t.over, t.rate),
            (Curve::Out, Span::Secs(0.3), 2.0)
        );
        assert_eq!(
            (t.after, t.limit),
            (Some(Span::Of(Unit::Windup)), Some((1.0, 60.0)))
        );
        assert_eq!(term("14").at(&ROW, 9.0, 1.0), 14.0);
        assert_eq!(
            term("6 -> 12 in").at(&ROW, 0.5, 1.0),
            6.0 * 0.75 + 12.0 * 0.25
        );
        assert_eq!(term("reach").units(), [Unit::Reach]);
        for (text, problem) in [
            ("", Problem::Ends),
            ("6 ->", Problem::Ends),
            ("6 -> 12 over", Problem::Ends),
            ("6 -> 12 inn", Problem::Word("inn".into())),
            ("six", Problem::Word("six".into())),
            ("2 x width", Problem::Word("width".into())),
            ("6 -> 12 over reach", Problem::Word("reach".into())),
            ("6 -> 12 over 0", Problem::Word("0".into())),
            ("6 -> 12 loop -1", Problem::Word("-1".into())),
            ("6 limit 4 2", Problem::Word("2".into())),
            ("6 least 2", Problem::Word("least".into())),
            ("6 out", Problem::NoRamp),
            ("6 over 0.2", Problem::NoRamp),
            ("nan", Problem::Word("nan".into())),
        ] {
            assert_eq!(Term::parse(text), Err(problem), "`{text}`");
        }
    }

    fn layer(fields: &[(&str, &str)], beat: Beat) -> Result<Layer, Problem> {
        Layer::parse(fields, beat, !beat.lasting())
    }

    /// A layer reads field by field; what a shape does not say is its default.
    #[test]
    fn a_layer_reads_field_by_field() {
        let l = layer(
            &[
                ("shape", "sector"),
                ("at", "feet"),
                ("lift", "0.7 | 0.2"),
                ("arc", "row"),
                ("r", "reach"),
                ("width", "0.03 x reach limit 1 2.5"),
                ("ink", "side | side.C"),
                ("alpha", "0.7"),
                ("fade", "0.9 -> 0 after sweep over 0.24"),
                ("sweep", "0 -> 1 over sweep"),
                ("taper", "0.12 | 0.88"),
                ("for", "own | foe"),
            ],
            Beat::Strike,
        )
        .unwrap();
        assert_eq!(
            (l.shape, &l.at, l.arc),
            (Shape::Sector, &Anchor::Feet, Arc::Row)
        );
        assert_eq!((l.lift, l.alpha), ([0.7, 0.2], [0.7, 0.7]));
        assert_eq!(l.ink[0].chosen, Some(Chosen::Side));
        assert_eq!((l.ink[0].tone, l.ink[1].tone), (Tone::Main, Tone::Core));
        assert!(matches!(l.inner, Inner::Width(_)));
        assert_eq!((l.taper, l.sides), (Some([0.12, 0.88]), 0b101));
        assert!(l.fade.is_some() && l.sweep.is_some());
        let glint = layer(
            &[
                ("shape", "glint"),
                ("at", "bolt"),
                ("r", "5 x radius least 2.5"),
                ("ink", "fire.C"),
            ],
            Beat::Travel,
        )
        .unwrap();
        assert_eq!(
            (glint.alpha, glint.sides, glint.n),
            ([1.0; 2], EVERYBODY, 1)
        );
        assert_eq!(glint.ink[1].key, "fire");
        assert_eq!(glint.fade, None);
    }

    /// CONTENT.md 5.1: every refusal of a layer, each with what it says.
    #[test]
    fn a_layer_that_is_wrong_says_how() {
        let glint = [
            ("shape", "glint"),
            ("at", "hit"),
            ("r", "9"),
            ("ink", "spark"),
        ];
        let with = |more: &[(&'static str, &'static str)]| -> Vec<(&'static str, &'static str)> {
            let mut fields: Vec<(&str, &str)> = glint
                .iter()
                .copied()
                .filter(|(n, _)| !more.iter().any(|(m, _)| m == n))
                .collect();
            fields.extend(more.iter().copied().filter(|(_, v)| !v.is_empty()));
            fields
        };
        let says = |more: &[(&'static str, &'static str)], what: &str| {
            let problem = layer(&with(more), Beat::Hit).expect_err(what).to_string();
            assert!(problem.contains(what), "`{problem}` does not say `{what}`");
        };
        assert!(layer(&glint, Beat::Hit).is_ok());
        says(&[("shape", "sphere")], "shape `sphere` is not a shape");
        says(&[("shape", "")], "no `shape`");
        says(
            &[("at", "Hand")],
            "at `Hand` is not an anchor this beat has",
        );
        says(
            &[("at", "feet")],
            "at `feet` is not an anchor this beat has",
        );
        says(&[("at", "")], "no `at`");
        says(&[("r", "")], "no `r`, which this shape needs");
        says(&[("height", "4")], "`height` is no field of this shape");
        says(&[("ink", "")], "no `ink`");
        says(&[("ink", "spark.X")], "ink `spark.X` is not an ink's key");
        says(&[("ink", "a | b | c")], "one ink or two");
        says(&[("alpha", "1.5")], "alpha 1.5 is not from 0 to 1");
        says(&[("alpha", "half")], "alpha `half` is not a number");
        says(&[("lift", "300")], "lift 300 is not within 256 units");
        says(
            &[("r", "9 -> 12 inn")],
            "r `inn` is not a word of a term there",
        );
        says(&[("r", "-4")], "r -4 is not from 0 to 4096 units");
        says(&[("r", "5000")], "r 5000 is not from 0 to 4096 units");
        says(
            &[("r", "2 x reach")],
            "r `reach` is not a number this beat's thing has",
        );
        says(
            &[("r", "2 x speed")],
            "r `speed` is not a number this beat's thing has",
        );
        says(&[("r", "9 ->")], "r `9 ->` is not a whole term");
        says(&[("r", "9 out")], "need `->`");
        says(&[("fade", "2 -> 0")], "fade 2 is not from 0 to 1");
        says(
            &[("for", "friend")],
            "for `friend` is not `own`, `ally` or `foe`",
        );
        // Twice.
        let mut twice = glint.to_vec();
        twice.push(("r", "4"));
        assert_eq!(layer(&twice, Beat::Hit), Err(Problem::Twice("r".into())));
        // A shape's own fields.
        let sector = |more: &[(&'static str, &'static str)]| {
            let mut f = vec![
                ("shape", "sector"),
                ("at", "impact"),
                ("r", "radius"),
                ("ink", "a"),
            ];
            f.extend(more.iter().copied());
            layer(&f, Beat::Stands).map_err(|p| p.to_string())
        };
        assert!(sector(&[("arc", "round")]).is_ok());
        let said = |r: Result<Layer, String>, what: &str| {
            let problem = r.expect_err(what);
            assert!(problem.contains(what), "`{problem}` does not say `{what}`");
        };
        said(sector(&[]), "no `arc`");
        said(sector(&[("arc", "half")]), "arc `half` is not `row`");
        // An area has an arc of its own where it lies (a cone's, about the way it was
        // cast); a cast has none.
        assert!(sector(&[("arc", "row")]).is_ok());
        let cast = [
            ("shape", "sector"),
            ("at", "feet"),
            ("r", "9"),
            ("ink", "a"),
            ("arc", "row"),
        ];
        said(
            layer(&cast, Beat::Cast).map_err(|p| p.to_string()),
            "only a blow and an area have an arc of their own",
        );
        said(
            sector(&[("arc", "round"), ("sweep", "0 -> 1 over 0.2")]),
            "said of the row's arc",
        );
        said(
            sector(&[("arc", "round"), ("r0", "4"), ("width", "2")]),
            "`r0` and `width` cannot both be said",
        );
        said(
            sector(&[("arc", "round"), ("taper", "0.5")]),
            "taper `0.5` is not two numbers",
        );
        // A ramp of a beat with no time of its own needs a span.
        said(
            sector(&[("arc", "round"), ("width", "0 -> 4")]),
            "this beat has no time of its own",
        );
        assert!(sector(&[("arc", "round"), ("width", "0 -> 4 loop 2")]).is_ok());
        let band = [
            ("shape", "band"),
            ("at", "chest"),
            ("arc", "row"),
            ("r", "reach"),
            ("ink", "side"),
        ];
        let mut one = band.to_vec();
        one.push(("z", "4"));
        said(
            layer(&one, Beat::Strike).map_err(|p| p.to_string()),
            "z `4` is not a foot and a top",
        );
        said(
            layer(&band, Beat::Strike).map_err(|p| p.to_string()),
            "no `z`",
        );
        let rays = |n: &'static str, from: &'static str, turn: &'static str| {
            layer(
                &[
                    ("shape", "rays"),
                    ("at", "hit"),
                    ("ink", "spark"),
                    ("r", "9"),
                    ("half", "1"),
                    ("n", n),
                    ("from", from),
                    ("turn", turn),
                ],
                Beat::Hit,
            )
            .map_err(|p| p.to_string())
        };
        assert!(rays("6", "0.45", "30").is_ok());
        said(
            rays("0", "0", "0"),
            "n `0` is not a whole number from 1 to 64",
        );
        said(rays("6", "1", "0"), "from 1 is not from 0 to under 1");
        said(rays("6", "0", "400"), "turn 400 is not within a whole turn");
        // The edges are a blow's and an area's.
        let edges = |at: &'static str| {
            [
                ("shape", "edges"),
                ("at", at),
                ("r", "radius"),
                ("width", "2"),
                ("ink", "a"),
            ]
        };
        assert!(layer(&edges("impact"), Beat::Stands).is_ok());
        said(
            layer(&edges("bolt"), Beat::Travel).map_err(|p| p.to_string()),
            "only a blow and an area have an arc of their own",
        );
    }

    /// A cone's shards as a recipe writes them: of an area's release, inside its row's arc.
    fn shards(more: &[(&'static str, &'static str)]) -> Vec<(&'static str, &'static str)> {
        let mut fields = vec![
            ("shape", "particles"),
            ("at", "impact"),
            ("ink", "a | a.C"),
            ("each", "shard"),
            ("arc", "row"),
            ("n", "64"),
            ("pitch", "-6 | 9"),
            ("born", "0.1"),
            ("life", "0.4"),
            ("out", "16 -> reach out over 0.3"),
            ("length", "20 -> 8"),
            ("r", "1.5"),
            ("fall", "0 -> 12 in"),
            ("fade", "1 -> 0 in"),
            ("vary", "0.4 | 0.3 | 0.25"),
            ("seed", "7"),
        ];
        fields.retain(|(n, _)| !more.iter().any(|(m, _)| m == n));
        fields.extend(more.iter().copied().filter(|(_, v)| !v.is_empty()));
        fields
    }

    /// LOOK.md 13.14: an emblem says its picture and its size; its flashes come and go.
    #[test]
    fn an_emblem_reads_its_picture_and_flashes() {
        let with = |more: &[(&'static str, &'static str)]| {
            let mut l = vec![
                ("shape", "emblem"),
                ("at", "chest"),
                ("ink", "a | a.C"),
                ("r", "5 -> 40 over 0.6"),
            ];
            l.extend(more);
            Layer::parse(&l, Beat::Release, true)
        };
        assert_eq!(with(&[]), Err(Problem::Missing("picture")));
        assert!(with(&[("picture", "teapot")]).is_err());
        let shield = ("picture", "shield");
        assert!(with(&[shield, ("flash", "1 | 2 | 3 | 4 | 5")]).is_err());
        assert!(with(&[shield, ("flash", "-1")]).is_err());
        assert!(with(&[shield, ("n", "3")]).is_err());
        let l = with(&[shield, ("flash", "0.35 | 0.6")]).expect("an emblem");
        assert_eq!((l.shape, l.picture), (Shape::Emblem, Picture::Shield));
        for (t, bright) in [(0.0, 0.0), (0.35, 1.0), (0.5, 0.0), (0.6, 1.0), (0.8, 0.0)] {
            assert!(
                (l.flashes(t) - bright).abs() < 1e-4,
                "{t}: {}",
                l.flashes(t)
            );
        }
        assert!((0.3..0.7).contains(&l.flashes(0.4)));
    }

    /// LOOK.md 13.14, Arrow Rain: `after` holds the births back, `every` lets a round of them
    /// come in one burst and wait, and with `toward` they all go one way from wherever on the
    /// base each begins; an arrow needs its length and keeps it when it is down.
    #[test]
    fn a_rain_comes_after_its_time_in_bursts_and_one_way() {
        let with = |more: &[(&'static str, &'static str)]| {
            let mut l = vec![
                ("shape", "particles"),
                ("at", "impact"),
                ("ink", "a | a.C"),
                ("each", "arrow"),
                ("arc", "round"),
                ("n", "8"),
                ("base", "100"),
                ("spread", "disc"),
                ("life", "0.5"),
                ("out", "300 -> 0 over 0.2"),
                ("r", "1"),
            ];
            l.extend(more);
            Layer::parse(&l, Beat::Release, true)
        };
        assert_eq!(with(&[]), Err(Problem::Missing("length")));
        let long = ("length", "28");
        assert_eq!(
            with(&[long, ("again", "true")]),
            Err(Problem::Missing("born"))
        );
        let burst = [long, ("born", "0.1"), ("every", "1"), ("after", "0.7")];
        assert_eq!(with(&burst), Err(Problem::Missing("again")));
        for wrong in [("after", "-1"), ("toward", "5"), ("every", "31")] {
            assert!(with(&[long, wrong]).is_err(), "{wrong:?}");
        }
        let mut whole = burst.to_vec();
        whole.extend([("again", "true"), ("toward", "170 | 190")]);
        let l = with(&whole).expect("a rain");
        let there = |t: f32| (0..8).filter_map(|k| l.particle(k, &ROW, t)).count();
        assert_eq!(
            [0.0, 0.69, 1.0, 1.4, 1.69, 2.0].map(there),
            [0, 0, 8, 0, 0, 8]
        );
        let ways: Vec<Particle> = (0..8).filter_map(|k| l.particle(k, &ROW, 1.05)).collect();
        assert!(ways.iter().all(|p| (170.0..=190.0).contains(&p.way)));
        assert!(ways.iter().any(|p| (p.yaw - p.way).abs() > 90.0));
        assert!(ways.iter().all(|p| (p.out, p.length) == (0.0, 28.0)));
        assert_eq!(l.particles_vertices(), 8 * Each::Arrow.vertices());
    }

    /// A vine reads how far from its way it winds, and leans past upright; a swath stands on
    /// the point at the end of what the right hand holds, and needs its life and its width.
    #[test]
    fn a_vine_and_a_swath_read() {
        let vine = [
            ("shape", "particles"),
            ("at", "impact"),
            ("ink", "a"),
            ("n", "5"),
            ("each", "vine"),
            ("life", "1"),
            ("out", "0 -> 30 over 0.3"),
            ("length", "16"),
            ("r", "2"),
            ("pitch", "92 | 118"),
            ("coil", "17 | 9"),
        ];
        let read = layer(&vine, Beat::Release).expect("vines");
        assert_eq!((read.each, read.coil), (Each::Vine, [17.0, 9.0]));
        assert_eq!(read.particles_vertices(), 5 * 108);
        let without: Vec<_> = vine.into_iter().filter(|f| f.0 != "length").collect();
        assert!(layer(&without, Beat::Release).is_err(), "no length");
        // A briar is read the same; what lives the longest time lives as long as its beat;
        // and an area's pulse and its end stand where it lies.
        let briar = vine.map(|(f, v)| match f {
            "each" => (f, "briar"),
            "life" => (f, "30"),
            "ink" => ("sway", "3 | 0.4"),
            _ => (f, v),
        });
        let briar: Vec<_> = briar.into_iter().chain([("ink", "a")]).collect();
        let read = layer(&briar, Beat::Stands).expect("briars");
        assert_eq!((read.each, read.sway), (Each::Briar, [3.0, 0.4]));
        let row = Row::default();
        assert!(!read.spent(&row, 500.0) && read.particle(0, &row, 500.0).is_some());
        assert!(layer(&vine, Beat::Ends).is_ok() && layer(&vine, Beat::Pulse).is_ok());
        assert!(layer(&vine, Beat::Mark).is_err(), "a status has no place");
        let swath = [
            ("shape", "swath"),
            ("at", "tip"),
            ("ink", "a"),
            ("life", "0.3"),
            ("half", "9"),
        ];
        let read = layer(&swath, Beat::Cast).expect("a swath");
        assert_eq!((read.shape, read.from), (Shape::Swath, 0.0));
        assert_eq!((read.at.name(), read.at.posed()), ("tip", true));
        for gone in ["life", "half"] {
            let less: Vec<_> = swath.into_iter().filter(|f| f.0 != gone).collect();
            assert!(layer(&less, Beat::Cast).is_err(), "no {gone}");
        }
    }

    /// The blows' own words (LOOK.md 13.14, 2027-01-01): a swath that leads, narrows,
    /// cools and swells, a cut, what a bare hand's blow shows, and particles thrown on along the blade.
    #[test]
    fn a_blow_s_words_read() {
        let swath = [
            ("shape", "swath"),
            ("at", "tip"),
            ("ink", "a"),
            ("life", "0.15"),
            ("half", "3"),
            ("lead", "0.06"),
            ("narrows", "0.9"),
            ("cools", "0.3"),
            ("pointed", "0.4"),
            ("root", "axe_heel"),
            ("slim", "0.5"),
            ("keen", "0.3"),
            ("swells", "40"),
        ];
        let read = layer(&swath, Beat::Strike).expect("a swath");
        assert_eq!((read.lead, read.narrows), (0.06, 0.9));
        assert_eq!((read.cools, read.pointed), (0.3, 0.4));
        assert_eq!((read.slim, read.keen), (0.5, 0.3));
        assert_eq!(read.root, Some(Anchor::Point("axe_heel".into())));
        let feet = swath.map(|(k, v)| (k, if k == "root" { "feet" } else { v }));
        assert!(layer(&feet, Beat::Strike).is_err(), "no pose has feet");
        assert_eq!(read.swells, 40.0);
        let cut = [
            ("shape", "cut"),
            ("at", "hit"),
            ("ink", "a | b"),
            ("length", "40"),
            ("half", "2"),
            ("sweep", "0 -> 1 over 0.05"),
        ];
        assert_eq!(layer(&cut, Beat::Hit).expect("a cut").shape, Shape::Cut);
        let shards = |more: &[(&'static str, &'static str)], beat| {
            let own = [
                ("shape", "particles"),
                ("ink", "a"),
                ("n", "4"),
                ("out", "9"),
                ("r", "1"),
                ("life", "0.2"),
            ];
            layer(&[&own[..], more].concat(), beat)
        };
        assert!(shards(&[("at", "hit"), ("way", "blade")], Beat::Hit).is_ok_and(|l| l.blade));
        assert!(shards(&[("at", "chest"), ("hand", "bare")], Beat::Strike).is_ok_and(|l| l.bare));
        for (more, beat) in [
            (("way", "blade"), Beat::Strike),
            (("hand", "bare"), Beat::Hit),
            (("hand", "full"), Beat::Strike),
        ] {
            let at = ("at", if beat == Beat::Hit { "hit" } else { "chest" });
            assert!(shards(&[at, more], beat).is_err(), "{more:?}");
        }
    }

    /// A layer of particles reads its own fields, and says what is wrong with one.
    #[test]
    fn a_layer_of_particles_reads_and_says_what_is_wrong() {
        let read = layer(&shards(&[]), Beat::Release).expect("a layer of particles");
        assert_eq!(
            (read.shape, read.each, read.n),
            (Shape::Particles, Each::Shard, 64)
        );
        assert_eq!(
            (read.arc, read.pitch, read.seed),
            (Arc::Row, [-6.0, 9.0], 7)
        );
        assert_eq!((read.vary, read.again), ([0.4, 0.3, 0.25], false));
        assert_eq!(read.particles_vertices(), 64 * 6);
        // What it does not say: motes, all round, level, all at once, all alike.
        let least = [
            ("shape", "particles"),
            ("at", "hit"),
            ("ink", "a"),
            ("n", "8"),
            ("life", "0.3"),
            ("out", "0 -> 20"),
            ("r", "2"),
        ];
        let read = layer(&least, Beat::Hit).expect("the least a layer of particles says");
        assert_eq!(
            (read.each, read.arc, read.pitch),
            (Each::Mote, Arc::Round, [0.0; 2])
        );
        assert_eq!((read.vary, read.seed, read.again), ([0.0; 3], 0, false));
        assert_eq!(read.particles_vertices(), 8 * 12);
        // A particle's ramp runs over its own life: it needs no span of the beat's (an
        // area's `stands` has none), and a stream is born again while its beat lasts.
        let stream = shards(&[("again", "true"), ("born", "0.25")]);
        assert!(layer(&stream, Beat::Stands).expect("a stream").again);
        // Its times may be the row's, where the beat has them.
        let drawn_in = [
            ("shape", "particles"),
            ("at", "palm_r"),
            ("ink", "a"),
            ("n", "8"),
            ("born", "0.6 x cast"),
            ("life", "0.1 + 0.3 x cast"),
            ("out", "20 -> 0 in"),
            ("r", "2"),
        ];
        assert!(layer(&drawn_in, Beat::Cast).is_ok());
        // Between the two hands: a body's anchor, read from its pose as a palm is, for
        // what gathers there in a cast and for what leaves the body at its release.
        let breath = |beat: Beat, out: &'static str| {
            let l = [
                ("shape", "particles"),
                ("at", "hands"),
                ("ink", "a"),
                ("n", "8"),
                ("life", "0.3"),
                ("out", out),
                ("r", "2"),
            ];
            layer(&l, beat).expect("from between the hands").at
        };
        for at in [
            breath(Beat::Cast, "20 -> 0 in"),
            breath(Beat::Release, "0 -> reach"),
        ] {
            assert_eq!((at.name(), at.posed()), ("hands", true));
            assert_eq!(at.subject(), Subject::Body);
        }
        let says = |more: &[(&'static str, &'static str)], what: &str| {
            let problem = layer(&shards(more), Beat::Release)
                .expect_err(what)
                .to_string();
            assert!(problem.contains(what), "`{problem}` does not say `{what}`");
        };
        says(&[("n", "97")], "n `97` is not a whole number from 1 to 96");
        says(&[("n", "")], "no `n`, which this shape needs");
        says(&[("life", "")], "no `life`, which this shape needs");
        says(&[("out", "")], "no `out`, which this shape needs");
        says(&[("length", "")], "no `length`, which this shape needs");
        says(
            &[("each", "star")],
            "each `star` is not `mote`, `shard`, `puff`, `spike`, `bolt`, `arrow`, `vine`, `briar`, `flame`, \
                 `crystal`, `slab`, `wisp`, `rock`, `chip`, `thorn`, `stone` or `billow`",
        );
        says(
            &[("pitch", "9 | -6")],
            "pitch -6 is not no less than its first",
        );
        says(
            &[("pitch", "0 | 140")],
            "pitch `0 | 140` is not two numbers from -90 to 135 degrees",
        );
        says(&[("vary", "0.4")], "vary `0.4` is not three shares");
        says(
            &[("vary", "0.4 | 2 | 0")],
            "vary `0.4 | 2 | 0` is not three shares",
        );
        says(&[("seed", "-1")], "seed `-1` is not a whole number");
        says(
            &[("again", "often")],
            "again `often` is not `true` or `false`",
        );
        says(
            &[("again", "true"), ("born", "")],
            "no `born`, which this shape needs",
        );
        says(&[("life", "0")], "life 0 is not from 0.02 to 30 seconds");
        says(&[("life", "40")], "life 40 is not from 0.02 to 30 seconds");
        says(
            &[("life", "0.2 -> 0.4")],
            "life `0.2 -> 0.4` is not seconds",
        );
        // (A release has no cast's time; and a time of the row's may be nothing.)
        says(&[("life", "cast")], "life `cast` is not seconds");
        says(&[("born", "-1")], "born -1 is not from 0 to 30 seconds");
        says(
            &[("out", "speed")],
            "out `speed` is not a number this beat's thing has",
        );
        says(
            &[("fall", "0 -> 9000")],
            "fall 9000 is not within 4096 units",
        );
        says(&[("height", "4")], "`height` is no field of this shape");
        let cast = |life: &'static str| {
            let mut f = drawn_in.to_vec();
            f.retain(|(n, _)| *n != "life");
            f.push(("life", life));
            layer(&f, Beat::Cast).map_err(|p| p.to_string())
        };
        let problem = cast("0.5 x cast").expect_err("a life that may be nothing");
        assert!(problem.contains("life 0 is not from 0.02 to 30 seconds, whatever the row's time"));
        assert!(cast("0.5 x cast least 0.2").is_ok());
        // Only a blow and an area have an arc for the ways to lie in.
        let mut at_a_cast = drawn_in.to_vec();
        at_a_cast.push(("arc", "row"));
        let problem = layer(&at_a_cast, Beat::Cast)
            .expect_err("no arc")
            .to_string();
        assert!(problem.contains("only a blow and an area have an arc of their own"));
    }

    /// Every particle alive at `t`, with its number.
    fn alive(l: &Layer, row: &Row, t: f32) -> Vec<(u8, Particle)> {
        (0..l.n)
            .filter_map(|k| l.particle(k, row, t).map(|p| (k, p)))
            .collect()
    }

    /// The particles fly inside the row's arc to the row's reach and no farther, each for
    /// its own life, whatever the row's angle and length: what is seen is what hits.
    #[test]
    fn particles_fly_inside_the_row_s_arc_to_its_reach() {
        let l = layer(&shards(&[]), Beat::Release).unwrap();
        for (reach, arc_deg) in [(200.0_f32, 70.0_f32), (120.0, 40.0), (256.0, 110.0)] {
            let row = Row {
                reach,
                arc_deg,
                ..ROW
            };
            let (mut farthest, mut widest, mut most, mut seen) = (0.0_f32, 0.0_f32, 0, [false; 64]);
            for step in 0..=120 {
                let t = step as f32 / 120.0 * 0.6;
                let flying = alive(&l, &row, t);
                most = most.max(flying.len());
                for (k, p) in flying {
                    seen[k as usize] = true;
                    assert!(p.yaw.abs() <= arc_deg * 0.5, "{k} at {t}: yaw {}", p.yaw);
                    assert!((-6.0..=9.0).contains(&p.pitch), "{k}: pitch {}", p.pitch);
                    assert!(p.out >= 16.0 * 0.6 - 1e-3 && p.out <= reach + 1e-3);
                    assert!((0.0..=12.0).contains(&p.fall) && (0.0..=1.0).contains(&p.fade));
                    assert!(p.r > 1.5 * 0.7 - 1e-4 && p.r <= 1.5);
                    assert!(p.was.0 <= p.out + 1e-4 && p.was.1 <= p.fall + 1e-4);
                    farthest = farthest.max(p.out * p.pitch.to_radians().cos());
                    widest = widest.max(p.yaw.abs());
                }
            }
            // The farthest is the reach within a tenth, the ways fill the arc to its
            // edges, every one of them flew, and no more than the layer's count at once.
            assert!(
                (reach * 0.9..=reach).contains(&farthest),
                "{reach}: {farthest}"
            );
            assert!(widest > arc_deg * 0.5 * 0.9, "{arc_deg}: {widest}");
            assert!(seen.iter().all(|s| *s) && most <= 64 && most > 48, "{most}");
            // Before the first is born and after the last has lived there is nothing.
            assert!(alive(&l, &row, -0.01).is_empty());
            assert!(alive(&l, &row, 0.1 + 0.4).is_empty());
            assert!(l.spent(&row, 0.1 + 0.4) && !l.spent(&row, 0.49) && !l.spent(&row, 0.0));
        }
        // Each has a part of the arc of its own, whatever `n`: few fill it as evenly as
        // many, and no two leave one way.
        let row = Row {
            arc_deg: 70.0,
            ..ROW
        };
        for n in ["1", "2", "5", "14", "64", "96"] {
            let l = layer(&shards(&[("n", n), ("born", "")]), Beat::Release).unwrap();
            let mut parts: Vec<u8> = alive(&l, &row, 0.1)
                .iter()
                .map(|(_, p)| ((p.yaw / 70.0 + 0.5) * l.n as f32) as u8)
                .collect();
            parts.sort_unstable();
            assert_eq!(parts, (0..l.n).collect::<Vec<u8>>(), "{n} particles");
        }
        // A shard is no longer than it is far out (it grows out of its anchor), a mote is
        // as long as it says.
        let long = [("length", "60"), ("born", ""), ("vary", "")];
        let l = layer(&shards(&long), Beat::Release).unwrap();
        let p = l.particle(3, &row, 0.0).unwrap();
        assert_eq!((p.out, p.length), (16.0, 16.0));
        let motes = [long[0], long[1], long[2], ("each", "mote")];
        let l = layer(&shards(&motes), Beat::Release).unwrap();
        assert_eq!(l.particle(3, &row, 0.0).unwrap().length, 60.0);
    }

    /// `sudden` is a warning's word: of what stands, and of nothing else; and an area's own wait
    /// is a length its terms may be of.
    #[test]
    fn what_warns_may_go_at_once() {
        assert!(!layer(&shards(&[]), Beat::Stands).unwrap().sudden);
        let warns = shards(&[("sudden", "true"), ("out", "2 -> 46 over delay")]);
        let l = layer(&warns, Beat::Stands).unwrap();
        assert!(l.sudden);
        let out = l.out.at(&ROW, 1.3, 0.0);
        assert!((out - 46.0).abs() < 1e-3, "{out}");
        assert!(layer(&shards(&[("sudden", "true")]), Beat::Release).is_err());
        assert!(layer(&shards(&[("sudden", "soon")]), Beat::Stands).is_err());
    }

    /// A particle's numbers are its lot's: the same seed draws the same frame on every
    /// machine, another seed another; and a stream goes on, each round on other ways.
    #[test]
    fn particles_are_their_seed_s() {
        let row = Row {
            reach: 200.0,
            arc_deg: 70.0,
            ..ROW
        };
        let l = layer(&shards(&[]), Beat::Release).unwrap();
        let again = layer(&shards(&[]), Beat::Release).unwrap();
        let other = layer(&shards(&[("seed", "8")]), Beat::Release).unwrap();
        assert_eq!(alive(&l, &row, 0.2), alive(&again, &row, 0.2));
        assert_ne!(alive(&l, &row, 0.2), alive(&other, &row, 0.2));
        // The lots are whole numbers mixed: these bits everywhere.
        let lots: Vec<u32> = [(0, 0, 0, 0), (7, 3, 0, 2), (7, 63, 9, 7), (65535, 95, 1, 4)]
            .into_iter()
            .map(|(seed, k, round, i)| lot(seed, k, round, i).to_bits())
            .collect();
        assert_eq!(lots, LOTS, "{lots:#x?}");
        assert!((0..=255).all(|i| (0.0..1.0).contains(&lot(7, i, 0, i))));
        // One particle of the frame, to the bit.
        let p = l.particle(5, &row, 0.2).expect("alive at 0.2 s");
        let bits = [p.yaw, p.pitch, p.out, p.fall, p.r, p.length, p.fade, p.turn].map(f32::to_bits);
        assert_eq!(bits, PARTICLE, "{bits:#x?} {p:?}");
        // A stream: born again every `born`, about as many alive at any time as live
        // through one round, and each round on another way.
        let stream = layer(&shards(&[("again", "true"), ("born", "0.5")]), Beat::Stands).unwrap();
        for t in [0.6_f32, 3.3, 61.7] {
            let n = alive(&stream, &row, t).len();
            assert!((30..=52).contains(&n), "{n} alive at {t}");
        }
        let first = stream.particle(9, &row, 0.3).expect("its first round");
        let second = stream.particle(9, &row, 0.8).expect("its second round");
        assert_ne!(first.yaw, second.yaw);
        assert!(first.yaw.abs() <= 35.0 && second.yaw.abs() <= 35.0);
    }

    /// (Filled from a run: the lots' and one particle's bits.)
    const LOTS: [u32; 4] = [0x3dc8_76c0, 0x3e23_8104, 0x3f6d_f1fe, 0x3ed1_462e];
    const PARTICLE: [u32; 8] = [
        0xc1a2_078e,
        0x40fb_3f20,
        0x42db_129f,
        0x4074_5fc3,
        0x3fa5_070a,
        0x4135_f4ad,
        0x3f2e_8abf,
        0x3f3b_d10b,
    ];

    /// A moment's `lasts`: seconds, or seconds and a time of the beat's row.
    #[test]
    fn a_moment_lasts_seconds_or_the_row_s_time() {
        let sweep = lasts("0.24 + sweep", Beat::Strike).unwrap();
        assert_eq!(sweep.at(&ROW, 0.0, 0.0), 0.10 + 0.24);
        assert_eq!(
            lasts("0.35", Beat::Impact).unwrap().at(&ROW, 0.0, 0.0),
            0.35
        );
        for (text, beat) in [
            ("0.24 + sweep", Beat::Impact),
            ("0.24 + reach", Beat::Strike),
            ("0 -> 1 over 0.2", Beat::Strike),
            ("0", Beat::Impact),
            ("90", Beat::Impact),
            ("soon", Beat::Impact),
        ] {
            assert!(lasts(text, beat).is_err(), "`{text}`");
        }
    }

    /// An ink is sRGB in the table and linear light in a vertex (SORCERESS-KIT.md 0.4).
    #[test]
    fn an_ink_is_converted_to_linear_light() {
        let fire = linear([240.0, 105.0, 25.0]);
        for (c, want) in fire.into_iter().zip([0.871, 0.141, 0.010]) {
            assert!((c - want).abs() < 0.0006, "{fire:?}");
        }
        assert_eq!(linear([255.0, 0.0, 255.0]), [1.0, 0.0, 1.0]);
        // The chosen inks' keys, in their cases' order.
        assert_eq!(Chosen::Side.inks(), ["side/own", "side/ally", "side/foe"]);
        assert_eq!(Chosen::Aspect.inks().len(), 8);
        assert_eq!(Chosen::Aspect.inks()[0], "aspect/fire");
        assert_eq!(Chosen::Element.inks()[0], "slash");
        assert_eq!(
            Ink::parse("silence.E"),
            Some(Ink {
                key: "silence".into(),
                chosen: None,
                tone: Tone::Edge
            })
        );
        assert_eq!(Ink::parse("verb/x.C").map(|i| i.key), Some("verb/x".into()));
        assert!(Ink::parse(".C").is_none() && Ink::parse("a.Q").is_none());
    }
}
