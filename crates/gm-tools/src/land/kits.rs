//! The kits a body moves with, read from the content (TB-233, docs/WORLD.md 16): for every
//! character the content lets one make (each body, each control style, each element or none,
//! each weapon in the right hand, its Essence in it), the moves of its kit that carry a body
//! (gm-core's `MoveSelf`: the Leap, Blink, the Dash, the Bull Rush) and the haste it puts on
//! itself; and the haste one character puts on another. The kit is gm-core's own
//! (`Sheet::wearing` over gm-content's `worn_of`), its speed the body's with every free point
//! in agility; no kit's number is written here, so a skill the content adds or changes moves
//! the check.
//!
//! The shut valley's check flies the strongest of them (`fronts`): a kit is left out when
//! another carries a body at least as far and as high, which is said beside.

use std::path::Path;

use anyhow::{Context, Result};
use gm_content::looks::Looks;
use gm_core::build::{Build, ContentPack, Sheet};
use gm_core::matrix::{Aspects, Attributes, Element};
use gm_core::movement::MoveVars;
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
    pub fn rush(&self) -> Option<f32> {
        self.rush_cooldown().map(|r| r.0)
    }

    /// Its fastest Dash or Bull Rush (units a second) and its cooldown (ticks).
    pub fn rush_cooldown(&self) -> Option<(f32, u32)> {
        self.moves
            .iter()
            .filter_map(|m| match m.kind {
                MoveKind::Dash { speed, .. } | MoveKind::Charge { speed, .. } => {
                    Some((speed, m.cooldown))
                }
                _ => None,
            })
            .max_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal))
    }

    /// How it leaves the ground at its strongest (units a second, forward and up): its run
    /// and gm-core's jump, with the Leap's own added in the jump's next frame; a Dash or a
    /// Bull Rush carries it on at its own speed when that is faster, with no rise.
    pub fn launch(&self) -> (f32, f32) {
        let jump = MoveVars::QUAKE.jump_velocity;
        let (mut forward, mut up) = (self.run(), jump);
        if let Some((f, u, _)) = self.leap() {
            forward += f;
            up += u;
        }
        (forward.max(self.rush().unwrap_or(0.0)), up)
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

/// Whether kit `a` carries a body wherever kit `b` does, on a land whose ground falls at most
/// `relief` units (TB-233): `a` leaves the ground at least as high (`Kit::launch`) and at least
/// as fast, or, faster than it, `b`'s flight rises over `a`'s only lower than `relief` under
/// the ground left (both ballistic under gm-core's gravity: a body runs as slowly as it
/// likes, so `a`'s flights at `b`'s speed are among its own); and every other move of `b` is
/// matched by one of `a`'s, as long or as strong and as often: a Blink by a Blink, a Leap
/// again in the air by a Leap.
pub fn covers(a: &Kit, b: &Kit, relief: f32) -> bool {
    let (fa, ua) = a.launch();
    let (fb, ub) = b.launch();
    if ua < ub {
        return false;
    }
    if fb > fa {
        // Where the faster flight comes level with the slower: d (ua/fa - ub/fb) =
        // g/2 d^2 (1/fa^2 - 1/fb^2).
        let g = MoveVars::QUAKE.gravity;
        let d = (ua / fa - ub / fb) / (0.5 * g * (1.0 / (fa * fa) - 1.0 / (fb * fb)));
        let z = ub * d / fb - 0.5 * g * d * d / (fb * fb);
        if z > -relief {
            return false;
        }
    }
    let blink = match (a.blink(), b.blink()) {
        (_, None) => true,
        (Some((da, ca)), Some((db, cb))) => da >= db && ca <= cb,
        (None, Some(_)) => false,
    };
    let leap = match (a.leap(), b.leap()) {
        (_, None) => true,
        (Some((fa, ua, ca)), Some((fb, ub, cb))) => fa >= fb && ua >= ub && ca <= cb,
        (None, Some(_)) => false,
    };
    blink && leap
}

/// The kits the check flies, of `kits` (each covered by none of the others, the first of two
/// alike), and each kit left out with the one that covers it.
pub fn front(kits: &[Kit], relief: f32) -> (Vec<Kit>, Vec<(Kit, String)>) {
    let mut kept: Vec<Kit> = Vec::new();
    let mut out: Vec<(Kit, String)> = Vec::new();
    for (i, k) in kits.iter().enumerate() {
        let by = kits
            .iter()
            .enumerate()
            .find(|&(j, o)| j != i && covers(o, k, relief) && (!covers(k, o, relief) || j < i));
        match by {
            Some((_, o)) => out.push((k.clone(), o.who.clone())),
            None => kept.push(k.clone()),
        }
    }
    (kept, out)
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

    /// A fall of 400 m: more than any land round the valley has.
    const RELIEF: f32 = 400.0 * 32.0;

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

    /// TB-233: the content's strongest kits, alone, are the Huntress's Leap with a staff's
    /// Blink, with her spear's Tail Wind, and the Whelp's Dash with a staff's Blink (the Dash
    /// flies 900 u/s, faster than the unhasted Leap's 756, and the Huntress's Tail Wind kit
    /// has no Blink); with an ally's Tail Wind, the Huntress's Leap and Blink hasted, which
    /// covers the Dash and the Bull Rush. Every kit with no move is covered.
    #[test]
    fn the_content_s_strongest_kits_are_the_leap_with_blink_and_with_tail_wind() {
        let kits = read(&content()).unwrap();
        println!("{} characters, {} kits", kits.characters, kits.all.len());
        print("every kit", &kits.all);
        let (alone, _) = front(&kits.all, RELIEF);
        print("alone", &alone);
        let (ally, _) = front(&hasted(&kits), RELIEF);
        print("with an ally", &ally);
        let leap_blink = |k: &Kit, haste: f32| {
            k.leap().is_some() && k.blink().is_some() && (k.haste - haste).abs() < 1e-6
        };
        assert_eq!(alone.len(), 3, "alone");
        assert!(alone.iter().any(|k| leap_blink(k, 0.0)));
        assert!(
            alone
                .iter()
                .any(|k| k.rush() == Some(900.0) && k.blink().is_some())
        );
        assert!(alone.iter().any(|k| {
            k.leap().is_some() && k.blink().is_none() && (k.haste - 0.4).abs() < 1e-6
        }));
        assert!(
            kits.ally
                .as_ref()
                .is_some_and(|(h, k)| (*h - 0.4).abs() < 1e-6 && k == "tail_wind")
        );
        assert_eq!(ally.len(), 1, "with an ally");
        assert!(leap_blink(&ally[0], 0.4));
        assert!(ally.iter().all(|k| k.rush().is_none()));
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
        let (alone, _) = front(&after.all, RELIEF);
        print("alone", &alone);
        let vault = alone
            .iter()
            .find(|k| k.moves.iter().any(|m| m.key == "vault"))
            .expect("the Thief's Vault is flown");
        assert_eq!(vault.leap().map(|l| (l.0, l.1)), Some((600.0, 500.0)));
        let (old, _) = front(&before.all, RELIEF);
        assert!(old.iter().all(|k| k.moves.iter().all(|m| m.key != "vault")));
        // The Leap raised: every kit with it flies the higher one.
        let mut t = texts();
        t[0] = t[0].replace(
            "leap = { forward = 400, up = 320 }",
            "leap = { forward = 400, up = 360 }",
        );
        let raised = kits_of(&t);
        let (alone, _) = front(&raised.all, RELIEF);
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

    /// The Dash is faster than an unhasted Leap's 756 u/s and rises no more than a jump: the
    /// Leap carries a body higher out to where the Dash's flight has fallen 62 m, so it covers
    /// the Dash on a land whose ground falls less than that and not on one that falls more.
    /// Hasted (898 u/s), the Leap covers it on any land.
    #[test]
    fn the_leap_covers_the_dash_down_to_where_its_speed_tells() {
        let leap = MoveKind::Leap {
            forward: 400.0,
            up: 320.0,
        };
        let dash = MoveKind::Dash {
            speed: 900.0,
            duration: 10,
        };
        let blink = MoveKind::Blink { distance: 256.0 };
        let (huntress, whelp) = (kit(356.0, 0.0, &[leap]), kit(379.0, 0.0, &[dash]));
        assert!(covers(&huntress, &whelp, 50.0 * 32.0));
        assert!(!covers(&huntress, &whelp, 80.0 * 32.0));
        assert!(covers(
            &kit(356.0, 0.4, &[leap]),
            &kit(379.0, 0.4, &[dash]),
            10_000.0 * 32.0
        ));
        // A Blink is matched by a Blink only, and a Leap by a Leap.
        assert!(!covers(&huntress, &kit(356.0, 0.0, &[leap, blink]), 1.0));
        assert!(covers(&kit(356.0, 0.0, &[leap, blink]), &huntress, 1.0));
        assert!(!covers(&kit(900.0, 0.0, &[]), &huntress, 1.0));
        // Of two alike the first is flown.
        let (kept, out) = front(&[huntress.clone(), huntress.clone(), whelp], 50.0 * 32.0);
        assert_eq!((kept.len(), out.len()), (1, 2));
    }
}
