use super::*;

/// The prop a look names, on the GPU (LOOK.md 6): loaded from the bundle when first seen;
/// nothing while it loads, for a look the pack does not name, or without a renderer.
pub(super) fn held_prop(
    content: &mut Content,
    active: Option<&mut Active>,
    props: &[String],
    look: Look,
) -> Option<usize> {
    prop_slot(content, active, props, look.held)
}

/// What a body wears, one a place: the overlays and the patches.
pub(super) type Worn = (
    [Option<usize>; BODY_PLACES],
    u32,
    [Option<usize>; BODY_PLACES],
);

/// What a body wears (LOOK.md 6.6): the overlay of its armour's model for its frame, as a
/// slot of the character renderer, and the bones the overlay covers; or, for an armour
/// that is a patch, the patch for the official avatar of its frame, as an id of the
/// avatars' registry; nothing and 0 while it loads, for a body the bundle has nothing
/// for, or without a renderer.
pub(super) fn worn_overlay(
    content: &mut Content,
    active: Option<&mut Active>,
    props: &[String],
    look: Look,
    body: Option<&str>,
    frame: u8,
) -> Worn {
    let mut worn = [None; BODY_PLACES];
    let mut patches = [None; BODY_PLACES];
    let mut hide = 0;
    let Some(active) = active else {
        return (worn, 0, patches);
    };
    let (gpu, characters, avatars) = (
        &active.gpu,
        &mut active.renderer.characters,
        &mut active.avatars,
    );
    for (i, index) in look.worn.iter().enumerate() {
        let Some(key) = props.get(*index as usize) else {
            continue;
        };
        if content.is_patch(key) {
            patches[i] = content.patch(key, body, frame, |p| Some(avatars.add_patch(p.clone())));
        } else if let Some(slot) = content.overlay(key, body, frame, |model| {
            Some(characters.add_model(gpu, model))
        }) {
            worn[i] = Some(slot);
            hide |= content.covers(key);
        }
    }
    (worn, hide, patches)
}

/// The official look a body's row names (`Look.body`, CONTENT.md 3.2), on the GPU: loaded
/// from the bundle when first seen; nothing while it loads, for a look that names none,
/// or for one the bundle has not.
pub(super) fn named_look(
    content: &mut Content,
    active: Option<&mut Active>,
    props: &[String],
    look: Look,
) -> Option<usize> {
    let key = props.get(look.body as usize)?;
    let active = active?;
    let (gpu, characters, avatars) = (
        &active.gpu,
        &mut active.renderer.characters,
        &mut active.avatars,
    );
    // A look some creature's row calls a thing (`rigid`) is one whoever wears it.
    let rigid = content.manifest.as_ref().is_some_and(|m| {
        m.creatures
            .iter()
            .any(|c| c.rigid && c.model.as_deref() == Some(key.as_str()))
    });
    content.avatar_by_key(key, |model| {
        let slot = characters.add_model(gpu, model);
        avatars.keep_body(slot, key, model);
        if rigid {
            avatars.keep_rigid(slot);
        }
        Some(slot)
    })
}

/// How large a body is drawn against its model (CONTENT.md 3.2): a boss creature's
/// `scale`, 1 for everybody else. The zone's hitbox is as large (`Derived.scale`). What is
/// drawn round a body goes by it: its name stands `(scale - 1) x` its frame's height
/// higher, its ring and its shadow are `scale` times as wide.
pub(crate) fn drawn_scale(
    pack: Option<&ContentPack>,
    kind: Option<&gm_net::control::BodyKind>,
) -> f32 {
    match (pack, kind) {
        (Some(pack), Some(gm_net::control::BodyKind::Creature { def })) => {
            pack.creatures.get(*def as usize).map_or(1.0, |c| c.scale)
        }
        _ => 1.0,
    }
}

/// The body whose cuts a body wears its armour in: that of the look its row names when
/// that is a body's, else its own.
pub(super) fn wearing_as(
    content: &Content,
    pack: Option<&ContentPack>,
    props: &[String],
    look: Look,
    body: Option<u16>,
) -> Option<String> {
    props
        .get(look.body as usize)
        .and_then(|key| content.manifest.as_ref()?.avatar_by_key(key)?.body.clone())
        .or_else(|| body_key(pack, body).map(str::to_string))
}

/// The key of a body (BODIES.md 3.1) the zone or the hub named by its index into the
/// pack's bodies; nothing without a pack, or for a body without one.
pub(super) fn body_key(pack: Option<&ContentPack>, body: Option<u16>) -> Option<&str> {
    pack?.bodies.get(body? as usize).map(|b| b.key.as_str())
}

/// The off hand's prop (LOOK.md 6.5), the same way.
pub(super) fn off_prop(
    content: &mut Content,
    active: Option<&mut Active>,
    props: &[String],
    look: Look,
) -> Option<usize> {
    prop_slot(content, active, props, look.off)
}

/// The prop of a template a character wears, on the selector (CLIENT.md 4.2: no zone has
/// sent a prop list yet, the hub's list names the templates): the manifest's model for
/// the template's key, as a slot of the character renderer, when the bundle has it;
/// nothing for an empty place or a template the bundle does not know.
pub(super) fn template_model(content: &Content, template: Option<&str>) -> Option<String> {
    let key = template.filter(|t| !t.is_empty())?;
    content
        .manifest
        .as_ref()?
        .templates
        .iter()
        .find(|t| t.key == key)?
        .model
        .clone()
}

pub(super) fn template_prop(
    content: &mut Content,
    active: Option<&mut Active>,
    template: Option<&str>,
) -> Option<usize> {
    let model = template_model(content, template)?;
    let active = active?;
    let (gpu, characters) = (&active.gpu, &mut active.renderer.characters);
    let slot = content.prop(&model, |m| Some(characters.add_model(gpu, m)))?;
    active
        .avatars
        .prop_keys
        .entry(slot)
        .or_insert(model.clone());
    if content.is_shield(&model) {
        active.avatars.flat.insert(slot);
    }
    Some(slot)
}

/// The overlays of the armour a character wears, on the selector (LOOK.md 6.6,
/// EQUIPMENT.md 5.2): one a body place from the hub's list of what is worn, and the
/// bones they cover between them; the patches as `worn_overlay` finds them.
pub(super) fn template_overlay(
    content: &mut Content,
    active: Option<&mut Active>,
    worn: Option<&[String; gm_hub_proto::protocol::PLACES]>,
    body: Option<&str>,
    frame: u8,
) -> Worn {
    let mut out = [None; BODY_PLACES];
    let mut patches = [None; BODY_PLACES];
    let mut hide = 0;
    let (Some(worn), Some(active)) = (worn, active) else {
        return (out, 0, patches);
    };
    let (gpu, characters, avatars) = (
        &active.gpu,
        &mut active.renderer.characters,
        &mut active.avatars,
    );
    for (i, index) in gm_hub_proto::protocol::BODY_INDICES.iter().enumerate() {
        let Some(model) = template_model(content, Some(worn[*index].as_str())) else {
            continue;
        };
        if content.is_patch(&model) {
            patches[i] = content.patch(&model, body, frame, |p| Some(avatars.add_patch(p.clone())));
        } else if let Some(slot) =
            content.overlay(&model, body, frame, |m| Some(characters.add_model(gpu, m)))
        {
            out[i] = Some(slot);
            hide |= content.covers(&model);
        }
    }
    (out, hide, patches)
}

pub(super) fn prop_slot(
    content: &mut Content,
    active: Option<&mut Active>,
    props: &[String],
    index: u16,
) -> Option<usize> {
    let key = props.get(index as usize)?;
    let active = active?;
    let (gpu, characters) = (&active.gpu, &mut active.renderer.characters);
    let slot = content.prop(key, |model| Some(characters.add_model(gpu, model)))?;
    active
        .avatars
        .prop_keys
        .entry(slot)
        .or_insert_with(|| key.clone());
    if content.is_shield(key) {
        active.avatars.flat.insert(slot);
    }
    Some(slot)
}

/// Where the view model of a prop sits (LOOK.md 6.4): the `fit_view` of the template
/// whose model it is, as a matrix in model space; identity for a prop no template fits.
pub(super) fn view_fit_of(content: &Content, key: &str) -> Mat4 {
    content
        .manifest
        .as_ref()
        .and_then(|m| {
            m.templates
                .iter()
                .find(|t| t.model.as_deref() == Some(key))
                .and_then(|t| t.fit_view.as_ref())
        })
        .map_or(Mat4::IDENTITY, gm_model::pose::view_fit)
}

/// The prop of the weapon in the own hand in the gun mode (MODES.md 3.7, LOOK.md 6.4): the
/// ability switched to, by its key in the pack, through the manifest; while a second move
/// that names no prop of its own is in the hand (the Kick, a blow of the legs), the
/// primary's, which stays in it (2026-12-25); `None` in another mode or for a hand with
/// nothing. The zone says the same with a `Look`, a round trip later (`look_of`).
pub(super) fn gun_hand_prop(
    content: &Content,
    pack: Option<&ContentPack>,
    c: &gm_net::client::ClientState,
) -> Option<String> {
    let kit = &c.sheet.kit;
    let in_hand = gun_hand(c)?;
    match kit_prop(content, pack, kit, in_hand) {
        None if Some(in_hand) == kit.secondary => kit_prop(content, pack, kit, kit.primary?),
        own => own,
    }
}

/// The prop the ability in the own hand in the gun mode names itself (MODES.md 3.7):
/// `None` for one that names none (the Kick: a blow struck by no weapon, whatever the hand
/// holds), in another mode or for a hand with nothing.
pub(super) fn gun_hand_own_prop(
    content: &Content,
    pack: Option<&ContentPack>,
    c: &gm_net::client::ClientState,
) -> Option<String> {
    kit_prop(content, pack, &c.sheet.kit, gun_hand(c)?)
}

/// The kit's slot in the own hand in the gun mode; `None` in another mode.
fn gun_hand(c: &gm_net::client::ClientState) -> Option<u8> {
    let kit = &c.sheet.kit;
    (kit.mode == gm_core::vocab::Mode::Fps)
        .then(|| c.mover.in_hand(kit))
        .flatten()
}

/// The prop a kit slot's ability names (CONTENT.md 3), by its key in the pack, through the
/// manifest.
fn kit_prop(
    content: &Content,
    pack: Option<&ContentPack>,
    kit: &gm_core::build::Kit,
    slot: u8,
) -> Option<String> {
    let def = kit.abilities.get(slot as usize)?.id.0.checked_sub(1)? as usize;
    let key = &pack?.abilities.get(def)?.key;
    content
        .manifest
        .as_ref()?
        .abilities
        .iter()
        .find(|a| &a.key == key)?
        .prop
        .clone()
}

/// How far along the reload of the firearm in the own hand is (MODES.md 3.2): 0 when
/// none is under way, rising to 1 as it ends.
pub(super) fn reload_progress(c: &gm_net::client::ClientState) -> f32 {
    let Some((f, g)) = c.mover.gun_in_hand(&c.sheet.kit) else {
        return kit_progress(c);
    };
    let Some(until) = g.reload_until else {
        return kit_progress(c);
    };
    let left = gm_core::sim::tick_delta(until, c.tick).max(0) as f32;
    (1.0 - left / f.reload.max(1) as f32).clamp(0.0, 1.0)
}

/// How far along an item's use is (MODES.md 11.3), 0 when none: the view model is
/// lowered and worked as for a reload.
pub(super) fn kit_progress(c: &gm_net::client::ClientState) -> f32 {
    c.mover.use_progress(c.tick, c.rate.dt()).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The gun mode's own hand (MODES.md 3.7, LOOK.md 6.4, 2026-12-25), the frame a key is
    /// pressed, as the zone tells everybody a round trip later (`look_of`): on `1 2 3` the
    /// weapon switched to; a second move that names no prop of its own (the Kick) keeps the
    /// primary's weapon in the hand, one that names one (the pistol) holds its own. The
    /// ability's own prop (`gun_hand_own_prop`, which says a blow is struck by no weapon) is
    /// the Kick's none whatever the hand holds.
    #[test]
    fn the_gun_hand_keeps_its_weapon_through_a_move_without_one() {
        let assets = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets");
        let content = Content::load(&assets);
        let rate = TickRate::COMBAT;
        let pack = gm_content::load_dir(&assets.join("content"), rate).expect("the pack");
        let index = |key: &str| {
            pack.find(key)
                .unwrap_or_else(|| panic!("{key} in the pack"))
        };
        let musketeer = pack.build("musketeer").expect("the gun's preset").clone();
        type Hands = [Option<&'static str>; 3];
        // (the primary, the second move, what the hand holds on 1, 2, 3, and what the
        // ability on each names itself)
        let kits: [(&str, &str, Hands, Hands); 4] = [
            (
                "firebolt",
                "kick",
                [Some("staff"), Some("staff"), Some("dagger")],
                [Some("staff"), None, Some("dagger")],
            ),
            (
                "musket",
                "kick",
                [Some("musket"), Some("musket"), Some("dagger")],
                [Some("musket"), None, Some("dagger")],
            ),
            (
                "musket",
                "pistol",
                [Some("musket"), Some("pistol"), Some("dagger")],
                [Some("musket"), Some("pistol"), Some("dagger")],
            ),
            (
                "fire_blow",
                "kick",
                [None, None, Some("dagger")],
                [None, None, Some("dagger")],
            ),
        ];
        for (primary, secondary, hands, own) in kits {
            let mut build = musketeer.clone();
            build.primary = index(primary);
            build.secondary = index(secondary);
            let mut c = ClientState::new(1, rate, Sheet::new(build, &pack, 1));
            for key in 0..3 {
                c.mover.held = key as u8;
                let what = format!("{primary} and {secondary}, key {}", key + 1);
                assert_eq!(
                    gun_hand_prop(&content, Some(&pack), &c).as_deref(),
                    hands[key],
                    "{what}"
                );
                assert_eq!(
                    gun_hand_own_prop(&content, Some(&pack), &c).as_deref(),
                    own[key],
                    "{what}"
                );
            }
            // Out of the gun mode the hand is what is worn, which the zone's look draws.
            c.sheet.kit.mode = gm_core::vocab::Mode::Action;
            assert_eq!(gun_hand_prop(&content, Some(&pack), &c), None);
        }
    }
}
