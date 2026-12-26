//! The journey's map in the app (CLIENT.md 4.5.2): what it is shown of the zone's state
//! (`journey_map::MapView`), its opening, and what it asks for: the way to a stage, or the
//! ways out of a place whose map has no mark for it.

use super::*;
use crate::journey_map::{Lost, MapView, NEED, Walk, Way};
use crate::notice::Tone;
use gm_words::{W, find, say};

/// The trial whose fight is won and whose wash at the shrine is left, as the zone said.
fn washing(o: &Online) -> Option<&str> {
    let part = o.hud.part.as_ref()?;
    part.over.then_some(part.key.as_str())
}

/// Whether a stage's own place is in this map: its mark (`gm_goal` of its key), or the
/// shrine it waits at.
fn in_map(o: &Online, marks: &HudMarks, stage: &gm_core::build::StageDef) -> bool {
    let lost = o
        .pack
        .as_ref()
        .is_some_and(|p| o.stage_gone(p, stage).is_some());
    !lost
        && (marks.goals.iter().any(|g| g.key == stage.key)
            || (washing(o) == Some(&stage.trial) && !marks.shrines.is_empty()))
}

/// The way to each of the pack's stages from the own body, by this map's marks: the
/// stage's own place, else the way out to its zone (`to:<zone>`): the objective's own
/// reading (`goal_of`).
fn ways(o: &Online, marks: &HudMarks) -> Vec<Option<Way>> {
    let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
        return Vec::new();
    };
    pack.stages
        .iter()
        .map(|stage| {
            let goal = goal_of(o, c, stage, marks)?;
            Some(Way {
                in_map: in_map(o, marks, stage),
                far: (goal.dist > HERE_UNITS).then_some(goal.dist),
            })
        })
        .collect()
}

fn lost(o: &Online, marks: &HudMarks) -> Vec<Option<Lost>> {
    let Some(pack) = &o.pack else {
        return Vec::new();
    };
    let out = hud_view::out_of_here(marks).map_or("", |(_, zone)| crate::words::place(zone).0);
    pack.stages
        .iter()
        .map(|stage| {
            Some(Lost {
                why: o.stage_gone(pack, stage)?,
                out: out.to_string(),
            })
        })
        .collect()
}

impl App {
    /// The journey's map, opened on a stage by its key, or on the one the character stands
    /// at: `J`, the menu's row, my character's window, the objective's paper under a
    /// finger or a free pointer, a card that names a stage. Every other window gives way
    /// to it. Nothing without a body in a zone, or in a pack without a journey.
    pub(super) fn open_journey_map(&mut self, stage: Option<&str>) {
        let walks = self
            .online
            .as_ref()
            .filter(|o| o.client.is_some())
            .and_then(|o| o.pack.as_ref())
            .is_some_and(|pack| !pack.stages.is_empty());
        if !walks {
            return;
        }
        self.close_windows();
        self.screens.journey = Some(JourneyMap::on(stage));
        self.release_keys();
    }

    /// The map when it is open and nothing is over it.
    pub(super) fn journey_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
    ) {
        let hands = self.hands();
        let (Some(map), Some(o), None) =
            (&mut self.screens.journey, &self.online, &self.screens.menu)
        else {
            return;
        };
        let (Some(c), Some(pack)) = (&o.client, &o.pack) else {
            return;
        };
        ui.fit_window(NEED.0, NEED.1);
        let ways = ways(o, &self.hud_kept.marks);
        let lost = lost(o, &self.hud_kept.marks);
        let view = MapView {
            walk: Walk {
                pack,
                journey: o.hud.journey.as_ref(),
                struck: o.hud.struck,
                build: &c.sheet.build,
                worn: &o.worn,
            },
            name: &self.opts.name,
            hands,
            zone: &o.zone_name,
            ways: &ways,
            lost: &lost,
            washing: washing(o),
            manifest: self.content.manifest.as_ref(),
        };
        actions.journey = map.frame(ui, &view);
    }

    /// What the map asked for.
    pub(super) fn journey_act(&mut self, action: MapAction) {
        match action {
            MapAction::None => {}
            MapAction::Close => self.screens.journey = None,
            MapAction::ShowWay(stage) => {
                self.screens.journey = None;
                self.lead_to(&stage);
            }
            // The card of the ways out, with that place picked (with no hub to ask there
            // is none, and nobody to travel by).
            MapAction::Travel(zone) => {
                self.screens.journey = None;
                self.open_ways(Some(zone));
            }
        }
    }

    /// The objective and the gold marker turn to a stage (the one the character stands at:
    /// back to following the journey), and the game says what to follow. Said by the map
    /// and by the Journey tab once they are out of the way.
    pub(super) fn lead_to(&mut self, stage: &str) {
        let Some(o) = &mut self.online else { return };
        o.hud.way_to = None;
        let marks = &self.hud_kept.marks;
        if way_now(o, marks).is_none_or(|(own, _)| own != stage) {
            o.hud.way_to = Some(stage.to_string());
        }
        let far = way_now(o, marks).and_then(|(_, far)| far);
        let Some(pack) = &o.pack else { return };
        let Some(def) = pack.stages.iter().find(|s| s.key == stage) else {
            return;
        };
        let gone = o.stage_gone(pack, def);
        let words = match far {
            Some(far) if far <= HERE_UNITS && gone.is_some() => {
                gone.map(|gone| gm_words::order::stage_gone(stage, gone))
            }
            // One stands there: what to do is all there is to say.
            Some(far) if far <= HERE_UNITS => find("stage", stage, "do").map(str::to_string),
            Some(_) => {
                let place = match in_map(o, marks, def) {
                    true if washing(o) == Some(&def.trial) => "shrine",
                    true if def.trial == gm_net::control::RITE => "altar",
                    true => stage,
                    false if gone.is_some() => {
                        hud_view::out_of_here(marks).map_or("", |(_, zone)| zone)
                    }
                    false => &def.zone,
                };
                find("place", place, "the").map(|the| say(W::UiMapFollow, &[("the", the.into())]))
            }
            None => None,
        };
        if let Some(words) = words {
            self.screens.notices.toast("way", Tone::Plain, words);
        }
    }

    /// Whether a point of the frame is on the objective's paper, as the last frame drew it.
    pub(super) fn on_tracker(&self, at: (f32, f32)) -> bool {
        self.hud_kept
            .layout
            .as_ref()
            .and_then(HudPlaces::tracker_paper)
            .is_some_and(|paper| paper.contains(at))
    }
}
