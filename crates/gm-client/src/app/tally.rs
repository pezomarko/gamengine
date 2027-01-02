//! What the own hand dealt and healed (CLIENT.md 4.7): in the fight that goes on or was
//! last fought, and in the whole stay in the zone. Counted always; shown, and said as a
//! fight or a stay ends, for who switched it on (`Settings::meter`).

use gm_hub_proto::protocol::CharacterId;
use gm_words::{Arg, W, say};

use super::*;
use crate::notice::{Sum, Tone};

/// A fight is over when the own body neither struck, was struck nor healed for this long:
/// the eight seconds the HUD's plate keeps whom it fought.
const FIGHT_OVER_SECS: f32 = 8.0;

#[derive(Debug, Default)]
pub(super) struct Tally {
    /// The fight that goes on, or the last one fought.
    fight: Sum,
    /// The stay in the zone.
    stay: Sum,
    /// When the fight's last blow or healing was, in the app's seconds; `None`: no fight
    /// goes on.
    last: Option<f32>,
    cut_off: Option<(CharacterId, String)>,
}

impl Tally {
    /// Something of a fight happened at `now`: after a calm it is a new fight's first.
    pub(super) fn struck(&mut self, now: f32) {
        if self.last.is_none() {
            self.fight = Sum::default();
        }
        self.last = Some(now);
    }

    /// The own hand took `amount` off somebody's health.
    pub(super) fn dealt(&mut self, amount: u32, now: f32) {
        self.struck(now);
        self.fight.dealt += u64::from(amount);
        self.stay.dealt += u64::from(amount);
    }

    /// The own hand gave somebody `amount` of health back.
    pub(super) fn healed(&mut self, amount: u32, now: f32) {
        self.struck(now);
        self.fight.healed += u64::from(amount);
        self.stay.healed += u64::from(amount);
    }

    /// The frame's: the fight that ended with it, if it has anything to tell.
    pub(super) fn step(&mut self, now: f32) -> Option<Sum> {
        let over = self.last.is_some_and(|last| now - last >= FIGHT_OVER_SECS);
        if !over {
            return None;
        }
        self.last = None;
        Some(self.fight).filter(|sum| *sum != Sum::default())
    }

    /// The zone is left: what the stay came to, if anything, and all of it is forgotten.
    pub(super) fn leave(&mut self) -> Option<Sum> {
        let stay = std::mem::take(self).stay;
        Some(stay).filter(|sum| *sum != Sum::default())
    }

    pub(super) fn cut_off(&mut self, who: CharacterId, zone: &str) {
        self.cut_off = Some((who, zone.to_string()));
    }

    pub(super) fn comes_in(&mut self, who: CharacterId, zone: &str) {
        let back = self.cut_off.take();
        if back.is_none_or(|(was, left)| was != who || left != zone) {
            *self = Tally::default();
        }
    }

    /// The fight's and the stay's, for the HUD.
    pub(super) fn sums(&self) -> [Sum; 2] {
        [self.fight, self.stay]
    }
}

fn told(row: W, sum: Sum, place: &str) -> String {
    say(
        row,
        &[
            ("dealt", Arg::Int(sum.dealt as i64)),
            ("healed", Arg::Int(sum.healed as i64)),
            ("place", place.into()),
        ],
    )
}

impl App {
    fn my_id(&self) -> Option<u32> {
        let c = self.online.as_ref()?.client.as_ref()?;
        Some(c.my_id)
    }

    /// `FromZone::Hit`, for the count: the own hand's blow, or a blow on the own body.
    pub(super) fn tally_hit(&mut self, attacker: u32, target: u32, amount: u16) {
        let (me, now) = (self.my_id(), self.clock.started.elapsed().as_secs_f32());
        if me == Some(attacker) {
            self.screens.tally.dealt(u32::from(amount), now);
        } else if me == Some(target) {
            self.screens.tally.struck(now);
        }
    }

    /// `FromZone::Healed`, for the count: what the own hand healed, the own body too.
    pub(super) fn tally_healed(&mut self, source: u32, amount: u32) {
        if self.my_id() == Some(source) {
            let now = self.clock.started.elapsed().as_secs_f32();
            self.screens.tally.healed(amount, now);
        }
    }

    /// Each frame: a fight that ended is said in a toast, and so in the chat's log, for who
    /// has the count switched on; and what the HUD shows of it, for the same.
    pub(super) fn tally_frame(&mut self) -> Option<[Sum; 2]> {
        let now = self.clock.started.elapsed().as_secs_f32();
        let ended = self.screens.tally.step(now);
        if !self.settings.meter {
            return None;
        }
        if let Some(sum) = ended {
            let said = told(W::UiMeterFightOver, sum, "");
            self.screens.notices.toast("meter.fight", Tone::Plain, said);
        }
        Some(self.screens.tally.sums())
    }

    /// The zone is left for another (`take_travel`): what the stay came to is said, as a
    /// fight's end is.
    pub(super) fn tally_leave(&mut self, zone: &str) {
        let stay = self.screens.tally.leave();
        if let Some(sum) = stay.filter(|_| self.settings.meter) {
            let place = crate::words::place(zone).0;
            let said = told(W::UiMeterStayOver, sum, place);
            self.screens.notices.toast("meter.stay", Tone::Plain, said);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// CLIENT.md 4.7: a fight is the blows and healings with less than eight seconds between
    /// them; the next one begins at nothing; the stay keeps all of them until the zone is
    /// left.
    #[test]
    fn a_fight_is_counted_until_eight_seconds_of_calm_and_the_stay_until_it_ends() {
        let mut t = Tally::default();
        assert_eq!(t.step(0.0), None);
        t.dealt(40, 1.0);
        t.healed(15, 2.0);
        t.struck(6.0);
        t.dealt(60, 9.0);
        assert_eq!(t.step(16.9), None, "the last blow was 7.9 s ago");
        let fight = Sum {
            dealt: 100,
            healed: 15,
        };
        assert_eq!(t.sums(), [fight, fight]);
        assert_eq!(t.step(17.0), Some(fight));
        // Over, it is still what the HUD shows, and said once.
        assert_eq!(t.step(30.0), None);
        assert_eq!(t.sums(), [fight, fight]);
        // The next fight begins at nothing; the stay goes on.
        t.dealt(7, 40.0);
        let both = Sum {
            dealt: 107,
            healed: 15,
        };
        let next = Sum {
            dealt: 7,
            healed: 0,
        };
        assert_eq!(t.sums(), [next, both]);
        // A fight in which the own hand did nothing has nothing to tell.
        assert_eq!(t.step(48.0), Some(next));
        t.struck(50.0);
        assert_eq!(t.step(58.0), None);
        assert_eq!(t.leave(), Some(both));
        assert_eq!(t.sums(), [Sum::default(); 2]);
        assert_eq!(t.leave(), None);
    }

    #[test]
    fn the_count_is_one_characters_and_waits_only_for_who_was_cut_off() {
        let (tosta, hunta) = (7, 9);
        let of = |dealt| Sum { dealt, healed: 0 };
        let fought = |who| {
            let mut t = Tally::default();
            t.comes_in(who, "town");
            t.dealt(18, 1.0);
            t
        };
        let mut t = fought(tosta);
        t.comes_in(hunta, "town");
        assert_eq!(t.sums(), [Sum::default(); 2]);
        assert_eq!(t.step(20.0), None, "the other one's fight is not told");
        let mut t = fought(tosta);
        t.comes_in(tosta, "town");
        assert_eq!(t.sums(), [Sum::default(); 2], "the stay ended as it left");

        let cut = || {
            let mut t = fought(tosta);
            t.cut_off(tosta, "town");
            t
        };
        let mut t = cut();
        t.comes_in(tosta, "town");
        assert_eq!(t.sums(), [of(18); 2]);
        t.comes_in(tosta, "town");
        assert_eq!(t.sums(), [Sum::default(); 2], "cut off once, kept once");
        for (who, zone) in [(hunta, "town"), (tosta, "dungeon")] {
            let mut t = cut();
            t.comes_in(who, zone);
            assert_eq!(t.sums(), [Sum::default(); 2], "{who} in {zone}");
        }
    }

    #[test]
    fn the_ends_are_said_in_the_table_s_words() {
        let sum = Sum {
            dealt: 1240,
            healed: 310,
        };
        assert_eq!(
            told(W::UiMeterFightOver, sum, ""),
            "Fight over: 1240 damage dealt, 310 healed."
        );
        assert_eq!(
            told(W::UiMeterStayOver, sum, "Dungeon"),
            "Dungeon, in all: 1240 damage dealt, 310 healed."
        );
    }
}
