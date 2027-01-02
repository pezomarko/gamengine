//! The bars rise evenly (LOOK.md 3.1, SKILLS.md 2.1). What the zone says of a body comes in
//! whole points and with its snapshots, and a forecast of ST or MP is put right by them
//! (`gm_net::client`): a bar drawn as they come stands and leaps. What is drawn follows the
//! value: upward over a few tenths of a second, never above it and never back; downward at
//! once, for a wound and a cost are news. Only the picture: what the hand can pay for is
//! asked of the value itself.

use std::collections::HashMap;

/// The time constant of each of the two followers, seconds: a steady rise is drawn twice
/// this late.
const GLIDE_SECS: f32 = 0.15;
/// A seated body pays for nothing: its ST or MP that falls by no more than this is a
/// forecast put right by the zone's whole points, and the bar waits for it, points.
const HELD_POINTS: f32 = 2.0;

/// One bar: a follower of the value, and the drawn one that follows it. Two in a row, so
/// that a step of the value changes the pace and not the place.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Glide {
    mid: f32,
    drawn: f32,
}

impl Glide {
    fn at(value: f32) -> Glide {
        Glide {
            mid: value,
            drawn: value,
        }
    }

    /// `dt` seconds on, with the value at `value`.
    fn to(self, value: f32, dt: f32) -> Glide {
        let part = 1.0 - (-dt.max(0.0) / GLIDE_SECS).exp();
        let mid = self.mid.min(value);
        let mid = mid + (value - mid) * part;
        let drawn = self.drawn.min(value);
        Glide {
            mid,
            drawn: drawn + (mid - drawn).max(0.0) * part,
        }
    }

    /// As `to`, of a pool the body pays nothing out of (`HELD_POINTS`).
    fn held_to(self, value: f32, dt: f32) -> Glide {
        let dip = self.drawn - value;
        let held = dip > 0.0 && dip <= HELD_POINTS;
        self.to(if held { self.drawn } else { value }, dt)
    }
}

/// The bars of everybody in sight between two frames.
#[derive(Debug, Default)]
pub(crate) struct Glides {
    /// The own HP, ST and MP; none while the body is dead or not here yet, so that one that
    /// comes to life has what it has.
    own: Option<[Glide; 3]>,
    /// The health of each other body the zone sends one for.
    others: HashMap<u32, Glide>,
}

impl Glides {
    /// A frame: the own HP, ST and MP and whether the body sits (`None`: no living body),
    /// and the others' health.
    pub fn step(
        &mut self,
        dt: f32,
        own: Option<([f32; 3], bool)>,
        others: impl Iterator<Item = (u32, u16)>,
    ) {
        self.own = own.map(|(now, seated)| match self.own {
            // (Health is the zone's own word, and a wound is never held back.)
            Some([hp, st, mp]) if seated => [
                hp.to(now[0], dt),
                st.held_to(now[1], dt),
                mp.held_to(now[2], dt),
            ],
            Some(was) => std::array::from_fn(|i| was[i].to(now[i], dt)),
            None => now.map(Glide::at),
        });
        let was = std::mem::take(&mut self.others);
        self.others = others
            .map(|(id, health)| {
                let health = f32::from(health);
                let glide = match was.get(&id) {
                    Some(was) if was.drawn > 0.0 => was.to(health, dt),
                    _ => Glide::at(health),
                };
                (id, glide)
            })
            .collect();
    }

    /// The own pools as drawn.
    pub fn own(&self) -> Option<[f32; 3]> {
        self.own.map(|pools| pools.map(|g| g.drawn))
    }

    /// Another body's health as drawn.
    pub fn health(&self, id: u32) -> Option<f32> {
        self.others.get(&id).map(|g| g.drawn)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::Vec3;
    use gm_core::collide::BoxWorld;
    use gm_core::sim::{Driver, Input, Player, Zone, buttons, test_content};
    use gm_core::tick::TickRate;
    use gm_net::client::ClientState;
    use gm_net::quant;
    use gm_net::snapshot::{EntityState, OwnState, Snapshot, SpawnInfo, flags};
    use std::collections::VecDeque;

    const FPS: f32 = 60.0;

    fn word(p: &Player, tick: u32, ran: u32) -> Snapshot {
        let mut s = Snapshot::new(tick);
        s.last_input_tick = ran;
        // As `gm_server::session::own_state` has them: whole points, rounded.
        s.own = OwnState {
            stamina: p.mover.stamina.round() as u16,
            focus: p.mover.focus.round() as u16,
            ..OwnState::default()
        };
        s.entities = vec![EntityState {
            id: p.id,
            spawn: SpawnInfo::Player {
                frame: 1,
                team: p.team(),
                aspects: 0,
            },
            pos: quant::quantize_pos3(p.mover.mv.origin.into()),
            yaw: 0,
            pitch: 900,
            vel: Some(quant::quantize_vel3(p.mover.mv.velocity.into())),
            anim: p.anim,
            acting: 0,
            health: Some(p.health as u16),
            flags: flags::ALIVE | flags::ON_GROUND,
            status: 0,
        }];
        s.normalize(None);
        s
    }

    /// The pools frame by frame from the press of SIT until all three are full, as the
    /// client has them, as they are drawn and as the zone has them. The zone is the real
    /// one; a frame takes 3 ticks to it and its word 3 to 5 back, unevenly, as over a
    /// network. `friendly`: what the ground is (SKILLS.md 2.2). `deep`: how many times their
    /// own the pools hold, for a rest that reaches its deepest. `mate`: another person of
    /// the party, who sits down at that tick.
    fn a_sit(rate: TickRate, friendly: bool, deep: u8, mate: Option<u32>) -> Vec<[[f32; 3]; 3]> {
        let world = BoxWorld::floor();
        let at = Vec3::new(0.0, 0.0, 24.03);
        let mut zone = Zone::new(rate, 7, Vec::new(), test_content::pack(rate));
        let mut sheet = test_content::phase2_sheet(rate);
        sheet.derived.health *= i32::from(deep);
        sheet.derived.stamina *= f32::from(deep);
        sheet.derived.focus *= f32::from(deep);
        let me = zone.add_body(sheet.clone(), at, 0.0, Driver::Client);
        let other = mate.map(|_| {
            let at = Vec3::new(300.0, 0.0, 24.03);
            let id = zone.add_body(sheet.clone(), at, 0.0, Driver::Client);
            zone.set_party(me, 5);
            zone.set_party(id, 5);
            id
        });
        zone.set_friendly(me, friendly);
        zone.player_mut(me).unwrap().health = 10;
        let mut c = ClientState::new(me, rate, sheet);
        let d = c.sheet.derived;
        let full = [d.health as f32, d.stamina, d.focus];
        let press = |tick, at| Input {
            buttons: if tick == at { buttons::SIT } else { 0 },
            ..Input::default()
        };
        let mut frames = VecDeque::new();
        let mut words = VecDeque::new();
        let mut glides = Glides::default();
        let (mut out, mut owed) = (Vec::new(), 0.0);
        for tick in 1..60 * 64 {
            if c.synced() {
                let input = press(tick, 40);
                c.local_tick(&world, input);
                frames.push_back((tick + 3, c.tick, input));
            }
            while frames.front().is_some_and(|(due, ..)| *due <= tick) {
                let (_, number, input) = frames.pop_front().unwrap();
                zone.queue_input(me, number, input, 0);
            }
            if let (Some(id), Some(at)) = (other, mate) {
                zone.queue_input(id, tick, press(tick, at), 0);
            }
            // (Emptied here and not before the first word, so that the forecast begins right.)
            if tick == 20 {
                let p = zone.player_mut(me).unwrap();
                (p.mover.stamina, p.mover.focus) = (0.0, 0.0);
            }
            zone.step(&world);
            let p = zone.player(me).unwrap();
            let zone_has = [p.health as f32, p.mover.stamina, p.mover.focus];
            words.push_back((tick + 3 + tick * 7 % 3, word(p, tick, p.last_input_tick)));
            while words.front().is_some_and(|(due, _)| *due <= tick) {
                let (_, s) = words.pop_front().unwrap();
                c.on_snapshot(&world, &s.encode(None)).unwrap();
            }
            owed += rate.dt();
            if !c.synced() {
                continue;
            }
            while owed >= 1.0 / FPS {
                owed -= 1.0 / FPS;
                let has = [c.own_health as f32, c.mover.stamina, c.mover.focus];
                let seated = c.mover.seated();
                glides.step(1.0 / FPS, Some((has, seated)), std::iter::empty());
                let drawn = glides.own().unwrap();
                if seated {
                    out.push([has, drawn, zone_has]);
                }
                if seated && (0..3).all(|i| full[i] - drawn[i] < 0.05) {
                    assert_eq!(c.stats.corrections, 0);
                    return out;
                }
            }
        }
        panic!("never full: {:?} of {full:?}", out.last());
    }

    /// The furthest one frame takes a bar down and up, points.
    fn leaps(run: &[[[f32; 3]; 3]], which: usize, pool: usize) -> (f32, f32) {
        run.windows(2).fold((0.0f32, 0.0f32), |(down, up), two| {
            let by = two[1][which][pool] - two[0][which][pool];
            (down.max(-by), up.max(by))
        })
    }

    /// The director, 2027-01-01: "sitting fills up bars erratically, especially when shifts
    /// to faster replenish". From empty to full, across the rest's start and its deepening
    /// (SKILLS.md 2.1), every bar only rises, never stands while the zone fills it, and
    /// goes no faster in a frame than about the zone's own pace there.
    #[test]
    fn a_sit_fills_every_bar_evenly() {
        // Alone, in the wild and in a town; on ground that is not what its zone's rate says;
        // and with one of the party who sits down later. Of the last four nobody tells the
        // client, so its forecast is wrong for a while, and the bars are still even.
        // (`under`: what part of the zone's pace a bar keeps at the least, `over`: how much
        // faster than its fastest second a bar may go.)
        for (rate, friendly, deep, mate, under, over) in [
            (TickRate::COMBAT, false, 1, None, 0.8, 1.1),
            (TickRate::COMBAT, false, 6, None, 0.8, 1.1),
            (TickRate::TOWN, true, 1, None, 0.8, 1.1),
            (TickRate::TOWN, true, 6, None, 0.8, 1.1),
            (TickRate::TOWN, false, 1, None, 0.4, 1.6),
            (TickRate::COMBAT, true, 1, None, 0.4, 1.6),
            (TickRate::COMBAT, false, 1, Some(300), 0.4, 1.6),
            (TickRate::COMBAT, false, 6, Some(500), 0.4, 1.6),
        ] {
            let run = a_sit(rate, friendly, deep, mate);
            for (pool, name) in ["HP", "ST", "MP"].into_iter().enumerate() {
                let case = format!(
                    "{name} at {} Hz, friendly {friendly}, pools x{deep}, mate {mate:?}",
                    rate.hz()
                );
                let second = FPS as usize;
                let rise =
                    |which: usize, at: usize| run[at + second][which][pool] - run[at][which][pool];
                let pace = (0..run.len() - second)
                    .map(|at| rise(2, at))
                    .fold(0.0, f32::max);
                let (down, up) = leaps(&run, 1, pool);
                assert_eq!(down, 0.0, "{case}: the bar fell back");
                assert!(
                    up <= over * pace / FPS,
                    "{case}: the bar leapt {up} points in a frame, the zone's pace is {}",
                    pace / FPS
                );
                let full = run.last().unwrap()[2][pool];
                for at in second..run.len() - second {
                    let least = (at - second..=at)
                        .map(|at| rise(2, at))
                        .fold(f32::MAX, f32::min);
                    let filling = run[at + second][2][pool] < full;
                    assert!(
                        !filling || rise(1, at) >= under * least - 0.05,
                        "{case}: the bar stood at frame {at}: {} of {least}",
                        rise(1, at)
                    );
                }
            }
        }
    }
}
