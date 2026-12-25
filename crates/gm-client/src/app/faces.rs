//! Whose face a screen shows (CONTENT.md 5.3, LOOK.md 2.4). One function picks the
//! picture of who stands in the zone, `face_of`: the target's frame, the squad's and the
//! party's rows, the people's page, a trade's window and the smith's call it, and none of
//! them guesses. What it follows is the order a body is drawn in (CONTENT.md 3.2), so the
//! face in a frame is the face of what stands there. (Until 2026-12-24 the HUD asked by the
//! body alone, and a creature has none: the Warden had the brute's face, the sparring
//! master and the smith the soldier's, and a trader none at all.)

use super::*;
use gm_model::manifest::{Manifest, Who};
use gm_model::rig::frame_index;

/// The picture of the entity `id` as it is drawn: its icon's key (`portrait/warden`).
/// Nothing for somebody the zone has not announced or the bundle has no picture of, and
/// for a player in a model of their own, whom no bundle has seen: the frame alone is
/// better than another's face.
pub(crate) fn face_of(o: &Online, manifest: Option<&Manifest>, id: u32) -> Option<String> {
    if o.names.get(&id).is_some_and(|n| n.2.is_some()) {
        return None;
    }
    // The own body is what the own build says: a respec is known here first.
    let own = o.client.as_ref().filter(|c| c.my_id == id);
    let body = match own {
        Some(c) => c.sheet.build.body,
        None => o.bodies.get(&id).copied(),
    };
    let seen = Announced {
        look: o.looks.get(&id).copied().unwrap_or_default(),
        kind: o.kinds.get(&id).copied(),
        body,
        frame: own.map(|c| frame_index(c.sheet.build.frame)),
    };
    let who = who_is(o.pack.as_ref(), &o.props, seen);
    manifest?.face(who).map(str::to_string)
}

/// The face of who keeps a stall, as the keeper is drawn (`stalls_in_sight`), there or away.
pub(crate) fn face_of_keeper(
    o: &Online,
    manifest: Option<&Manifest>,
    stall: &StallEntry,
) -> Option<String> {
    if stall.model.is_some() {
        return None;
    }
    let seen = Announced {
        look: stall.look,
        kind: None,
        body: stall.body,
        frame: Some(stall.frame),
    };
    let who = who_is(o.pack.as_ref(), &o.props, seen);
    manifest?.face(who).map(str::to_string)
}

/// What the zone has said of somebody that their face is found by.
#[derive(Clone, Copy, Default)]
struct Announced {
    look: Look,
    kind: Option<BodyKind>,
    body: Option<u16>,
    /// Their frame, where it is told beside the body.
    frame: Option<u8>,
}

/// The same by the content's keys: the look the zone names, the creature's kind, the body,
/// and the frame, which is the creature's or the body's where nobody told it.
fn who_is<'a>(pack: Option<&'a ContentPack>, props: &'a [String], seen: Announced) -> Who<'a> {
    let creature = match seen.kind {
        Some(BodyKind::Creature { def }) => pack.and_then(|p| p.creatures.get(def as usize)),
        _ => None,
    };
    let body = seen.body.and_then(|b| pack?.bodies.get(b as usize));
    let frame = creature.map(|c| c.build.frame).or(body.map(|b| b.frame));
    Who {
        look: props.get(seen.look.body as usize).map(String::as_str),
        creature: creature.map(|c| c.key.as_str()),
        body: body.map(|b| b.key.as_str()),
        frame: seen.frame.or(frame.map(frame_index)),
    }
}

/// The body somebody is seen to be: their own, unless the zone draws them in a look (a
/// trader is a character of some body and is drawn as the trader), whose body it is not.
pub(crate) fn seen_body(o: &Online, id: u32) -> Option<&gm_core::build::BodyDef> {
    let look = o.looks.get(&id).copied().unwrap_or_default();
    body_in(o.pack.as_ref()?, &o.props, look, *o.bodies.get(&id)?)
}

fn body_in<'a>(
    pack: &'a ContentPack,
    props: &[String],
    look: Look,
    body: u16,
) -> Option<&'a gm_core::build::BodyDef> {
    let own = props.get(look.body as usize).is_none();
    pack.bodies.get(body as usize).filter(|_| own)
}

/// The people of the zone by this name (the ones that are people: a hired copy of somebody
/// bears their name too).
pub(crate) fn person_named(o: &Online, name: &str) -> Option<u32> {
    let is = |id: &u32, n: &str| n == name && o.kinds.get(id) == Some(&BodyKind::Human);
    o.names
        .iter()
        .find(|(id, n)| is(id, &n.0))
        .map(|(id, _)| *id)
}

#[cfg(test)]
mod tests;
