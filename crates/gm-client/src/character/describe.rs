use super::shared::*;

/// The name of an ability, for what is said about a draft.
pub(super) fn name_of(pack: &ContentPack, i: u16) -> String {
    pack.abilities
        .get(i as usize)
        .map_or_else(String::new, |a| {
            crate::words::ability_name(&a.key, &a.ability.name)
        })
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
        return Some(w(W::UiGmHave).into());
    }
    match (b.mode, slot) {
        (Mode::Fps, Slot::Primary) if !b.mode.holds(def) => {
            return Some(w(W::SaidBuildStyleWeaponText).into());
        }
        (Mode::Fps, Slot::Guard) => return Some(w(W::SaidBuildStyleGuardText).into()),
        (Mode::Action | Mode::Rpg, _) if !b.mode.holds(def) => {
            return Some(w(W::SaidBuildGunStyleText).into());
        }
        _ => {}
    }
    if let Some(needs) = def.aspect
        && !b.aspects.contains(needs)
    {
        return Some(needs_element(&name_of(pack, i), needs));
    }
    // The rest of the kit: everything slotted but what this one would replace.
    let others: Vec<u16> = b
        .kit_slots_in(&gm_core::build::Worn::NONE, pack)
        .into_iter()
        .filter(|(_, in_slot)| slot == Slot::Active || *in_slot != slot)
        .map(|(j, _)| j)
        .collect();
    if others.contains(&i) {
        return Some(w(W::UiGmHave).into());
    }
    if let Some(g) = def.ability.cooldown.group
        && let Some(other) = others.iter().find(|j| {
            pack.abilities
                .get(**j as usize)
                .and_then(|a| a.ability.cooldown.group)
                == Some(g)
        })
    {
        let other = name_of(pack, *other);
        return Some(say(W::UiGmShared, &[("ability", other.as_str().into())]));
    }
    let most = if b.body.is_some() {
        MAX_ACTIVES - 1
    } else {
        MAX_ACTIVES
    };
    if slot == Slot::Active && b.actives.len() >= most {
        return Some(say(W::UiGmFull, &[("n", (most as u32).into())]));
    }
    None
}

/// `Firebolt needs Fire. Choose Fire as one of your elements.`
fn needs_element(ability: &str, needs: Element) -> String {
    let element = gm_words::find("element", needs.name(), "name").unwrap_or("");
    say(
        W::SaidBuildNeedsElementText,
        &[("ability", ability.into()), ("element", element.into())],
    )
}

/// The pack's refusal of a draft, in the sentences the servers refuse a build in
/// (gm-content `words::build_refused`); what the lists cannot make is not told apart.
fn said(pack: &ContentPack, e: &BuildError) -> String {
    w(match e {
        BuildError::AttributePoints { spent } => {
            let over = spent.saturating_sub(Attributes::FREE_POINTS);
            return count(P::SaidBuildPointsOverText, over.into(), &[]);
        }
        BuildError::MissingAspect { index, needs } => {
            return needs_element(&name_of(pack, *index), *needs);
        }
        BuildError::AttributeUnderFloor => W::UiGmLeast,
        BuildError::DuplicateAbility(_) => W::UiGmHave,
        BuildError::TooManyAspects => W::SaidBuildTwoElementsText,
        BuildError::GunNeedsRanged => W::SaidBuildStyleWeaponText,
        BuildError::GunHasNoGuard => W::SaidBuildStyleGuardText,
        BuildError::FirearmNeedsGun(_) => W::SaidBuildGunStyleText,
        _ => W::SaidNotPossibleText,
    })
    .to_string()
}

/// The pack's word on a draft: `None` for one that can be worn, else what is wrong with it.
pub fn verdict(pack: &ContentPack, b: &Build) -> Option<String> {
    b.validate(pack).err().map(|e| said(pack, &e))
}
