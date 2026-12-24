use super::shared::*;

/// What an element is to a player (MATRIX.md 5), for the pointer on its picture: a
/// line of what it does, what the pack lets it cast, and the matrix as strengths and
/// weaknesses, attacking and defending.
pub(super) fn element_words(pack: &ContentPack, e: Element) -> ui::TipLines {
    use gm_core::matrix::{BEATS, RESISTED, element_mult};
    let name = crate::front::capitalised(e.name());
    let flavour = match e {
        Element::Fire => "burning bolts and bursts: damage that keeps burning",
        Element::Water => "frost: bolts that slow, a nova that freezes",
        Element::Grass => "poison and thorns: briars that hold, clouds that sicken",
        Element::Electric => "sparks and thunder: quick bolts, a clap that staggers",
        Element::Ground => "stone and weight: a thrown rock, a stomp, a fortified stand",
        Element::Air => "shadow and wind: darts, a gust, a blink, a vanishing",
    };
    let list = |which: &dyn Fn(Element) -> bool| -> String {
        let names: Vec<String> = Element::ALL
            .iter()
            .filter(|o| which(**o))
            .map(|o| o.name().to_string())
            .collect();
        if names.is_empty() {
            "nothing".to_string()
        } else {
            names.join(", ")
        }
    };
    let mut spells: Vec<String> = pack
        .abilities
        .iter()
        .filter(|d| d.aspect == Some(e) && !d.creature && d.slot != Slot::Extra)
        .map(|d| d.ability.name.clone())
        .collect();
    spells.dedup();
    let spells = if spells.is_empty() {
        "nothing in this pack".to_string()
    } else {
        spells.join(", ")
    };
    vec![
        (name, ui::FOCUS),
        (flavour.to_string(), ui::TEXT),
        (format!("casts: {spells}"), ui::TEXT),
        (
            format!(
                "your {} spells hit harder on {}",
                e.name(),
                list(&|o| element_mult(e, o) >= BEATS)
            ),
            ui::TEXT,
        ),
        (
            format!("weaker on {}", list(&|o| element_mult(e, o) <= RESISTED)),
            ui::FAINT,
        ),
        (
            format!("you resist {}", list(&|o| element_mult(o, e) <= RESISTED)),
            ui::TEXT,
        ),
        (
            format!(
                "you take more from {}",
                list(&|o| element_mult(o, e) >= BEATS)
            ),
            ui::WARN,
        ),
    ]
}

/// The name of an ability, for what is said about a draft.
pub(super) fn name_of(pack: &ContentPack, i: u16) -> String {
    pack.abilities
        .get(i as usize)
        .map_or_else(|| format!("ability {i}"), |a| a.ability.name.clone())
}

/// Why ability `i` cannot go into `slot` of the draft `b` as it stands (CLIENT.md 4.6):
/// the mode's rule on firearms and guards, the aspect it needs, an ability already in
/// the kit that it would double or share a cooldown with, the actives' count, the
/// budget. `None` where it can, or already is there. The rules are `Build::validate`'s
/// (MATRIX.md 9), asked one ability at a time.
#[cfg(not(target_arch = "wasm32"))]
pub fn why_not(pack: &ContentPack, b: &Build, slot: Slot, i: u16) -> Option<String> {
    let def = pack.abilities.get(i as usize)?;
    let there = match slot {
        Slot::Primary => b.primary == i,
        Slot::Secondary => b.secondary == i,
        Slot::Guard => b.guard == Some(i),
        Slot::Active => b.actives.contains(&i),
        Slot::Extra => false,
    };
    if there {
        return None;
    }
    if slot == Slot::Active && b.body_skill(pack) == Some(i) {
        return Some("the body's own: it is in the kit already".into());
    }
    match (b.mode, slot) {
        (Mode::Fps, Slot::Primary) if !b.mode.holds(def) => {
            return Some("an FPS build's weapon shoots: a firearm or a bow".into());
        }
        (Mode::Fps, Slot::Guard) => return Some("an FPS build has no guard".into()),
        (Mode::Action | Mode::Rpg, _) if !b.mode.holds(def) => {
            return Some("a firearm: only an FPS build holds one".into());
        }
        _ => {}
    }
    if let Some(needs) = def.aspect
        && !b.aspects.contains(needs)
    {
        return Some(format!("needs the {} aspect", needs.name()));
    }
    // The rest of the kit: everything slotted but what this one would replace.
    let others: Vec<u16> = b
        .kit_slots_in(&gm_core::build::Worn::NONE, pack)
        .into_iter()
        .filter(|(_, in_slot)| slot == Slot::Active || *in_slot != slot)
        .map(|(j, _)| j)
        .collect();
    if others.contains(&i) {
        return Some("already in the kit".into());
    }
    if let Some(g) = def.ability.cooldown.group
        && let Some(other) = others.iter().find(|j| {
            pack.abilities
                .get(**j as usize)
                .and_then(|a| a.ability.cooldown.group)
                == Some(g)
        })
    {
        return Some(format!("shares a cooldown with {}", name_of(pack, *other)));
    }
    let most = if b.body.is_some() {
        MAX_ACTIVES - 1
    } else {
        MAX_ACTIVES
    };
    if slot == Slot::Active && b.actives.len() >= most {
        return Some(format!("{most} spells already: take one out"));
    }
    None
}

/// The pack's refusal of a draft, with the abilities by name.
pub(super) fn said(pack: &ContentPack, e: &BuildError) -> String {
    match e {
        BuildError::UnknownAbility(i) => format!("the pack has no ability {i}"),
        BuildError::UnknownBody(i) => format!("the pack has no body {i}"),
        BuildError::BodyFrame => "the frame is the body's".to_string(),
        BuildError::AttributeUnderFloor => "an attribute is under its body's floor".to_string(),
        BuildError::WrongSlot { index, expected } => {
            let slot = match expected {
                Slot::Primary => "weapon",
                Slot::Secondary => "secondary",
                Slot::Guard => "guard",
                Slot::Active => "active",
                Slot::Extra => "extra",
            };
            format!("{} does not fit the {slot} slot", name_of(pack, *index))
        }
        BuildError::DuplicateAbility(i) => format!("{} is in the kit twice", name_of(pack, *i)),
        BuildError::MissingAspect { index, needs } => {
            format!(
                "{} needs the {} aspect",
                name_of(pack, *index),
                needs.name()
            )
        }
        BuildError::CreatureOnly(i) => format!("{} is a creature's", name_of(pack, *i)),
        BuildError::NotSlottable(i) => {
            format!("{} comes with another ability", name_of(pack, *i))
        }
        BuildError::FirearmNeedsGun(i) => {
            format!(
                "{} is a firearm: only a gun build holds one",
                name_of(pack, *i)
            )
        }
        BuildError::SharedCooldownGroup(g) => {
            // The two that share it, by name.
            let shared: Vec<String> = pack
                .abilities
                .iter()
                .filter(|a| a.ability.cooldown.group == Some(*g))
                .map(|a| a.ability.name.clone())
                .collect();
            format!("one cooldown shared: {}", shared.join(", "))
        }
        other => other.to_string(),
    }
}

/// Seconds from ticks, short: `14 s`, `0.6 s`.
pub(super) fn secs(rate: TickRate, ticks: u32) -> String {
    let ms = rate.ticks_to_ms(ticks);
    if ms.is_multiple_of(1000) {
        format!("{} s", ms / 1000)
    } else {
        format!("{:.1} s", ms as f32 / 1000.0)
    }
}

/// An ability in a line a player can read: its slot, what it costs to use, when it is
/// back, and what it does, from its script (VOCABULARY.md 5). Nothing here decides
/// anything; the numbers are the pack's.
pub fn words_of(def: &AbilityDef, rate: TickRate) -> String {
    let a = &def.ability;
    let slot = match def.slot {
        Slot::Primary => "a blow",
        Slot::Secondary => "a second move",
        Slot::Guard => "a guard",
        Slot::Active => "an active",
        Slot::Extra => "a stage",
    };
    let mut parts = vec![format!("{}: {slot}", a.name)];
    if a.cost.stamina > 0 {
        parts.push(format!("{} ST", a.cost.stamina));
    }
    if a.cost.focus > 0 {
        parts.push(format!("{} MP", a.cost.focus));
    }
    if a.cooldown.ticks > 0 {
        parts.push(format!("{} cooldown", secs(rate, a.cooldown.ticks)));
    }
    if let Some(e) = def.aspect {
        parts.push(format!("needs {}", e.name()));
    }
    let damage = |d: &gm_core::vocab::DamagePacket| -> String {
        let mut w = format!("{} {}", d.amount, d.dtype.name());
        if d.stagger > 0 {
            w.push_str(", staggers");
        }
        w
    };
    let status = |st: &gm_core::vocab::ApplyStatus| -> String {
        format!("{} for {}", st.status.name(), secs(rate, st.duration))
    };
    let shape = |sh: &Shape| -> String {
        match sh {
            Shape::Sphere { radius } | Shape::Cylinder { radius, .. } => {
                format!("{radius:.0} u around")
            }
            Shape::Cone { length, .. } => format!("a cone of {length:.0} u"),
            Shape::Box { half_extents } => format!("{:.0} u across", half_extents[0] * 2.0),
        }
    };
    let origin = |o: &Origin| -> &'static str {
        match o {
            Origin::Aim { .. } => " where you aim",
            Origin::Impact => " where it lands",
            _ => " you",
        }
    };
    let mut does: Vec<String> = Vec::new();
    for step in &a.steps {
        match &step.verb {
            Verb::MeleeArc(m) => {
                let mut w = format!("a swing of {:.0} u: {}", m.reach, damage(&m.damage));
                if m.max_targets > 1 {
                    w.push_str(&format!(", up to {}", m.max_targets));
                }
                does.push(w);
            }
            Verb::Projectile(p) => {
                let mut w = if p.damage.amount > 0 {
                    format!("a bolt: {}", damage(&p.damage))
                } else {
                    "a dart".to_string()
                };
                for t in &p.on_hit {
                    match t {
                        Trigger::Status(st) => {
                            w.push_str(&format!(", {} on whom it hits", status(st)))
                        }
                        Trigger::Area(ar) => {
                            w.push_str(&format!(", then {}", shape(&ar.shape)));
                            if let Some(d) = &ar.damage {
                                w.push_str(&format!(": {}", damage(d)));
                            }
                            for st in &ar.effects {
                                w.push_str(&format!(", {}", status(st)));
                            }
                        }
                    }
                }
                does.push(w);
            }
            Verb::AreaEffect(ar) => {
                let mut w = format!("{}{}", shape(&ar.shape), origin(&ar.origin));
                if let Some(d) = &ar.damage {
                    w.push_str(&format!(": {}", damage(d)));
                }
                for st in &ar.effects {
                    w.push_str(&format!(", {}", status(st)));
                }
                if ar.duration > 0 {
                    w.push_str(&format!(", for {}", secs(rate, ar.duration)));
                }
                does.push(w);
            }
            Verb::ApplyStatus(st) => does.push(format!("{} on yourself", status(st))),
            Verb::MoveSelf(m) => does.push(match m.kind {
                MoveKind::Dash { speed, duration } => {
                    format!("a dash at {speed:.0} u/s for {}", secs(rate, duration))
                }
                MoveKind::Leap { .. } => "a leap".to_string(),
                MoveKind::Charge {
                    speed, duration, ..
                } => {
                    format!("a charge at {speed:.0} u/s for {}", secs(rate, duration))
                }
                MoveKind::Blink { distance } => format!("a blink of {distance:.0} u"),
            }),
            Verb::Guard(Guard::Block(bl)) => does.push(format!(
                "a block: {:.0}% less from the front, {} ST a hit",
                bl.mitigation * 100.0,
                bl.stamina_per_hit
            )),
            Verb::Guard(Guard::Parry(pa)) => does.push(format!(
                "a parry: a window of {}, and the attacker pays for it",
                secs(rate, pa.window)
            )),
        }
    }
    let mut text = parts.join(", ");
    if !does.is_empty() {
        text.push_str(". ");
        text.push_str(&does.join("; "));
    }
    if a.move_scale == 0.0 {
        text.push_str("; you stand still for it");
    } else if a.move_scale < 0.5 {
        text.push_str(&format!("; you move at {:.0}%", a.move_scale * 100.0));
    }
    text
}

/// The pack's word on a draft: the points, the kit's cost, and what is wrong if anything.
pub fn verdict(pack: &ContentPack, b: &Build) -> (bool, String) {
    let points = b.points_spent(pack);
    match b.validate(pack) {
        Ok(()) => (
            true,
            format!("{points} of {} points", Attributes::FREE_POINTS),
        ),
        Err(e) => (false, said(pack, &e)),
    }
}
