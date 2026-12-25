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

/// The row's own numbers a term may scale by: a blow's reach, a bolt's or an area's
/// radius, a bolt's speed, and the row's times in seconds (its wind-up, its active window,
/// `sweep`, the least a blade is seen to pass in: the active window and no less than
/// [`SWEEP_SECS`], and its cast). A cast has the numbers of the area it will make (a
/// cone's length as its `reach`, a disc's `radius`): what its telegraph is drawn from.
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
}

/// A blade passes in at least this long, however short the active window (three frames
/// would not be seen).
pub const SWEEP_SECS: f32 = 0.10;
/// The least span a ramp runs over: a wind-up of no time is full at once.
pub const LEAST_SPAN: f32 = 0.02;

impl Unit {
    pub const NAMED: [Unit; 7] = [
        Unit::Reach,
        Unit::Radius,
        Unit::Speed,
        Unit::Windup,
        Unit::Active,
        Unit::Sweep,
        Unit::Cast,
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
        }
    }

    pub fn named(name: &str) -> Option<Unit> {
        Unit::NAMED.into_iter().find(|u| u.name() == name)
    }

    /// Whether it is one of the row's times.
    pub fn is_time(self) -> bool {
        matches!(self, Unit::Windup | Unit::Active | Unit::Sweep | Unit::Cast)
    }

    /// Whether a beat's subject has this number.
    pub fn of(self, beat: Beat) -> bool {
        match self {
            Unit::One => true,
            Unit::Windup | Unit::Active | Unit::Sweep => {
                matches!(beat, Beat::Windup | Beat::Strike | Beat::Recovery)
            }
            Unit::Reach => Unit::Windup.of(beat) || matches!(beat, Beat::Cast | Beat::Release),
            Unit::Cast => matches!(beat, Beat::Cast | Beat::Cut),
            Unit::Radius => {
                matches!(beat.subject(), Subject::Bolt | Subject::Place) || beat == Beat::Cast
            }
            Unit::Speed => beat.subject() == Subject::Bolt,
        }
    }
}

/// The row's own numbers, as the frame gives them for the thing a beat dresses; what the
/// thing has none of is 0. A cast's and its release's `reach` and `arc_deg` are its cone's
/// (its length, and its whole angle), its `radius` its disc's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Row {
    pub reach: f32,
    pub arc_deg: f32,
    pub radius: f32,
    pub speed: f32,
    pub windup: f32,
    pub active: f32,
    pub cast: f32,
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
/// A, B:  NUMBER | [NUMBER x] UNIT [least NUMBER]      UNIT: reach radius speed windup active sweep cast
/// SPAN:  SECONDS | windup | active | sweep | cast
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
                    // (From its `after`, as its second part is: a flare that begins late
                    // is nothing until then.)
                    let first = match self.rate > 0.0 {
                        true => (t * self.rate).fract(),
                        false => {
                            let since = match self.after {
                                Some(after) => t - after.of(row, own),
                                None => t,
                            };
                            (since / self.over.of(row, own).max(LEAST_SPAN)).clamp(0.0, 1.0)
                        }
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
    /// A mark on the surface a thing met: dark in the middle, nothing at its rim.
    Disc,
}

impl Shape {
    pub const ALL: [Shape; 10] = [
        Shape::Sector,
        Shape::Band,
        Shape::Edges,
        Shape::Wall,
        Shape::Glint,
        Shape::Trail,
        Shape::Rays,
        Shape::Tongue,
        Shape::Ring,
        Shape::Disc,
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
            Shape::Disc => "disc",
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
                ("dash", false),
                ("teeth", false),
            ],
            Shape::Edges => &[
                ("r", true),
                ("width", false),
                ("z", false),
                ("arc", false),
                ("sweep", false),
                ("dash", false),
                ("teeth", false),
            ],
            Shape::Wall => &[("r", true), ("height", true), ("rise", false)],
            Shape::Glint => &[
                ("r", true),
                ("n", false),
                ("round", false),
                ("arc", false),
                ("out", false),
                ("turn", false),
                ("spin", false),
                ("rise", false),
                ("fling", false),
                ("back", false),
            ],
            Shape::Trail => &[("length", true), ("half", true)],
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
                ("arc", false),
                ("out", false),
                ("turn", false),
                ("spin", false),
                ("rise", false),
                ("fling", false),
                ("behind", false),
            ],
            Shape::Disc => &[("r", true)],
            Shape::Ring => &[
                ("n", true),
                ("r", true),
                ("half", true),
                ("turn", false),
                ("skip", false),
            ],
        }
    }

    /// Whether the shape is the straight sides of an arc: the row's own where it names none.
    pub fn sides_of_an_arc(self) -> bool {
        self == Shape::Edges
    }

    /// Whether the shape may be laid in copies round its anchor.
    pub fn in_copies(self) -> bool {
        matches!(self, Shape::Glint | Shape::Tongue)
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
    /// A point of the table (`[[point]]`): of what a hand holds, as the pose has it.
    Point(String),
    /// Where the area a body casts will land, as far as a client can know it (the zone's
    /// own aim, traced in the client's picture); the body's feet where it cannot.
    Aim,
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
    pub const NAMED: [Anchor; 11] = [
        Anchor::Aim,
        Anchor::Feet,
        Anchor::Chest,
        Anchor::Over,
        Anchor::Eye,
        Anchor::Spawn,
        Anchor::PalmL,
        Anchor::PalmR,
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
            Anchor::Point(key) => key,
            Anchor::Aim => "aim",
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
        matches!(self, Anchor::PalmL | Anchor::PalmR | Anchor::Point(_))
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

/// The arc a sector or a band is drawn over, and copies on the floor are laid over.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Arc {
    /// The row's own arc, about the body's facing: a blow's, or the cone a cast will make.
    Row,
    /// All round.
    Round,
    /// So many degrees, about the body's facing.
    Deg(f32),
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
pub const MAX_LASTS: f32 = 30.0;
pub const MAX_COPIES: u8 = 64;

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
    /// How far the first ray is turned, in radians (the table says degrees).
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
    /// A band or a standing side in pieces: so many units of it, then so many of none.
    pub dash: Option<[f32; 2]>,
    /// A band or a standing side as teeth: triangles so wide, from its foot to its top; 0:
    /// none.
    pub teeth: f32,
    /// Whether the straight sides stand (`z`), where they would lie on the floor (`width`).
    pub standing: bool,
    /// How far a copy has risen over where it stands; with `loop`, each copy a share of
    /// the loop after the one before.
    pub rise: Option<Term>,
    /// Copies thrown from where they stand: out and up, in units a second, and what pulls
    /// them down, in units a second squared.
    pub fling: Option<[f32; 3]>,
    /// Copies at a bolt's past places: each so many seconds before the one before, fallen
    /// as an ember falls and thinner with its age; 0: none.
    pub back: f32,
    /// Tongues lying back along a bolt's way, each so many units behind the one before; 0:
    /// none.
    pub behind: f32,
    /// How far toward the eye from where it stands it is drawn: a glow on a thing's
    /// surface, which would be hidden inside the thing.
    pub fore: f32,
    /// Drawn only where its body is seen from outside (`seen = "outside"`): not for the
    /// own body in the first person, where there is no body for it to stand round.
    pub outside: bool,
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
        const EVERY: [&str; 10] = [
            "shape", "at", "ink", "alpha", "fade", "for", "lift", "off", "fore", "seen",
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
        let at = get("at").ok_or(Problem::Missing("at"))?;
        // (A release is an area landing at its place, or a bolt leaving a body: either's.)
        let stands = |a: &Anchor| {
            a.subject() == beat.subject() || (beat == Beat::Release && a.subject() == Subject::Body)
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
        // A term of a field: read, of numbers this beat's thing has, with a span to run over.
        let term = |name: &'static str, text: &str| -> Result<Term, Problem> {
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
            if term.runs_over_the_beat() && beat.span().is_none() && !lasts {
                return Err(Problem::Value(
                    name,
                    text.to_string(),
                    "a ramp with a span (`over` or `loop`: this beat has no time of its own)",
                ));
            }
            Ok(term)
        };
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
            // (The straight sides are the row's arc's where they name none.)
            None if shape.sides_of_an_arc() => Arc::Row,
            None | Some("round") => Arc::Round,
            Some("row") => Arc::Row,
            Some(other) => match other.parse::<f32>() {
                Ok(deg) if deg > 0.0 && deg <= 360.0 => Arc::Deg(deg),
                _ => {
                    return Err(Problem::Value(
                        "arc",
                        other.to_string(),
                        "`row` (the row's own arc), `round`, or degrees about the facing (over 0, \
                         at most 360)",
                    ));
                }
            },
        };
        let said = get("arc").unwrap_or_default().to_string();
        if arc == Arc::Row && !Unit::Reach.of(beat) {
            return Err(Problem::Value(
                if get("arc").is_some() { "arc" } else { "shape" },
                if get("arc").is_some() {
                    "row"
                } else {
                    shape.name()
                }
                .to_string(),
                "of this beat: only a blow and a cast have an arc of their own",
            ));
        }
        if matches!(arc, Arc::Deg(_)) && at.subject() != Subject::Body {
            return Err(Problem::Value(
                "arc",
                said,
                "said of a layer on a body: the degrees are about its facing",
            ));
        }
        if shape.in_copies() && get("arc").is_some() && get("round") != Some("floor") {
            return Err(Problem::Value(
                "arc",
                said,
                "said of copies laid on the floor (`round = \"floor\"`)",
            ));
        }
        // (A swept arc all round begins at the bearing that points back at the body.)
        let sweep = share("sweep")?;
        if shape.sides_of_an_arc() && arc == Arc::Round && sweep.is_none() {
            return Err(Problem::Value(
                "arc",
                "round".to_string(),
                "an arc with sides: all round has none until it is swept (`sweep`)",
            ));
        }
        let standing = shape.sides_of_an_arc() && get("z").is_some();
        if shape.sides_of_an_arc() {
            match (get("width"), get("z")) {
                (None, None) => return Err(Problem::Missing("width")),
                (Some(_), Some(_)) => return Err(Problem::Both("width", "z")),
                _ => {}
            }
        }
        let dash = match list("dash")[..] {
            [] => None,
            [on, off] => {
                let (on, off) = (number("dash", on)?, number("dash", off)?);
                if !(on > 0.0 && on <= MAX_UNITS) {
                    return Err(Problem::Range(
                        "dash",
                        on,
                        "over 0 and at most 4096 units of it",
                    ));
                }
                if !(0.0..=MAX_UNITS).contains(&off) {
                    return Err(Problem::Range("dash", off, "from 0 to 4096 units of none"));
                }
                Some([on, off])
            }
            _ => {
                return Err(Problem::Value(
                    "dash",
                    list("dash").join(" | "),
                    "two numbers: units of it, then units of none",
                ));
            }
        };
        let teeth = within("teeth", (1.0, 256.0), "from 1 to 256 units wide")?;
        if dash.is_some() && teeth > 0.0 {
            return Err(Problem::Both("dash", "teeth"));
        }
        if (dash.is_some() || teeth > 0.0) && shape.sides_of_an_arc() && !standing {
            return Err(Problem::Value(
                if dash.is_some() { "dash" } else { "teeth" },
                get(if dash.is_some() { "dash" } else { "teeth" })
                    .unwrap_or_default()
                    .to_string(),
                "said of sides that stand (`z`)",
            ));
        }
        for name in ["back", "behind"] {
            if get(name).is_some() && at != Anchor::Bolt {
                return Err(Problem::Value(
                    name,
                    get(name).unwrap_or_default().to_string(),
                    "said of a layer on a bolt (`at = \"bolt\"`)",
                ));
            }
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
            Some(text) => match text.parse::<u8>() {
                Ok(n) if (1..=MAX_COPIES).contains(&n) => n,
                _ => {
                    return Err(Problem::Value(
                        "n",
                        text.to_string(),
                        "a whole number from 1 to 64",
                    ));
                }
            },
        };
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
            dash,
            teeth,
            standing,
            rise: match get("rise") {
                None => None,
                Some(_) => Some(ranged(
                    "rise",
                    0.0,
                    (-MAX_UNITS, MAX_UNITS),
                    "within 4096 units",
                )?),
            },
            fling: match list("fling")[..] {
                [] => None,
                [out, up, fall] => {
                    let f = [
                        number("fling", out)?,
                        number("fling", up)?,
                        number("fling", fall)?,
                    ];
                    if let Some(v) = f[..2].iter().find(|v| v.abs() > MAX_UNITS) {
                        return Err(Problem::Range("fling", *v, "within 4096 units a second"));
                    }
                    if !(0.0..=MAX_UNITS).contains(&f[2]) {
                        return Err(Problem::Range(
                            "fling",
                            f[2],
                            "from 0 to 4096 units a second squared (the fall)",
                        ));
                    }
                    Some(f)
                }
                _ => {
                    return Err(Problem::Value(
                        "fling",
                        list("fling").join(" | "),
                        "three numbers: out and up in units a second, the fall in units a second \
                         squared",
                    ));
                }
            },
            back: within("back", (0.001, 2.0), "over 0 and at most 2 seconds")?,
            behind: within("behind", (0.5, 256.0), "from 0.5 to 256 units")?,
            fore: within("fore", (0.0, 64.0), "from 0 to 64 units toward the eye")?,
            outside: match get("seen") {
                None | Some("always") => false,
                Some("outside") => true,
                Some(other) => {
                    return Err(Problem::Value(
                        "seen",
                        other.to_string(),
                        "`outside` (only where its body is seen from outside) or `always`",
                    ));
                }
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
    };

    fn term(text: &str) -> Term {
        Term::parse(text).unwrap_or_else(|p| panic!("`{text}`: {p}"))
    }

    /// The beats are the sound's where they are the same moment (FEEL.md 2), by the same
    /// names, and one more that only a look has.
    #[test]
    fn the_beats_are_the_sound_s_and_one_more() {
        for beat in crate::sound::Beat::ALL {
            assert!(Beat::named(beat.name()).is_some(), "{}", beat.name());
        }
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
        said(
            sector(&[("arc", "row")]),
            "only a blow and a cast have an arc of their own",
        );
        said(sector(&[("arc", "400")]), "arc `400` is not `row`");
        said(
            sector(&[("arc", "90")]),
            "said of a layer on a body: the degrees are about its facing",
        );
        // (All round, an arc is swept from the bearing that points back at the body.)
        assert!(sector(&[("arc", "round"), ("sweep", "0 -> 1 over 0.2")]).is_ok());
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
        // The edges are a blow's.
        let edges = [
            ("shape", "edges"),
            ("at", "impact"),
            ("r", "radius"),
            ("width", "2"),
            ("ink", "a"),
        ];
        said(
            layer(&edges, Beat::Stands).map_err(|p| p.to_string()),
            "only a blow and a cast have an arc of their own",
        );
        // What a telegraph adds (LOOK.md 13.15): each field's refusal.
        let cast = |shape: &'static str, more: &[(&'static str, &'static str)]| {
            let mut f = vec![("shape", shape), ("at", "aim"), ("ink", "a")];
            f.extend(more.iter().copied());
            layer(&f, Beat::Cast).map_err(|p| p.to_string())
        };
        let band = [("arc", "row"), ("r", "reach"), ("z", "0 | 8")];
        let more = |base: &[(&'static str, &'static str)],
                    more: &[(&'static str, &'static str)]| {
            let mut f = base.to_vec();
            f.extend(more.iter().copied());
            f
        };
        assert!(cast("band", &more(&band, &[("dash", "40 | 24")])).is_ok());
        assert!(cast("band", &more(&band, &[("teeth", "16")])).is_ok());
        said(
            cast("band", &more(&band, &[("dash", "40")])),
            "dash `40` is not two numbers",
        );
        said(
            cast("band", &more(&band, &[("dash", "0 | 24")])),
            "dash 0 is not over 0",
        );
        said(
            cast("band", &more(&band, &[("teeth", "0.5")])),
            "teeth 0.5 is not from 1 to 256 units wide",
        );
        said(
            cast(
                "band",
                &more(&band, &[("teeth", "16"), ("dash", "40 | 24")]),
            ),
            "`dash` and `teeth` cannot both be said",
        );
        said(cast("edges", &[("r", "reach")]), "no `width`");
        said(
            cast("edges", &[("r", "reach"), ("width", "2"), ("z", "0 | 8")]),
            "`width` and `z` cannot both be said",
        );
        said(
            cast("edges", &[("r", "reach"), ("width", "2"), ("teeth", "16")]),
            "said of sides that stand",
        );
        said(
            cast(
                "edges",
                &[("r", "radius"), ("width", "2"), ("arc", "round")],
            ),
            "all round has none until it is swept",
        );
        let glints = [("r", "2"), ("n", "3")];
        said(
            cast("glint", &more(&glints, &[("arc", "48")])),
            "said of copies laid on the floor",
        );
        said(
            cast("glint", &more(&glints, &[("back", "0.05")])),
            "said of a layer on a bolt",
        );
        said(
            cast("glint", &more(&glints, &[("fling", "60 | 80")])),
            "fling `60 | 80` is not three numbers",
        );
        said(
            cast("glint", &more(&glints, &[("fling", "60 | 80 | -1")])),
            "fling -1 is not from 0 to 4096 units a second squared",
        );
        said(
            cast("glint", &more(&glints, &[("rise", "0 -> 5000")])),
            "rise 5000 is not within 4096 units",
        );
        said(cast("disc", &[]), "no `r`, which this shape needs");
        said(
            cast("glint", &more(&glints, &[("fore", "100")])),
            "fore 100 is not from 0 to 64 units toward the eye",
        );
        said(
            cast("glint", &more(&glints, &[("seen", "inside")])),
            "seen `inside` is not `outside`",
        );
        let fore = cast(
            "glint",
            &more(&glints, &[("fore", "8"), ("seen", "outside")]),
        )
        .unwrap();
        assert_eq!((fore.fore, fore.outside), (8.0, true));
    }

    /// A flare that begins late (`after`) is nothing until then, rises in the first quarter
    /// of its span from there and falls over the rest: a row of flames after the row before.
    #[test]
    fn a_flare_that_begins_late_is_nothing_until_then() {
        let late = term("24 -> 0 flare after 0.04 over 0.32");
        for (t, want) in [
            (0.0, 0.0),
            (0.03, 0.0),
            (0.04, 0.0),
            (0.12, 24.0),
            (0.36, 0.0),
        ] {
            let got = late.at(&ROW, t, 0.45);
            assert!((got - want).abs() < 1e-4, "at {t}: {got}");
        }
        let (rising, falling) = (late.at(&ROW, 0.08, 0.45), late.at(&ROW, 0.24, 0.45));
        assert!(rising > 12.0 && rising < 24.0 && falling > 0.0 && falling < 24.0);
        // Without `after` it is as it was.
        let flare = term("12 -> 4 flare over 0.3");
        assert_eq!(flare.at(&ROW, 0.075, 0.3), 12.0);
        assert_eq!(flare.at(&ROW, 0.3, 0.3), 4.0);
    }

    /// LOOK.md 13.15: a telegraph's layers read. A cast has the numbers of the area it will
    /// make (a cone's reach and arc, a disc's radius) and where it will land (`aim`); a rim
    /// stands in dashes or in teeth; sides stand; an arc may be said in degrees; copies
    /// rise, are flung, trail a bolt.
    #[test]
    fn a_telegraph_s_layers_read() {
        let read = |fields: &[(&str, &str)], beat: Beat| {
            layer(fields, beat).unwrap_or_else(|p| panic!("{fields:?}: {p}"))
        };
        let cone = read(
            &[
                ("shape", "sector"),
                ("at", "feet"),
                ("arc", "row"),
                ("r", "0 -> reach"),
                ("width", "4"),
                ("ink", "fire.C"),
            ],
            Beat::Cast,
        );
        assert_eq!((cone.arc, cone.at.clone()), (Arc::Row, Anchor::Feet));
        let rim = read(
            &[
                ("shape", "band"),
                ("at", "aim"),
                ("arc", "round"),
                ("r", "radius"),
                ("z", "0 | 8"),
                ("dash", "40 | 24"),
                ("for", "ally"),
                ("ink", "silence.E | silence.C"),
            ],
            Beat::Cast,
        );
        assert_eq!(
            (rim.at.clone(), rim.dash),
            (Anchor::Aim, Some([40.0, 24.0]))
        );
        assert!(!Anchor::Aim.posed() && Anchor::Aim.subject() == Subject::Body);
        let sides = read(
            &[
                ("shape", "edges"),
                ("at", "feet"),
                ("r", "reach"),
                ("z", "0 | 8"),
                ("teeth", "16"),
                ("ink", "fire"),
            ],
            Beat::Cast,
        );
        assert_eq!(
            (sides.arc, sides.standing, sides.teeth),
            (Arc::Row, true, 16.0)
        );
        let hand = read(
            &[
                ("shape", "edges"),
                ("at", "aim"),
                ("arc", "round"),
                ("sweep", "0 -> 1"),
                ("r", "radius"),
                ("width", "3"),
                ("ink", "silence.C"),
            ],
            Beat::Cast,
        );
        assert!(hand.sweep.is_some() && !hand.standing);
        let guard = read(
            &[
                ("shape", "band"),
                ("at", "feet"),
                ("arc", "90"),
                ("r", "26"),
                ("z", "30 | 44"),
                ("ink", "parry"),
                ("fade", "1 -> 0 over 0.15"),
            ],
            Beat::Open,
        );
        assert_eq!(guard.arc, Arc::Deg(90.0));
        let fan = read(
            &[
                ("shape", "tongue"),
                ("at", "feet"),
                ("round", "floor"),
                ("arc", "48"),
                ("n", "5"),
                ("out", "60"),
                ("height", "24"),
                ("half", "5"),
                ("ink", "fire.C | fire"),
            ],
            Beat::Release,
        );
        assert_eq!((fan.arc, fan.floor, fan.n), (Arc::Deg(48.0), true, 5));
        let embers = read(
            &[
                ("shape", "glint"),
                ("at", "bolt"),
                ("n", "3"),
                ("back", "0.05"),
                ("r", "1.5"),
                ("ink", "fire.C"),
            ],
            Beat::Travel,
        );
        assert_eq!(embers.back, 0.05);
        let flung = read(
            &[
                ("shape", "glint"),
                ("at", "impact"),
                ("n", "3"),
                ("round", "floor"),
                ("fling", "60 | 80 | 120"),
                ("rise", "0 -> 4 over 0.2"),
                ("r", "1.5"),
                ("ink", "fire.C"),
            ],
            Beat::ImpactBody,
        );
        assert_eq!(flung.fling, Some([60.0, 80.0, 120.0]));
        assert!(flung.rise.is_some());
        let scorch = read(
            &[
                ("shape", "disc"),
                ("at", "impact"),
                ("r", "6"),
                ("ink", "scorch"),
            ],
            Beat::Impact,
        );
        assert_eq!(scorch.shape, Shape::Disc);
        // A cast has its area's numbers, and a release on the body its cone's.
        assert!(Unit::Reach.of(Beat::Cast) && Unit::Radius.of(Beat::Cast));
        assert!(Unit::Reach.of(Beat::Release) && !Unit::Reach.of(Beat::Hit));
        assert!(!Unit::Windup.of(Beat::Cast) && !Unit::Radius.of(Beat::Windup));
    }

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
