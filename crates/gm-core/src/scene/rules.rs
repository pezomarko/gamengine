//! What a row of the scene table must be (docs/SCENES.md 3.6): the part of the content
//! check that needs no other table. `gm-tools scenes check` adds what does (clips, cues,
//! words, models, a fixture's states) and what a map says (a mark in a wall).

use super::{
    APART, About, BeatKind, CastRule, Frame, MAX_BEATS, MAX_LASTS, MAX_MARKS, MAX_PLAYERS,
    MAX_POINTS, MAX_SETS, MarkSet, Place, Role, SQUAD, SceneDef, Spot, Squads, Stage,
};

fn plain(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= 32
        && key.starts_with(|c: char| c.is_ascii_lowercase())
        && key
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Every fault of a table of rows, in words; empty: it is sound.
pub fn faults(rows: &[SceneDef]) -> Vec<String> {
    let mut out = Vec::new();
    for (n, row) in rows.iter().enumerate() {
        let key = &row.key;
        if rows[..n].iter().any(|r| r.key == *key) {
            out.push(format!("scene {key}: the key is used twice"));
        }
        if let Some(again) = row.again {
            match rows.get(again as usize) {
                None => out.push(format!("scene {key}: `again` names no row")),
                Some(_) if again as usize == n => {
                    out.push(format!("scene {key}: `again` names itself"));
                }
                Some(other) if other.about != row.about => out.push(format!(
                    "scene {key}: `again` names {}, a scene about something else",
                    other.key
                )),
                Some(_) => {}
            }
        }
        out.extend(
            row.faults()
                .into_iter()
                .map(|f| format!("scene {key}: {f}")),
        );
    }
    out
}

impl SceneDef {
    /// The faults of this row alone.
    pub fn faults(&self) -> Vec<String> {
        let mut out = Vec::new();
        if !plain(&self.key) {
            out.push("the key is not plain (a-z, 0-9, _; at most 32)".into());
        }
        let within = |name: &str, v: f32, lo: f32, hi: f32, out: &mut Vec<String>| {
            if !(lo..=hi).contains(&v) {
                out.push(format!("`{name}` is {v}; it is {lo} to {hi}"));
            }
        };
        within("lasts", self.lasts, 0.5, MAX_LASTS, &mut out);
        within("lead", self.lead, 0.15, 0.5, &mut out);
        within("opens", self.opens, 0.1, 0.5, &mut out);
        within("closes", self.closes, 0.1, 0.5, &mut out);
        within("calm", self.calm, 1.0, 10.0, &mut out);
        within("leave_from", self.leave_from, 0.0, 2.0, &mut out);
        within("within", self.within, 0.0, 2048.0, &mut out);
        within("anchor_after", self.anchor_after, 0.0, 2.0, &mut out);
        self.set_faults(&mut out);
        if self.points.len() > MAX_POINTS {
            out.push(format!(
                "{} points; at most {MAX_POINTS}",
                self.points.len()
            ));
        }
        if self.beats.len() > MAX_BEATS {
            out.push(format!("{} beats; at most {MAX_BEATS}", self.beats.len()));
        }
        if self.beats.windows(2).any(|w| w[0].at > w[1].at) {
            out.push("the beats are not in the order of their times".into());
        }
        self.beat_faults(&mut out);
        out
    }

    fn set_faults(&self, out: &mut Vec<String>) {
        if self.sets.is_empty() || self.sets.len() > MAX_SETS + 1 {
            out.push(format!(
                "{} sets of marks; 1 to {}",
                self.sets.len(),
                MAX_SETS + 1
            ));
        }
        let least = match (self.stage, self.cast) {
            (Stage::None, _) => 0,
            (_, CastRule::Party) => MAX_PLAYERS,
            (_, CastRule::Alone) => 1,
        };
        for (n, set) in self.sets.iter().enumerate() {
            let name = if set.name.is_empty() {
                "the row's"
            } else {
                &set.name
            };
            if n > 0 && (!plain(&set.name) || self.sets[..n].iter().any(|s| s.name == set.name)) {
                out.push(format!(
                    "a set's name {:?} is not plain or is used twice",
                    set.name
                ));
            }
            if set.marks.len() < least || set.marks.len() > MAX_MARKS {
                out.push(format!(
                    "{name} marks: {}; {least} to {MAX_MARKS}",
                    set.marks.len()
                ));
            }
            if set.squad.len() > SQUAD {
                out.push(format!(
                    "{name} `squad`: {} places; at most {SQUAD}",
                    set.squad.len()
                ));
            }
            // Bodies are boxes on the world's axes, and a fixture stands square to them:
            // two places are apart when one of the frame's axes parts their boxes. (An
            // anchor that stands askew is the map's check's, with the world's own axes.)
            // Every mark from every other; a squad's places from each other and from their
            // commander's mark. (A squad's place another body stands on is passed over
            // when the cast is seated: the runner's.)
            let apart = |a: glam::Vec3, b: glam::Vec3| {
                let d = (a - b).abs();
                d.x >= APART - 1e-3 || d.y >= APART - 1e-3
            };
            let places = self.places(set);
            for (i, a) in places.iter().enumerate() {
                for b in &places[..i] {
                    let both_marks = a.1 == 0 && b.1 == 0;
                    if (both_marks || a.0 == b.0) && !apart(a.2, b.2) {
                        out.push(format!(
                            "{name} marks: {}.{} and {}.{} stand in each other ({APART} along \
                             one axis parts two bodies)",
                            b.0, b.1, a.0, a.1
                        ));
                    }
                }
            }
        }
    }

    /// Every place a set can seat a body on (mark, slot, where), in a frame at the
    /// world's origin: its marks, and the squad's places behind those a player can stand on.
    pub fn places(&self, set: &MarkSet) -> Vec<(u8, u8, glam::Vec3)> {
        let frame = Frame::new(glam::Vec3::ZERO, 0.0, 1.0);
        let mut out = Vec::new();
        for mark in 0..set.marks.len() as u8 {
            let slots = match self.squads {
                Squads::Seated if (mark as usize) < MAX_PLAYERS => set.squad.len().min(SQUAD) as u8,
                _ => 0,
            };
            for slot in 0..=slots {
                if let Some((at, _)) = self.seat(set, &frame, mark, slot) {
                    out.push((mark, slot, at));
                }
            }
        }
        out
    }

    fn beat_faults(&self, out: &mut Vec<String>) {
        let mut gifts = 0;
        let mut first_shot = None;
        for (n, b) in self.beats.iter().enumerate() {
            let what = format!("beat {n} at {}", b.at);
            let end = b.at + b.secs();
            let cut_by_the_end = matches!(b.kind, BeatKind::Fx(_));
            if b.at < 0.0 {
                out.push(format!("{what}: before the staging"));
            }
            if b.zones() {
                if end > self.lasts + 1e-4 {
                    out.push(format!("{what}: past the end ({end} of {})", self.lasts));
                }
            } else if b.at > self.lasts - self.closes + 1e-4
                || (end > self.lasts + 1e-4 && !cut_by_the_end)
            {
                out.push(format!("{what}: past the end ({end} of {})", self.lasts));
            }
            if self.stage == Stage::None && b.zones() && b.kind != BeatKind::Gift {
                out.push(format!(
                    "{what}: a scene that stages nobody poses, turns and moves nothing"
                ));
            }
            self.kind_faults(&what, &b.kind, out);
            match &b.kind {
                BeatKind::Gift => gifts += 1,
                BeatKind::Shot(_) if first_shot.is_none() => first_shot = Some(b.at),
                _ => {}
            }
        }
        if gifts > 1 {
            out.push(format!("{gifts} gifts; at most one"));
        }
        if first_shot.is_some_and(|at| at > 0.0) {
            out.push("the first shot is not at 0".into());
        }
    }

    fn kind_faults(&self, what: &str, kind: &BeatKind, out: &mut Vec<String>) {
        let mut bad = |why: &str| out.push(format!("{what}: {why}"));
        let role = |who: Role| who != Role::Anchor || self.about == About::Body;
        let no_such_role = "the role `anchor` is only of a scene about a body";
        let mut places: Vec<&Place> = Vec::new();
        match kind {
            BeatKind::Pose { who, secs, .. } => {
                if !role(*who) {
                    bad(no_such_role);
                }
                if *secs < 0.0 {
                    bad("`for` is negative");
                }
            }
            BeatKind::Face { who, to, .. } => {
                if !role(*who) {
                    bad(no_such_role);
                }
                places.push(to);
            }
            BeatKind::State { state, secs, .. } => {
                if self.about != About::Fixture {
                    bad("a `state` in a scene that is not about a fixture");
                }
                if state.is_empty() || *secs < 0.0 {
                    bad("a `state` without a name, or with a negative length");
                }
            }
            BeatKind::Gift => {}
            BeatKind::Shot(s) => {
                if s.stands.is_empty() || s.off <= 0.0 || s.secs <= 0.0 {
                    bad("a shot needs stands, `off` and `secs`");
                }
                if !(s.draw > 0.0 && s.draw <= 1.0) || s.zoom.iter().any(|z| *z <= 0.0) {
                    bad("a shot's `draw` is over 0 and at most 1, its `zoom` over 0");
                }
                if !role(s.behind) {
                    bad(no_such_role);
                }
                places.push(&s.look);
                places.extend(&s.see);
            }
            BeatKind::Thing(t) => {
                if t.secs <= 0.0 || t.size.iter().any(|s| *s < 0.0) || t.size == [0.0, 0.0] {
                    bad("a thing needs `secs` and a `size` over 0");
                }
                places.extend([&t.from, &t.to]);
            }
            BeatKind::Fx(f) => {
                if f.secs <= 0.0 || f.size <= 0.0 || f.rise < 0.0 || f.fall < 0.0 {
                    bad("an fx needs `secs` and a `size` over 0");
                }
                if f.kind == super::FxKind::Sparks && (f.count == 0 || f.each <= 0.0) {
                    bad("sparks need a `count` and `each`");
                }
                places.extend([&f.at, &f.to]);
            }
            BeatKind::Cue { cue, from } => {
                if cue.is_empty() {
                    bad("a cue without a name");
                }
                places.push(from);
            }
            BeatKind::Words {
                key, secs, high, ..
            } => {
                if key.is_empty() || *secs <= 0.0 {
                    bad("words need a key and `secs`");
                }
                let (least, most) = super::WORDS_HIGH_LIMITS;
                if !(least..=most).contains(high) {
                    bad("words stand between 0.14 and 0.8 of the screen's height (`high`)");
                }
            }
            BeatKind::Dark { secs } => {
                if *secs < 0.2 {
                    bad("a dark of under 0.2 s");
                }
            }
        }
        for place in places {
            for spot in [&place.a, &place.b] {
                if let Some(why) = self.spot_fault(spot) {
                    bad(&why);
                }
            }
        }
    }

    fn spot_fault(&self, spot: &Spot) -> Option<String> {
        match spot {
            Spot::Body(who) | Spot::Hands(who) | Spot::Head(who)
                if self.stage == Stage::None && *who != Role::Anchor =>
            {
                Some("a body of the cast in a scene that stages nobody".into())
            }
            Spot::Named(n) if *n as usize >= self.points.len() => {
                Some(format!("point {n} of {} points", self.points.len()))
            }
            Spot::Of(name) if self.about != About::Fixture => Some(format!(
                "`anchor:{name}` in a scene that is not about a fixture"
            )),
            Spot::Body(Role::Anchor) | Spot::Hands(Role::Anchor) | Spot::Head(Role::Anchor)
                if self.about != About::Body =>
            {
                Some("the role `anchor` is only of a scene about a body".into())
            }
            _ => None,
        }
    }
}
