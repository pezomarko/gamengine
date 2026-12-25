use super::*;
use crate::notice::Tone;
use gm_core::collide::Aabb;
use gm_net::control::Returning;
use gm_words::order;
use std::time::Duration;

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
    /// When a fight of its own was thrown away (`EncounterState::Reset`).
    pub again: Option<Instant>,
}

/// The tracker says that the fight begins again from nothing for this long.
const AGAIN_FOR: Duration = Duration::from_secs(15);

impl OrderState {
    /// What the tracker says under the task: when the enemies of the stage's room are back,
    /// and that the way on is shut and what opens it.
    pub(super) fn notes(&self, c: &ClientState) -> Vec<String> {
        let own = self.returning.as_ref().filter(|(r, _)| r.who.is_empty());
        let back = own.map(|(r, since)| {
            let gone = since.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
            order::back_in(r.in_ms.saturating_sub(gone))
        });
        let door = c.nearest_ward().filter(|(_, gap)| *gap <= BEFORE_THE_DOOR);
        let shut = door
            .and_then(|(i, _)| self.shut.get(i))
            .map(|room| order::shut(&room.place, &room.opens));
        let again = self.again.filter(|at| at.elapsed() < AGAIN_FOR);
        let again = again.map(|_| order::from_nothing().to_string());
        again.into_iter().chain(back).chain(shut).collect()
    }
}

impl Online {
    /// Whether an encounter is the fight of the stage this character stands at, and one
    /// whose beginning again is said.
    pub(in crate::app) fn is_of_the_stage(&self, encounter: &str) -> bool {
        let (Some(pack), Some(journey)) = (&self.pack, &self.hud.journey) else {
            return false;
        };
        let Some((_, stage)) = pack.current_stage(&journey.passed) else {
            return false;
        };
        let fights =
            |t: &gm_core::trial::TrialDef| t.key == stage.trial && t.encounter == encounter;
        pack.trials.iter().any(fights) && order::again(&stage.key, false).is_some()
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
