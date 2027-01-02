//! The way on once the journey is walked (START.md 5): one step at a time, as the stages
//! were, and no stage of the rules. The rows of `[[after]]` in the pack's order are the steps,
//! those of them that have a sentence for the tracker in the words table
//! (`stage.after.<key>_step`); one is behind the character when it has been shown it (the
//! client keeps that beside the lessons it has had). Then the tracker says that the rest is
//! its own. In a place the character has been led to, the tracker says what one does there
//! (`<key>_here`): "The Arena is open" was read inside the Arena until 2026-12-25.

use super::*;
use crate::journey_map::on_foot;
use gm_core::build::AfterDef;
use gm_words::{W, find, say};

/// What the client keeps of a step the character has been shown (`settings::Taught`).
pub(crate) fn mark(key: &str) -> String {
    format!("after.{key}")
}

/// A word of a step's.
fn word(key: &str, what: &str) -> Option<&'static str> {
    find("stage", "after", &format!("{key}_{what}"))
}

/// Where a bound character is on it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum On<'p> {
    /// In the place itself, which has its own to say.
    Here(&'p AfterDef),
    /// On the way to the first it has not been shown.
    To(&'p AfterDef),
    /// Shown them all.
    Free,
}

/// `passed`: the trials the character has; `seen`: the steps it was shown; `here`: the zone.
pub(super) fn on<'p>(
    rows: &'p [AfterDef],
    passed: &[String],
    seen: &[String],
    here: &str,
) -> On<'p> {
    let open = |row: &&AfterDef| row.needs.is_empty() || passed.contains(&row.needs);
    let mut rows = rows.iter().filter(open);
    let there = |row: &&AfterDef| row.zone == here && word(&row.key, "here").is_some();
    if let Some(row) = rows.clone().find(there) {
        return On::Here(row);
    }
    let left = |row: &&AfterDef| word(&row.key, "step").is_some() && !seen.contains(&row.key);
    rows.find(left).map_or(On::Free, On::To)
}

/// Where the way goes on for this body.
pub(super) fn now<'p>(o: &Online, pack: &'p ContentPack) -> Option<On<'p>> {
    let journey = o.hud.journey.as_ref().filter(|j| j.bound)?;
    Some(on(&pack.after, &journey.passed, &o.hud.shown, &o.zone_name))
}

/// The step's place in this map: the goal of its own key, else the way to its zone. The smith's
/// is the forge that stands by him: he sells and moves Essences, and the forging is done there.
pub(super) fn goal(row: &AfterDef, here: &str, me: Vec3, marks: &HudMarks) -> Option<GoalFacts> {
    if row.key == "smith" && row.zone == here {
        let far = |at: &Vec3| (*at - me).length();
        let near = marks.forges.iter().copied();
        if let Some(at) = near.min_by(|a, b| far(a).total_cmp(&far(b))) {
            return Some(GoalFacts {
                at,
                name: find("place", "forge", "name")?.to_string(),
                dist: far(&at),
                here: marks.is_here("forge", at, me),
            });
        }
    }
    let way = format!("to:{}", row.zone);
    let own = marks.goals.iter().find(|g| g.key == row.key);
    let there = marks
        .goals
        .iter()
        .find(|g| row.zone != here && g.key == way);
    let (goal, name) = match (own.filter(|_| row.zone == here), there) {
        (Some(goal), _) => (goal, word(&row.key, "at").unwrap_or(&row.name)),
        (None, Some(goal)) => (goal, find("place", &row.zone, "name")?),
        (None, None) => return None,
    };
    Some(GoalFacts {
        at: goal.origin,
        name: name.to_string(),
        dist: (goal.origin - me).length(),
        here: marks.is_here(&goal.key, goal.origin, me),
    })
}

pub(super) fn tally(hud: &HudState) -> Option<ShareFacts> {
    let (a, b) = (hud.kills, hud.deaths);
    (a + b > 0).then(|| ShareFacts {
        line: say(W::StageAfterTally, &[("a", a.into()), ("b", b.into())]),
        bar: None,
    })
}

fn way_to(row: &AfterDef, here: &str, foot: &[(String, &'static str)]) -> Option<String> {
    if row.zone == here {
        return word(&row.key, "step").map(str::to_string);
    }
    if let Some(the) = on_foot(foot, &row.zone) {
        let place = gm_words::capital(crate::words::place(&row.zone).1);
        let said = [("place", place.as_str().into()), ("the", the.into())];
        return Some(say(W::StageAfterFoot, &said));
    }
    word(&row.key, "away")
        .or_else(|| word(&row.key, "step"))
        .map(str::to_string)
}

/// The objective's paper of it: in the place itself also how many the own hand felled there and
/// how often the own body fell; on the way to the smith what he would make, and for how much.
pub(super) fn tracker(
    o: &Online,
    pack: &ContentPack,
    at: On<'_>,
    goal: Option<&GoalFacts>,
    foot: &[(String, &'static str)],
) -> Option<TrackerFacts> {
    let here = o.zone_name.as_str();
    let offer = match at {
        On::To(row) if row.key == "smith" => o.hud.smith.known.as_ref(),
        _ => None,
    };
    let (costs, lacks) = offer.map_or((None, None), |offer| {
        let drops = smith::drops(pack);
        let drops = drops.as_ref().map(|(who, coin)| (who.as_str(), *coin));
        // (What the smith takes to move the Essence: the pack's row, journey.toml `[essence]`.)
        let essence = i64::from(pack.essence_fee);
        smith::said(offer, drops, o.worn.essence.map(|_| essence))
    });
    let named = |row: &AfterDef| word(&row.key, "at").unwrap_or(&row.name).to_string();
    Some(match at {
        On::Here(row) => TrackerFacts {
            title: named(row),
            task: word(&row.key, "here")?.to_string(),
            share: tally(&o.hud),
            ..TrackerFacts::default()
        },
        On::To(row) => TrackerFacts {
            title: named(row),
            task: way_to(row, here, foot)?,
            share: costs.map(|line| ShareFacts { line, bar: None }),
            notes: lacks.into_iter().collect(),
            place: goal.map(|g| (g.name.clone(), g.far())),
            ..TrackerFacts::default()
        },
        On::Free => TrackerFacts {
            title: find("stage", "after", "name")?.to_string(),
            task: find("stage", "after", "do")?.to_string(),
            ..TrackerFacts::default()
        },
    })
}

impl App {
    /// What of the way on the character has been shown by now: the smith's is by opening his
    /// forge, a place by standing in it. The first time it stands in one that has more to
    /// say than its name (the Arena: who fights whom, that there is no round and no prize, how
    /// one leaves), that is told in a banner.
    pub(in crate::app) fn way_on(&mut self) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let (Some(pack), Some(true)) = (&o.pack, o.hud.journey.as_ref().map(|j| j.bound)) else {
            return;
        };
        let (who, taught) = (self.opts.name.as_str(), &mut self.settings.taught);
        let forge = self.screens.forge.is_some();
        for row in &pack.after {
            if o.hud.shown.contains(&row.key) || word(&row.key, "step").is_none() {
                continue;
            }
            let mark = mark(&row.key);
            let stands = row.key == o.zone_name && row.zone == o.zone_name;
            if !taught.had(who, &mark) {
                if !(stands || (row.key == "smith" && forge)) {
                    continue;
                }
                taught.learn(who, &mark);
                if stands && let Some(line) = word(&row.key, "first") {
                    let banner = crate::notice::Banner {
                        name: word(&row.key, "at").unwrap_or(&row.name).to_string(),
                        fixed: true,
                        line: line.to_string(),
                        done: word(&row.key, "rules").unwrap_or_default().to_string(),
                        next: word(&row.key, "leave").unwrap_or_default().to_string(),
                        ..crate::notice::Banner::default()
                    };
                    self.screens.notices.arrive_told(&o.zone_name, banner);
                }
            }
            o.hud.shown.push(row.key.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows as the content has them.
    fn rows() -> Vec<AfterDef> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        gm_content::load_dir(std::path::Path::new(dir), crate::describe::RATE)
            .expect("the content")
            .after
    }

    fn key(on: On<'_>) -> (&'static str, String) {
        match on {
            On::Here(row) => ("here", row.key.clone()),
            On::To(row) => ("to", row.key.clone()),
            On::Free => ("free", String::new()),
        }
    }

    #[test]
    fn the_way_goes_on_one_step_at_a_time_the_smith_first() {
        let rows = rows();
        let passed = vec![gm_net::control::RITE.to_string()];
        let is = |seen: &[&str], here: &str| {
            let seen: Vec<String> = seen.iter().map(|s| s.to_string()).collect();
            key(on(&rows, &passed, &seen, here))
        };
        assert_eq!(is(&[], "town"), ("to", "smith".to_string()));
        assert_eq!(is(&[], "dungeon"), ("to", "smith".to_string()));
        assert_eq!(is(&["smith"], "town"), ("to", "arena".to_string()));
        assert_eq!(is(&["smith", "arena"], "town"), ("free", String::new()));
        // In the Arena it says what one does there, whatever is left, and every time.
        assert_eq!(is(&[], "arena"), ("here", "arena".to_string()));
        assert_eq!(
            is(&["smith", "arena"], "arena"),
            ("here", "arena".to_string())
        );
        // What a trial opens is no step before it.
        assert_eq!(
            key(on(&rows, &[], &["smith".into()], "town")),
            ("free", String::new())
        );
    }

    #[test]
    fn the_arena_counts_since_one_came_to_it() {
        let (me, foe) = (7, 9);
        let mut hud = HudState::default();
        let said = |hud: &HudState| tally(hud).map(|share| share.line);
        hud.killed(Some(me), foe, 12);
        hud.killed(None, foe, me);
        assert_eq!(said(&hud), None);
        hud.killed(Some(me), me, foe);
        let first = "Kills since you came: 0. Deaths: 1.";
        assert_eq!(said(&hud).as_deref(), Some(first));
        hud.killed(Some(me), foe, me);
        hud.killed(Some(me), me, me);
        let then = "Kills since you came: 1. Deaths: 2.";
        assert_eq!(said(&hud).as_deref(), Some(then));
        assert_eq!(said(&hud.in_another_zone()), None);
    }

    #[test]
    fn every_step_says_where_it_is_and_leads_there() {
        let marks = HudMarks {
            goals: ["smith", "to:arena"]
                .map(|key| gm_bsp::areas::Goal {
                    key: key.into(),
                    origin: Vec3::new(320.0, 0.0, 0.0),
                })
                .to_vec(),
            ..HudMarks::default()
        };
        let rows = rows();
        for (row, name) in [(&rows[0], "Smith"), (&rows[1], "Arena")] {
            assert!(word(&row.key, "step").is_some() && word(&row.key, "away").is_some());
            let goal = goal(row, "town", Vec3::ZERO, &marks).expect("a mark in the town");
            assert_eq!((goal.name.as_str(), goal.dist), (name, 320.0));
            assert_eq!(goal_none(row), None, "a map without one shows none");
        }
        // Where the map has a forge the smith's step leads to that: he sells, it forges.
        let marks = HudMarks {
            forges: vec![Vec3::new(900.0, 0.0, 0.0), Vec3::new(0.0, 400.0, 0.0)],
            ..marks
        };
        let forge = goal(&rows[0], "town", Vec3::ZERO, &marks).expect("a forge");
        assert_eq!((forge.name.as_str(), forge.dist), ("Forge", 400.0));
        assert!(
            ["here", "first", "rules", "leave"]
                .iter()
                .all(|k| word("arena", k).is_some())
        );
    }

    #[test]
    fn the_arena_behind_a_door_of_the_land_is_gone_to_on_foot() {
        let rows = rows();
        let foot = [("arena".to_string(), "the City")];
        let said = |here: &str, foot: &[(String, &'static str)]| {
            way_to(&rows[1], here, foot).expect("a sentence")
        };
        let on_foot = "The Arena is open to you. Its door is in the City: go there on foot.";
        assert_eq!(said("town", &foot), on_foot);
        for here in ["town", "dungeon"] {
            let by_travel = "The Arena is open to you. Travel goes there.";
            assert_eq!(said(here, &[]), by_travel);
        }
        assert!(!said("arena", &foot).contains("foot"));
    }

    #[test]
    fn a_land_says_in_which_of_its_zones_a_door_stands() {
        let zone = |key: &str, x: i32| gm_land::regions::Zone {
            key: key.into(),
            outline: vec![[x, 0], [x + 100, 0], [x + 100, 100], [x, 100]],
            air: Vec::new(),
        };
        let door = |to: &str, x: f32| gm_bsp::Travel {
            to: to.into(),
            origin: Vec3::new(x, 50.0, 0.0),
            radius: 96.0,
        };
        let mut marks = HudMarks {
            travels: vec![door("arena", 150.0), door("dungeon", 50.0)],
            ..HudMarks::default()
        };
        marks.on_land(&[zone("monastery_valley", 0), zone("city", 100)]);
        assert_eq!(on_foot(&marks.foot, "arena"), Some("the City"));
        assert_eq!(on_foot(&marks.foot, "dungeon"), Some("Monastery Valley"));
        assert_eq!(on_foot(&marks.foot, "town"), None);
    }

    fn goal_none(row: &AfterDef) -> Option<GoalFacts> {
        goal(row, "arena", Vec3::ZERO, &HudMarks::default())
    }
}
