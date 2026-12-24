use super::*;
use gm_core::collide::Aabb;
use gm_net::control::Returning;
use gm_words::{W, num, order, say};

/// Nearer than this to its edge the own body is at the door of a room that is shut to it:
/// the zone's mover and the prediction stop it there, so it can come no nearer.
const AT_THE_DOOR: f32 = 1.5;
/// And from this far off the tracker says so already: 3 m.
const BEFORE_THE_DOOR: f32 = 96.0;

/// One box of a room that is shut to the own character.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ShutRoom {
    pub edge: Aabb,
    /// The room, and the stage that opens it, as the words table calls them.
    pub place: String,
    pub opens: String,
}

/// The journey's order (START.md 5, "In order") as this client knows it: the rooms of the
/// map that are shut to the own character, worked out from the journey the zone told by the
/// zone's own rule (`gm_bsp::shut_rooms`), and the creatures the zone said are on their way
/// back.
#[derive(Default)]
pub(crate) struct OrderState {
    /// The map the zone named, which its trials name too.
    pub map: String,
    /// In the order of the prediction's walls (`ClientState::set_wards`).
    pub shut: Vec<ShutRoom>,
    /// It stands at this one's edge, and has been told.
    pub at: Option<usize>,
    /// What the zone said of a room's creatures, and when.
    pub returning: Option<(Returning, Instant)>,
}

impl OrderState {
    /// What the tracker says under the task: the way on is shut and what opens it, or that
    /// the room's enemies are coming back and when.
    pub(super) fn note(&self, c: &ClientState) -> Option<String> {
        let door = c.nearest_ward().filter(|(_, gap)| *gap <= BEFORE_THE_DOOR);
        if let Some(room) = door.and_then(|(i, _)| self.shut.get(i)) {
            return Some(order::shut(&room.place, &room.opens));
        }
        let (returning, since) = self.returning.as_ref()?;
        if !returning.who.is_empty() {
            return None;
        }
        let gone = since.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        // (Whole seconds, and the last one is a second, not nothing.)
        let left = returning.in_ms.saturating_sub(gone).div_ceil(1000).max(1);
        let secs = num::secs(left * 1000);
        Some(say(
            W::SaidRoomBackInText,
            &[("secs", secs.as_str().into())],
        ))
    }
}

impl App {
    /// The rooms shut to the own character on this map, anew: when the zone says where the
    /// character stands, and when another map is loaded. The prediction meets the same
    /// walls the zone's mover does.
    pub(in crate::app) fn keep_order(&mut self) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let (Some(pack), Some(journey), Some(c)) = (&o.pack, &o.hud.journey, &mut o.client) else {
            return;
        };
        let rooms = self.bsp.rooms(pack, &o.hud.order.map);
        let shut = gm_bsp::shut_rooms(&rooms, pack, &journey.passed, journey.bound);
        o.hud.order.shut = shut
            .into_iter()
            .flat_map(|(room, first)| {
                let room = &rooms[room];
                room.boxes.iter().map(|&edge| ShutRoom {
                    edge,
                    place: room.place.clone(),
                    opens: first.key.clone(),
                })
            })
            .collect();
        o.hud.order.at = None;
        c.set_wards(o.hud.order.shut.iter().map(|s| s.edge).collect());
    }

    /// `FromZone::Returning`: the creatures of the room the own body stands in are on their
    /// way back before their time: for this character, or for somebody else in it.
    pub(in crate::app) fn on_returning(&mut self, news: Option<Returning>) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let said = news
            .as_ref()
            .map(|r| order::returns(&r.stage, &r.who, r.bare));
        o.hud.order.returning = news.map(|r| (r, Instant::now()));
        if let Some(said) = said {
            self.toast("room_returns", Tone::Plain, said);
        }
    }

    /// Once a frame: the edges of the shut rooms near the own body are drawn, and who has
    /// run into one is told which room it is and what opens it, once a visit.
    pub(in crate::app) fn at_the_door(&mut self) {
        let Some(o) = self.online.as_mut() else {
            return;
        };
        let Some(c) = &o.client else {
            return;
        };
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let time = self.clock.started.elapsed().as_secs_f32();
        for room in &o.hud.order.shut {
            crate::fx::ward(&mut self.scene.fx, &room.edge, feet, time);
        }
        let nearest = c.nearest_ward();
        let door = nearest.filter(|(_, gap)| *gap <= AT_THE_DOOR);
        let before = nearest.filter(|(_, gap)| *gap <= BEFORE_THE_DOOR);
        if door.is_some() && o.hud.order.at.is_none() {
            o.hud.order.at = door.map(|(i, _)| i);
            let room = door.and_then(|(i, _)| o.hud.order.shut.get(i));
            if let Some(said) = room.map(|r| order::shut(&r.place, &r.opens)) {
                self.toast("room_shut", Tone::Bad, said);
            }
        } else if before.is_none() {
            o.hud.order.at = None;
        }
    }
}
