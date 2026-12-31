//! The kits a body moves with, read from the content (TB-233, docs/WORLD.md 16): for every
//! character the content lets one make (each body, each control style, each element or none,
//! each weapon in the right hand, its Essence in it), the moves of its kit that carry a body
//! (gm-core's `MoveSelf`: the Leap, Blink, the Dash, the Bull Rush) and the haste it puts on
//! itself; and the haste one character puts on another. The kit is gm-core's own
//! (`Sheet::wearing` over gm-content's `worn_of`), its speed the body's with every free point
//! in agility; no kit's number is written here, so a skill the content adds or changes moves
//! the check.
//!
//! The shut valley's check flies the strongest of them (`front`): a kit is left out only when
//! a kit flown runs at least as fast and flies every press set of the one left out (its
//! `Family`, TB-233 after the tester's read), which is said beside.

use std::path::Path;

use anyhow::{Context, Result};
use gm_content::looks::Looks;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::matrix::{Aspects, Attributes, Element};
use gm_core::vocab::{Ability, Mode, MoveKind, Status, StatusTarget, Trigger, Verb};

/// A move of a kit that carries a body: the ability's key, gm-core's verb, and its cooldown
/// in ticks at 64 a second (the rate the content is compiled at, `TickRate::COMBAT`).
#[derive(Clone, Debug, PartialEq)]
pub struct Move {
    pub key: String,
    pub kind: MoveKind,
    pub cooldown: u32,
    /// Its place among the sheet's actives, as a frame presses it (`Input::ability`, from 1).
    pub slot: u8,
}

/// The press sets a kit's flights are made of (`flights::Body`): a Leap in the jump's next
/// frame (and again at each cooldown, or not), else a Dash or a Bull Rush there, else nothing
/// but the jump; each with its Blink at one of two air ticks, or none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Leap,
    Rush,
    Plain,
}

impl Family {
    pub fn name(self) -> &'static str {
        match self {
            Family::Leap => "leap",
            Family::Rush => "rush",
            Family::Plain => "plain",
        }
    }
}

/// What one character moves with.
#[derive(Clone, Debug)]
pub struct Kit {
    /// The first character read that holds it: body, weapon, element, control style.
    pub who: String,
    /// How many characters hold it.
    pub holders: usize,
    /// The body's ground speed (units a second), every free point in agility, nothing worn
    /// (armour only slows).
    pub speed: f32,
    /// The haste on it (a status's magnitude; two do not add, the larger stays), and the
    /// ability it is of: the kit's own, or with an ally the larger of its own and the ally's.
    pub haste: f32,
    pub haste_by: String,
    /// The kit's actives that move a body.
    pub moves: Vec<Move>,
    /// Abilities of the kit that move a body and are not an active (none in the content of
    /// 2026-12-31): the check's flight presses actives only.
    pub unpressed: Vec<String>,
    /// The first holder's sheet, gm-core's own, which a flight on `step_mover` runs.
    pub sheet: Sheet,
}

impl Kit {
    /// Its speed with the haste on it (gm-core's `speed_scale`).
    pub fn run(&self) -> f32 {
        let mut s = 1.0;
        s *= 1.0 + self.haste.max(0.0);
        self.speed * s
    }

    /// Its strongest Leap: forward and up (units a second) and its cooldown (ticks).
    pub fn leap(&self) -> Option<(f32, f32, u32)> {
        self.moves
            .iter()
            .filter_map(|m| match m.kind {
                MoveKind::Leap { forward, up } => Some((forward, up, m.cooldown)),
                _ => None,
            })
            .max_by(|a, b| {
                (a.1, a.0)
                    .partial_cmp(&(b.1, b.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }

    /// Its longest Blink (units) and its cooldown (ticks).
    pub fn blink(&self) -> Option<(f32, u32)> {
        self.moves
            .iter()
            .filter_map(|m| match m.kind {
                MoveKind::Blink { distance } => Some((distance, m.cooldown)),
                _ => None,
            })
            .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// The slot of its move of this kind (`Kit::leap`, `blink`, `rush` pick the strongest).
    pub fn slot(&self, leap: bool, blink: bool) -> Option<u8> {
        let pick = |m: &&Move| match m.kind {
            MoveKind::Leap { .. } => leap,
            MoveKind::Blink { .. } => blink,
            MoveKind::Dash { .. } | MoveKind::Charge { .. } => !leap && !blink,
        };
        self.moves
            .iter()
            .filter(pick)
            .max_by(|a, b| {
                let s = |m: &Move| match m.kind {
                    MoveKind::Leap { forward, up } => up * 1e4 + forward,
                    MoveKind::Blink { distance } => distance,
                    MoveKind::Dash { speed, .. } | MoveKind::Charge { speed, .. } => speed,
                };
                s(a).partial_cmp(&s(b)).unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|m| m.slot)
    }

    /// Its fastest Dash or Bull Rush (units a second).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn rush(&self) -> Option<f32> {
        self.rush_cooldown().map(|r| r.0)
    }

    /// Its fastest Dash or Bull Rush (units a second) and its cooldown (ticks).
    pub fn rush_cooldown(&self) -> Option<(f32, u32)> {
        self.rush_move().map(|(k, cd)| match k {
            MoveKind::Dash { speed, .. } | MoveKind::Charge { speed, .. } => (speed, cd),
            _ => (0.0, cd),
        })
    }

    /// Its fastest Dash or Bull Rush, whole, and its cooldown (ticks).
    pub fn rush_move(&self) -> Option<(MoveKind, u32)> {
        let speed = |k: &MoveKind| match k {
            MoveKind::Dash { speed, .. } | MoveKind::Charge { speed, .. } => *speed,
            _ => 0.0,
        };
        self.moves
            .iter()
            .filter(|m| matches!(m.kind, MoveKind::Dash { .. } | MoveKind::Charge { .. }))
            .map(|m| (m.kind, m.cooldown))
            .max_by(|a, b| {
                speed(&a.0)
                    .partial_cmp(&speed(&b.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
    }

    /// The press sets its flights are made of: the Leap's when it has one, else the rush's,
    /// else the plain jump's (`flights::Body::of`).
    pub fn family(&self) -> Family {
        if self.leap().is_some() {
            Family::Leap
        } else if self.rush_move().is_some() {
            Family::Rush
        } else {
            Family::Plain
        }
    }

    /// The kit in words: speed, haste and moves.
    pub fn words(&self) -> String {
        let mut w = format!("{:.1} u/s", self.run());
        if self.haste > 0.0 {
            w += &format!(" (hasted {:.2} by {})", 1.0 + self.haste, self.haste_by);
        }
        for m in &self.moves {
            w += &match m.kind {
                MoveKind::Leap { forward, up } => format!(", {} {forward:.0}/{up:.0}", m.key),
                MoveKind::Blink { distance } => format!(", {} {distance:.0} u", m.key),
                MoveKind::Dash { speed, .. } | MoveKind::Charge { speed, .. } => {
                    format!(", {} {speed:.0} u/s", m.key)
                }
            };
            w += &format!(" every {:.2} s", m.cooldown as f32 / 64.0);
        }
        w
    }

    fn same(&self, o: &Kit) -> bool {
        self.speed == o.speed
            && self.haste == o.haste
            && self.moves.len() == o.moves.len()
            && self
                .moves
                .iter()
                .zip(&o.moves)
                .all(|(a, b)| a.kind == b.kind && a.cooldown == b.cooldown)
    }
}

/// Every kit of the content, and the haste one character puts on another.
#[derive(Clone, Debug, Default)]
pub struct Kits {
    /// Each different kit once, in the order read.
    pub all: Vec<Kit>,
    /// The largest haste a character's ability puts on others (its magnitude, its key).
    pub ally: Option<(f32, String)>,
    /// How many characters were read.
    pub characters: usize,
}

/// The kits of the content in `dir` (`assets/content`).
pub fn read(dir: &Path) -> Result<Kits> {
    let pack = gm_content::load_dir(dir, gm_core::tick::TickRate::COMBAT)
        .with_context(|| format!("reading the content in {}", dir.display()))?;
    let looks =
        Looks::load_dir(dir).with_context(|| format!("reading the looks in {}", dir.display()))?;
    Ok(of_pack(&pack, &looks))
}

/// The haste an ability puts on its caster and on others (magnitudes; 0 for none).
fn hastes(a: &Ability) -> (f32, f32) {
    let (mut own, mut others) = (0.0f32, 0.0f32);
    let area = |ae: &gm_core::vocab::AreaEffect, own: &mut f32, others: &mut f32| {
        for e in ae.effects.iter().filter(|e| e.status == Status::Haste) {
            if e.target == StatusTarget::Actor {
                *own = own.max(e.magnitude);
            } else {
                *others = others.max(e.magnitude);
                if !ae.exclude_actor {
                    *own = own.max(e.magnitude);
                }
            }
        }
    };
    for step in &a.steps {
        match &step.verb {
            Verb::ApplyStatus(s) if s.status == Status::Haste => {
                if s.target == StatusTarget::Actor {
                    own = own.max(s.magnitude);
                } else {
                    others = others.max(s.magnitude);
                }
            }
            Verb::AreaEffect(ae) => area(ae, &mut own, &mut others),
            Verb::Projectile(p) => {
                for t in p.on_hit.iter().chain(&p.on_expire) {
                    match t {
                        Trigger::Status(s) if s.status == Status::Haste => {
                            others = others.max(s.magnitude);
                        }
                        Trigger::Area(ae) => {
                            let mut none = 0.0;
                            area(ae, &mut none, &mut others);
                        }
                        Trigger::Status(_) => {}
                    }
                }
            }
            _ => {}
        }
    }
    (own, others)
}

/// The kits of a pack (`read`): each body with every free point in agility, in each control
/// style, with no element or each one, its hands empty or holding each weapon the looks
/// name (its Essence's form in it, so its signature plays), every cell open.
pub fn of_pack(pack: &ContentPack, looks: &Looks) -> Kits {
    let mut kits = Kits::default();
    // The weapons by model (a template is a weapon when an ability's prop is its model).
    let mut weapons: Vec<(String, String)> = Vec::new();
    for t in looks.templates.iter().filter(|t| !t.retired) {
        if let Some(m) = &t.model
            && looks.abilities.iter().any(|a| a.prop.as_ref() == Some(m))
            && !weapons.iter().any(|(_, w)| w == m)
        {
            weapons.push((t.key.clone(), m.clone()));
        }
    }
    let aspects: Vec<(Aspects, &str)> = std::iter::once((Aspects::NONE, "no element"))
        .chain(Element::ALL.iter().map(|&e| (Aspects::one(e), e.name())))
        .collect();
    for (b, body) in pack.bodies.iter().enumerate() {
        let mut attributes = body.floors;
        attributes.agi = (u32::from(attributes.agi) + Attributes::FREE_POINTS)
            .min(u32::from(Attributes::MAX)) as u8;
        for mode in Mode::ALL {
            for &(aspect, element) in &aspects {
                let Ok(build) =
                    Build::of_body(pack, b as u16, mode, attributes, aspect, Vec::new())
                else {
                    continue;
                };
                if build.validate(pack).is_err() {
                    continue;
                }
                for (template, model) in std::iter::once(("", ""))
                    .chain(weapons.iter().map(|(t, m)| (t.as_str(), m.as_str())))
                {
                    let mut templates = vec![String::new(); 6];
                    templates[0] = template.to_string();
                    let mut worn = gm_content::worn::worn_of(looks, pack, &build, &templates);
                    if let Some(form) = gm_content::worn::form_for(looks, model) {
                        let form = form.to_string();
                        gm_content::worn::essence_of(
                            &mut worn, looks, pack, &templates, &form, true,
                        );
                    }
                    let sheet = Sheet::wearing(build.clone(), worn, pack, 0);
                    kits.characters += 1;
                    let kit = kit_of(&sheet, pack, body, template, element, mode);
                    if let Some(known) = kits.all.iter_mut().find(|k| k.same(&kit)) {
                        known.holders += 1;
                    } else {
                        kits.all.push(kit);
                    }
                    for a in &sheet.kit.abilities {
                        let (_, others) = hastes(a);
                        if others > kits.ally.as_ref().map_or(0.0, |h| h.0) {
                            let key = pack
                                .abilities
                                .iter()
                                .find(|d| d.ability.id == a.id)
                                .map_or_else(|| a.name.clone(), |d| d.key.clone());
                            kits.ally = Some((others, key));
                        }
                    }
                }
            }
        }
    }
    kits
}

/// One character's kit: its sheet's actives that move a body, the haste it puts on itself.
fn kit_of(
    sheet: &Sheet,
    pack: &ContentPack,
    body: &gm_core::build::BodyDef,
    template: &str,
    element: &str,
    mode: Mode,
) -> Kit {
    let key_of = |a: &Ability| {
        pack.abilities
            .iter()
            .find(|d| d.ability.id == a.id)
            .map_or_else(|| a.name.clone(), |d| d.key.clone())
    };
    let slot_of = |i: usize| {
        sheet
            .kit
            .actives
            .iter()
            .position(|a| *a == Some(i as u8))
            .map(|p| p as u8 + 1)
    };
    let (mut moves, mut unpressed) = (Vec::new(), Vec::new());
    let (mut haste, mut haste_by) = (0.0f32, String::new());
    for (i, a) in sheet.kit.abilities.iter().enumerate() {
        let (own, _) = hastes(a);
        if own > haste {
            (haste, haste_by) = (own, key_of(a));
        }
        for step in &a.steps {
            if let Verb::MoveSelf(ms) = &step.verb {
                match slot_of(i) {
                    Some(slot) => moves.push(Move {
                        key: key_of(a),
                        kind: ms.kind,
                        cooldown: a.cooldown.ticks,
                        slot,
                    }),
                    None => unpressed.push(key_of(a)),
                }
            }
        }
    }
    moves.sort_by_key(|m| format!("{:?}", m.kind));
    Kit {
        who: format!(
            "{} with {} ({}, {})",
            body.key,
            if template.is_empty() {
                "empty hands"
            } else {
                template
            },
            element,
            mode.name()
        ),
        holders: 1,
        speed: sheet.derived.max_speed,
        haste,
        haste_by,
        moves,
        unpressed,
        sheet: sheet.clone(),
    }
}

/// Whether kit `a`, flown, flies every flight of kit `b` (TB-233; after the tester's read of
/// 2026-12-31 the rule drops only a kit whose every flight is then flown): `a` runs at least
/// as fast (its haste in it), and flies `b`'s press sets (`Family`): the plain jump's every
/// kit can fly (a kit flown that covers one flies them besides its own, `flights::Body::plain`),
/// a Leap's only a kit with the same Leap (forward, up, cooldown), a Dash's or a Bull Rush's
/// only a kit with the same; and `b`'s Blink, if it has one, is `a`'s, as long (a flight
/// presses Blink once, so its cooldown does not count). A faster kit's flights stand for a
/// slower one's with the same presses at the cell, not flight by flight: a build that leaves
/// nothing out (`land check --every-kit`) finds no launch cell and no 4 m crossing cell that
/// the covering build lacks, but a faster body does not fly every slower one's flight
/// (docs/WORLD.md 16).
pub fn covers(a: &Kit, b: &Kit) -> bool {
    if a.run() < b.run() {
        return false;
    }
    let blink = match (a.blink(), b.blink()) {
        (_, None) => true,
        (Some((da, _)), Some((db, _))) => da == db,
        (None, Some(_)) => false,
    };
    let presses = match b.family() {
        Family::Plain => true,
        Family::Leap => a.family() == Family::Leap && a.leap() == b.leap(),
        Family::Rush => a.family() == Family::Rush && a.rush_move() == b.rush_move(),
    };
    blink && presses
}

/// A kit's flights with the move of its family left unpressed (a body may always leave a
/// move unpressed): the plain jump's press sets at its run, with its Blink; none for a kit of
/// the plain jump.
pub fn unpressed(k: &Kit) -> Option<Kit> {
    let key = k.moves.iter().find(|m| {
        matches!(
            (k.family(), m.kind),
            (Family::Leap, MoveKind::Leap { .. })
                | (
                    Family::Rush,
                    MoveKind::Dash { .. } | MoveKind::Charge { .. }
                )
        )
    })?;
    let mut b = k.clone();
    b.who = format!("{} not pressing its {}", k.who, key.key);
    b.moves.retain(|m| matches!(m.kind, MoveKind::Blink { .. }));
    Some(b)
}

/// The kits the check flies, of `kits` and each kit's flights with its move unpressed
/// (`unpressed`; each covered by none of the others, the first of two alike), and each kit
/// left out with the place among them of the one flown that flies its flights: for a kit of the plain jump a plain kit flown when one covers it (it flies them
/// already), else the fastest that covers it (which then flies the plain jump's press sets
/// besides its own); for another the first that covers it. `covers` is transitive, so every
/// kit left out is covered by one flown. With `cover` false every kit is flown and none left
/// out (`land check --every-kit`, the proof of the rule).
pub fn front(kits: &[Kit], cover: bool) -> (Vec<Kit>, Vec<(Kit, usize)>) {
    let kits: Vec<Kit> = kits
        .iter()
        .flat_map(|k| std::iter::once(k.clone()).chain(unpressed(k)))
        .collect();
    if !cover {
        return (kits, Vec::new());
    }
    let flown: Vec<bool> = kits
        .iter()
        .enumerate()
        .map(|(i, k)| {
            !kits
                .iter()
                .enumerate()
                .any(|(j, o)| j != i && covers(o, k) && (!covers(k, o) || j < i))
        })
        .collect();
    let kept: Vec<Kit> = kits
        .iter()
        .zip(&flown)
        .filter(|(_, f)| **f)
        .map(|(k, _)| k.clone())
        .collect();
    let mut out: Vec<(Kit, usize)> = Vec::new();
    for (k, _) in kits.iter().zip(&flown).filter(|(_, f)| !**f) {
        let by: Vec<usize> = (0..kept.len()).filter(|&j| covers(&kept[j], k)).collect();
        let pick = if k.family() == Family::Plain {
            by.iter()
                .copied()
                .find(|&j| kept[j].family() == Family::Plain)
                .or_else(|| {
                    by.iter().copied().max_by(|&x, &y| {
                        kept[x]
                            .run()
                            .partial_cmp(&kept[y].run())
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then(y.cmp(&x))
                    })
                })
        } else {
            by.first().copied()
        };
        out.push((
            k.clone(),
            pick.expect("covers is transitive: a kit left out is covered by one flown"),
        ));
    }
    (kept, out)
}

/// Whether the kit flown at `i` of `front`'s first list flies the plain jump's press sets
/// besides its own: it covers a kit of the plain jump and is none itself.
pub fn flies_plain(kept: &[Kit], out: &[(Kit, usize)], i: usize) -> bool {
    kept[i].family() != Family::Plain
        && out
            .iter()
            .any(|(k, j)| *j == i && k.family() == Family::Plain)
}

/// The kits with an ally's haste on them (`Kits::ally`, where it is more than their own).
pub fn hasted(kits: &Kits) -> Vec<Kit> {
    let Some((h, by)) = &kits.ally else {
        return kits.all.clone();
    };
    kits.all
        .iter()
        .map(|k| {
            let mut k = k.clone();
            if *h > k.haste {
                k.haste = *h;
                k.haste_by = format!("an ally's {by}");
            }
            k
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/content")
    }

    /// The content's tables as text: abilities, builds, creatures, trials, bodies, journey,
    /// items, avatars.
    fn texts() -> Vec<String> {
        [
            "abilities",
            "builds",
            "creatures",
            "trials",
            "bodies",
            "journey",
            "items",
            "avatars",
        ]
        .iter()
        .map(|n| std::fs::read_to_string(content().join(format!("{n}.toml"))).unwrap())
        .collect()
    }

    fn kits_of(t: &[String]) -> Kits {
        let pack = gm_content::load_all(
            &t[0],
            &t[1],
            &t[2],
            &t[3],
            &t[4],
            &t[5],
            gm_core::tick::TickRate::COMBAT,
        )
        .unwrap();
        let looks = Looks::load_str(&t[0], &t[1], &t[2], &t[6], &t[7]).unwrap();
        of_pack(&pack, &looks)
    }

    fn print(what: &str, kits: &[Kit]) {
        for k in kits {
            println!(
                "{what}: {} and {} more: {}",
                k.who,
                k.holders - 1,
                k.words()
            );
        }
    }

    /// Every kit left out is covered by the kit flown named for it, which flies its press
    /// sets: its own family, or the plain jump's besides its own (`flies_plain`).
    fn every_flight_flown(kept: &[Kit], out: &[(Kit, usize)]) {
        for (k, j) in out {
            let by = &kept[*j];
            assert!(covers(by, k), "{} by {}", k.who, by.who);
            assert!(
                k.family() == by.family()
                    || (k.family() == Family::Plain && flies_plain(kept, out, *j)),
                "{} by {}",
                k.who,
                by.who
            );
        }
    }

    /// TB-233 after the tester's read: the content's kits flown alone are the Huntress's Leap
    /// with a staff's Blink and with her spear's Tail Wind, the Whelp's Dash with a staff's
    /// Blink and with Tail Wind, the Brute's Bull Rush the same two ways, and the Sorceress's
    /// plain jump with a staff's Blink (her own haste makes her the fastest of the plain
    /// jump's Blinks, 417.6 u/s): a Leap no longer covers a Blink without one. With an ally's
    /// Tail Wind: the Huntress's, the Whelp's and the Brute's with a staff, the Whelp's flying
    /// the plain jump's press sets for every kit of them (the Thief's Blink at 528.3 among
    /// them). Every kit left out has its every flight flown.
    #[test]
    fn the_content_s_kits_flown_fly_every_flight_of_the_kits_left_out() {
        let kits = read(&content()).unwrap();
        println!("{} characters, {} kits", kits.characters, kits.all.len());
        print("every kit", &kits.all);
        let (alone, out) = front(&kits.all, true);
        print("alone", &alone);
        every_flight_flown(&alone, &out);
        let (ally, ally_out) = front(&hasted(&kits), true);
        print("with an ally", &ally);
        every_flight_flown(&ally, &ally_out);
        let has = |list: &[Kit], f: Family, blink: bool, haste: f32| {
            list.iter().any(|k| {
                k.family() == f && k.blink().is_some() == blink && (k.haste - haste).abs() < 1e-6
            })
        };
        assert_eq!(alone.len(), 7, "alone");
        assert!(has(&alone, Family::Leap, true, 0.0));
        assert!(has(&alone, Family::Leap, false, 0.4));
        assert!(has(&alone, Family::Rush, true, 0.0));
        assert!(has(&alone, Family::Rush, false, 0.4));
        assert!(has(&alone, Family::Plain, true, 0.25));
        assert!(
            kits.ally
                .as_ref()
                .is_some_and(|(h, k)| (*h - 0.4).abs() < 1e-6 && k == "tail_wind")
        );
        assert_eq!(ally.len(), 3, "with an ally");
        assert!(has(&ally, Family::Leap, true, 0.4));
        assert!((0..ally.len()).any(|i| ally[i].rush() == Some(900.0)
            && ally[i].blink().is_some()
            && flies_plain(&ally, &ally_out, i)));
        // The tester's seven cells: a staff's Blink with a plain jump (the plain jump's ticks)
        // is flown, for every body that holds it, by a kit that flies the plain jump's press
        // sets (`every_flight_flown` above); and the Huntress's flights without her Leap.
        assert!(
            out.iter()
                .any(|(k, _)| k.who.starts_with("huntress with staff")
                    && k.who.contains("not pressing its leap"))
        );
    }

    /// TB-233: a kit is read from the content, so a skill the content adds or changes moves
    /// what the check flies: here a Vault for the Thief, higher than the Leap, and the Leap
    /// itself raised.
    #[test]
    fn a_new_movement_skill_of_the_content_moves_the_kits_flown() {
        let mut t = texts();
        let before = kits_of(&t);
        t[0] += "\n[[ability]]\nkey = \"vault\"\nname = \"Vault\"\nicon = \"ab_leap\"\n\
                 slot = \"active\"\ncooldown_ms = 1500\nstamina = 2\n[[ability.step]]\n\
                 move_self = { leap = { forward = 600, up = 500 }, iframes_ms = 100 }\n";
        t[4] = t[4].replace("skill = \"slip\"", "skill = \"vault\"");
        let after = kits_of(&t);
        let (alone, _) = front(&after.all, true);
        print("alone", &alone);
        let vault = alone
            .iter()
            .find(|k| k.moves.iter().any(|m| m.key == "vault"))
            .expect("the Thief's Vault is flown");
        assert_eq!(vault.leap().map(|l| (l.0, l.1)), Some((600.0, 500.0)));
        let (old, _) = front(&before.all, true);
        assert!(old.iter().all(|k| k.moves.iter().all(|m| m.key != "vault")));
        // The Leap raised: every kit with it flies the higher one.
        let mut t = texts();
        t[0] = t[0].replace(
            "leap = { forward = 400, up = 320 }",
            "leap = { forward = 400, up = 360 }",
        );
        let raised = kits_of(&t);
        let (alone, _) = front(&raised.all, true);
        assert!(alone.iter().all(|k| k.leap().is_none_or(|l| l.1 == 360.0)));
        assert!(alone.iter().any(|k| k.leap().is_some()));
    }

    fn kit(speed: f32, haste: f32, moves: &[MoveKind]) -> Kit {
        Kit {
            who: format!("{moves:?}"),
            holders: 1,
            speed,
            haste,
            haste_by: String::new(),
            moves: moves
                .iter()
                .enumerate()
                .map(|(k, &kind)| Move {
                    key: format!("{kind:?}"),
                    kind,
                    cooldown: 96,
                    slot: k as u8 + 1,
                })
                .collect(),
            unpressed: Vec::new(),
            sheet: Sheet::new(
                gm_core::build::Build {
                    mode: Mode::Action,
                    body: None,
                    frame: gm_core::vocab::ArchetypeFrame::Striker,
                    attributes: Attributes::flat(Attributes::BASE),
                    aspects: Aspects::NONE,
                    primary: 0,
                    secondary: 0,
                    guard: None,
                    actives: Vec::new(),
                },
                &ContentPack::default(),
                0,
            ),
        }
    }

    /// A kit covers only what it flies, as fast or faster (TB-233 after the tester's read): a
    /// Leap never covers a Dash, nor a Leap a faster Leap; a Leap with Blink covers a slower
    /// Blink with a plain jump (and then flies the plain jump's press sets), not a faster one;
    /// a Blink only a Blink as long. Kits of the plain jump go to a plain kit flown when one
    /// covers them, else to the fastest kit that does.
    #[test]
    fn a_kit_covers_only_the_flights_it_flies() {
        let leap = MoveKind::Leap {
            forward: 400.0,
            up: 320.0,
        };
        let dash = MoveKind::Dash {
            speed: 900.0,
            duration: 10,
        };
        let blink = MoveKind::Blink { distance: 256.0 };
        let huntress = kit(356.0, 0.0, &[leap, blink]);
        assert!(!covers(
            &kit(400.0, 0.4, &[leap, blink]),
            &kit(300.0, 0.0, &[dash])
        ));
        assert!(!covers(&huntress, &kit(379.0, 0.0, &[leap])));
        assert!(covers(&huntress, &kit(356.0, 0.0, &[leap])));
        assert!(covers(&huntress, &kit(350.0, 0.0, &[blink])));
        assert!(!covers(&huntress, &kit(377.4, 0.0, &[blink])));
        assert!(!covers(
            &huntress,
            &kit(300.0, 0.0, &[MoveKind::Blink { distance: 200.0 }])
        ));
        assert!(!covers(&kit(356.0, 0.0, &[leap]), &huntress));
        assert!(covers(&kit(300.0, 0.0, &[]), &kit(300.0, 0.0, &[])));
        // Of two alike the first is flown; the plain kits (and each kit not pressing its
        // move) go to the plain kit that covers them, the faster to the fastest that does.
        let named = |mut k: Kit, who: &str| {
            k.who = who.to_string();
            k
        };
        let all = [
            named(huntress.clone(), "huntress"),
            named(huntress.clone(), "huntress again"),
            named(kit(417.6, 0.0, &[blink]), "sorceress"),
            named(kit(318.0, 0.0, &[blink]), "veteran"),
            named(kit(528.3, 0.0, &[]), "thief"),
            named(kit(531.3, 0.0, &[dash]), "whelp"),
        ];
        let (kept, out) = front(&all, true);
        let who: Vec<&str> = kept.iter().map(|k| k.who.as_str()).collect();
        assert_eq!(who, ["huntress", "sorceress", "whelp"]);
        every_flight_flown(&kept, &out);
        let by = |w: &str| {
            let (_, j) = out.iter().find(|(k, _)| k.who.starts_with(w)).unwrap();
            kept[*j].who.as_str()
        };
        assert_eq!(by("huntress again"), "huntress");
        assert_eq!(by("huntress not pressing"), "sorceress");
        assert_eq!(by("veteran"), "sorceress");
        assert_eq!(by("thief"), "whelp");
        assert_eq!(by("whelp not pressing"), "whelp");
        assert!(flies_plain(&kept, &out, 2) && !flies_plain(&kept, &out, 0));
    }
}
