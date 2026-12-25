use super::*;

/// Offline simulation: the local player against the map, no server.
pub struct Sim {
    pub rate: TickRate,
    pub accumulator: f32,
    pub prev: PlayerState,
    pub curr: PlayerState,
    pub yaw: f32,
    pub pitch: f32,
    pub vars: MoveVars,
}

impl Sim {
    pub fn new(bsp: &Bsp) -> Sim {
        Sim::at(bsp, None)
    }

    /// Start at `start` (`x, y, z, yaw`), or at the map's start.
    pub fn at(bsp: &Bsp, start: Option<[f32; 4]>) -> Sim {
        let (origin, yaw) = match start {
            Some([x, y, z, yaw]) => (Vec3::new(x, y, z), yaw),
            None => bsp
                .player_start()
                .unwrap_or((Vec3::new(0.0, 0.0, 64.0), 0.0)),
        };
        let st = PlayerState::new(origin);
        Sim {
            rate: TickRate::COMBAT,
            accumulator: 0.0,
            prev: st,
            curr: st,
            yaw,
            pitch: 0.0,
            vars: MoveVars::QUAKE,
        }
    }

    /// Advance the simulation by `frame_dt` seconds of wall time in fixed ticks. Returns the
    /// number of ticks run.
    pub fn advance<W: CollisionWorld>(&mut self, bsp: &W, input: &MoveInput, frame_dt: f32) -> u32 {
        let dt = self.rate.dt();
        self.accumulator += frame_dt.min(0.25);
        let mut steps = 0;
        while self.accumulator >= dt && steps < MAX_STEPS_PER_FRAME {
            self.prev = self.curr;
            player_move(bsp, &self.vars, &mut self.curr, input, dt);
            self.accumulator -= dt;
            steps += 1;
        }
        if steps == MAX_STEPS_PER_FRAME {
            self.accumulator = 0.0;
        }
        steps
    }

    /// Eye position interpolated between the last two ticks.
    pub fn eye(&self) -> Vec3 {
        self.prev.origin.lerp(self.curr.origin, self.alpha())
            + Vec3::new(0.0, 0.0, self.curr.hull.eye_height())
    }

    pub fn origin(&self) -> Vec3 {
        self.prev.origin.lerp(self.curr.origin, self.alpha())
    }

    pub(super) fn alpha(&self) -> f32 {
        (self.accumulator / self.rate.dt()).clamp(0.0, 1.0)
    }
}

/// The seat of a view that knows only the eye it follows (the local walk, a replay): a
/// standing body of the plain frame under it.
pub(crate) fn seat_of_eye(eye: Vec3, yaw: f32, pitch: f32, lens: glam::Vec2) -> Seat {
    Seat {
        centre: eye - Vec3::Z * Hull::Player.eye_height(),
        head: eye,
        crown: crate::camera::crown(gm_core::vocab::ArchetypeFrame::Striker),
        yaw,
        pitch,
        follow: Follow::Shoulder,
        lens,
    }
}

/// Camera-to-muzzle re-aim (VOCABULARY.md 9): resolve the camera ray to the first world or
/// player hit, then aim at that point from the eyes. Returns `(yaw, pitch)` for the input.
pub(super) fn re_aim(
    world: &dyn CollisionWorld,
    bodies: &[Aabb],
    camera: Vec3,
    cam_yaw: f32,
    cam_pitch: f32,
    eye: Vec3,
) -> (f32, f32) {
    let dir = view_dir(cam_yaw, cam_pitch);
    let far = camera + dir * AIM_REACH;
    let tr = world.trace(Hull::Point, camera, far);
    let mut point = if tr.fraction < 1.0 { tr.end } else { far };
    let bt = sweep_boxes(Hull::Point, camera, point, bodies);
    if bt.fraction < 1.0 && !bt.start_solid {
        point = bt.end;
    }
    let to = point - eye;
    // A hit between the camera and the body: aim straight along the camera.
    let aim = if to.dot(dir) < 16.0 {
        dir
    } else {
        to.normalize_or_zero()
    };
    let yaw = aim.y.atan2(aim.x).to_degrees().rem_euclid(360.0);
    let pitch = (-aim.z).clamp(-1.0, 1.0).asin().to_degrees();
    (yaw, pitch)
}

/// The faces visible from any of `leaves`, each listed once.
pub(super) fn visible_from(bsp: &Bsp, leaves: &[usize]) -> Vec<u32> {
    let mut seen = vec![false; bsp.faces.len()];
    let mut out = Vec::new();
    for &leaf in leaves {
        for f in bsp.visible_faces(leaf) {
            if !seen[f as usize] {
                seen[f as usize] = true;
                out.push(f);
            }
        }
    }
    out
}

/// What a map says its air is (SOUND.md 3): the worldspawn's `gm_ambience`, when it has one.
pub(super) fn ambience_of(bsp: &Bsp) -> Option<&str> {
    bsp.entities
        .iter()
        .find(|e| e.classname() == "worldspawn")
        .and_then(|e| e.get("gm_ambience"))
}

/// A map's name as a zone may send it: letters, digits, `_` and `-`, at most 64. It is joined
/// to a directory natively and put into a URL in a browser.
pub(super) fn valid_map_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

/// What the script assumes of the weapons it holds (the v1 content's are close to it): a
/// bolt's speed and the wind-up before it leaves, a melee weapon's reach from the eye, and
/// how far the first active (an area around the caster for most builds) reaches.
pub(super) const SCRIPT_BOLT_SPEED: f32 = 1400.0;

pub(super) const SCRIPT_BOLT_WINDUP: f32 = 0.15;

pub(super) const SCRIPT_MELEE_REACH: f32 = 84.0;

pub(super) const SCRIPT_AREA_REACH: f32 = 150.0;

/// The script walks straight at its enemy, and a wall between them stops it there for
/// the run (the WebGL fight on a software GPU, 2026-10-16: no damage either way in 40 s).
/// Every `SCRIPT_STUCK_TICKS` the eye is compared with where it was: under
/// `SCRIPT_STUCK_MOVE` units on, the body side-steps for `SCRIPT_SIDESTEP_TICKS`, the
/// other way than last time, with a jump at the start, and slides along the wall.
pub(super) const SCRIPT_STUCK_TICKS: u32 = 32;

pub(super) const SCRIPT_STUCK_MOVE: f32 = 24.0;

pub(super) const SCRIPT_SIDESTEP_TICKS: u32 = 48;

/// The script's memory of its walk: where the eye was at the last check and the tick of
/// it, the tick a side-step lasts until, and which way it goes.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct ScriptStuck {
    checked: Option<(Vec3, u32)>,
    until: u32,
    side: f32,
}

/// `--script fight` (WEB.md 8): face the nearest enemy and walk at it; in reach strike and
/// use the first active (an area for most builds, which a guard does not turn away as it
/// does a swing); further off loose the ranged secondary where the enemy will be. With
/// nobody in sight, walk and turn. `target` is the enemy's position and velocity; a walk
/// that gets nowhere side-steps (`ScriptStuck`).
pub(super) fn fight_input(
    eye: Vec3,
    target: Option<(Vec3, Vec3)>,
    sim: &mut Sim,
    stuck: &mut ScriptStuck,
    tick: u32,
) -> SimInput {
    let mut input = SimInput {
        buttons: 0,
        yaw: sim.yaw,
        pitch: 0.0,
        forward: 1.0,
        side: 0.0,
        ability: 0,
        held: 0,
        target: 0,
        use_slot: 0,
    };
    match target {
        Some((at, velocity)) => {
            let distance = (at - eye).length().max(1.0);
            let melee = distance < SCRIPT_MELEE_REACH;
            // A bolt is aimed where the enemy will be when it arrives.
            let aim_at = if melee {
                at
            } else {
                at + velocity * (SCRIPT_BOLT_WINDUP + distance / SCRIPT_BOLT_SPEED)
            };
            let to = aim_at - eye;
            let reach = to.length().max(1.0);
            sim.yaw = to.y.atan2(to.x).to_degrees().rem_euclid(360.0);
            sim.pitch = (-to.z / reach).clamp(-1.0, 1.0).asin().to_degrees();
            input.yaw = sim.yaw;
            input.pitch = sim.pitch;
            // The sim takes a press, not a hold (`pressed = buttons & !buttons_prev`): a
            // button held every tick swung once, when the enemy came in reach, and the
            // blows after it came from the frames that flickered the reach (12 hits at
            // 60 fps, one at 30, none at 16; 2026-10-16). The buttons pulse, pressed on
            // the even ticks and released on the odd: a press during a swing is refused
            // and the next lands within two ticks of its end.
            let pressed = tick.is_multiple_of(2);
            if melee {
                if pressed {
                    input.buttons |= buttons::PRIMARY;
                }
                if distance < 48.0 {
                    input.forward = 0.0;
                }
            } else if distance < 900.0 && pressed {
                input.buttons |= buttons::SECONDARY;
            }
            // The first active as often as it comes back, the second now and then.
            if distance < SCRIPT_AREA_REACH && tick.is_multiple_of(32) {
                input.ability = if tick.is_multiple_of(256) { 2 } else { 1 };
            }
        }
        None => {
            sim.yaw = (sim.yaw + 0.6).rem_euclid(360.0);
            sim.pitch = 0.0;
            input.yaw = sim.yaw;
        }
    }
    if input.forward > 0.0 {
        if tick < stuck.until {
            input.side = stuck.side;
            if tick + SCRIPT_SIDESTEP_TICKS == stuck.until {
                input.buttons |= buttons::JUMP;
            }
        } else if let Some((was, then)) = stuck.checked {
            if tick.wrapping_sub(then) >= SCRIPT_STUCK_TICKS {
                if (eye - was).length() < SCRIPT_STUCK_MOVE {
                    stuck.side = if stuck.side > 0.0 { -1.0 } else { 1.0 };
                    stuck.until = tick + SCRIPT_SIDESTEP_TICKS;
                }
                stuck.checked = Some((eye, tick));
            }
        } else {
            stuck.checked = Some((eye, tick));
        }
    }
    input
}

/// The view `(yaw, pitch)` when the zone puts the own body down facing `placed`: the body's
/// way, level. The RPG mode's camera starts behind the body at its own starting tilt, or
/// stays at the tilt the player gave it (CLIENT.md 4.4).
pub(crate) fn first_look(mode: gm_core::vocab::Mode, placed: f32, pitch: f32) -> (f32, f32) {
    let pitch = match mode {
        gm_core::vocab::Mode::Rpg if pitch >= crate::rpg::PITCH_MIN => pitch,
        gm_core::vocab::Mode::Rpg => crate::rpg::PITCH_START,
        _ => 0.0,
    };
    (placed.rem_euclid(360.0), pitch)
}

/// The wedge and the times of an ability's swing, when its script begins with one: what
/// the effects draw (`fx::Swing`), from the numbers the zone resolves the hit with.
pub(crate) fn swing_of(ability: &gm_core::vocab::Ability, dt: f32) -> Option<crate::fx::Swing> {
    match ability.steps.first() {
        Some(gm_core::vocab::Step {
            verb: gm_core::vocab::Verb::MeleeArc(arc),
            at,
        }) => Some(crate::fx::Swing {
            reach: arc.reach,
            arc_deg: arc.arc_deg,
            windup: (at + arc.timing.windup) as f32 * dt,
            active: arc.timing.active as f32 * dt,
        }),
        _ => None,
    }
}

/// The colour of what deals a damage: its element's (the aspects' colours), or steel's
/// for a blow.
pub(crate) fn damage_ink(damage: &gm_core::vocab::DamagePacket) -> [f32; 4] {
    match damage.dtype.element() {
        Some(e) => {
            let c = crate::avatars::ASPECT_COLOURS[e as usize];
            [c[0], c[1], c[2], 1.0]
        }
        None => [0.92, 0.94, 1.0, 1.0],
    }
}

/// The other bodies as the RPG mode reads them (MODES.md 5): where they stand now, their
/// frame, and whether they are enemies (another team; in the wild, everyone).
pub(super) fn rpg_bodies_of(c: &ClientState, my_team: u8) -> Vec<crate::rpg::Body> {
    c.others_at(c.render_tick(0.0))
        .iter()
        .filter(|e| e.kind == EntityKind::Player && e.alive())
        .filter_map(|e| match e.spawn {
            SpawnInfo::Player { frame, team, .. } => Some(crate::rpg::Body {
                id: e.id,
                origin: e.pos,
                frame: crate::rpg::frame_of(frame),
                crouched: e.flags & gm_net::snapshot::flags::CROUCHED != 0,
                enemy: team != my_team || team == gm_core::sim::TEAM_WILD,
            }),
            _ => None,
        })
        .collect()
}

/// Whose side the bodies are on and which stand in a room that is shut: what the fight that
/// goes on by itself must know of them (MODES.md 5.7).
pub(super) fn rpg_sides_of(o: &Online) -> crate::rpg::Sides {
    let mut sides = crate::rpg::Sides::default();
    let Some(c) = &o.client else {
        return sides;
    };
    let rooms = &o.hud.order.shut;
    for e in c.others_at(c.render_tick(0.0)) {
        let SpawnInfo::Player { team, .. } = e.spawn else {
            continue;
        };
        if side_of(o, e.id, team) != BodySide::Foe {
            sides.others.push(e.id);
        }
        if rooms.iter().any(|room| room.edge.contains(e.pos)) {
            sides.shut.push(e.id);
        }
    }
    sides
}

/// The active slot (1-based) that is a dash with an untouchable window (MODES.md 4.4),
/// while it is ready: what Space plays in the action mode.
pub(crate) fn dodge_slot(
    kit: &gm_core::build::Kit,
    mover: &gm_core::sim::Mover,
    now: u32,
) -> Option<u8> {
    kit.actives.iter().enumerate().find_map(|(i, slot)| {
        let slot = (*slot)? as usize;
        let ab = kit.abilities.get(slot)?;
        let dash = matches!(
            ab.steps.first().map(|s| &s.verb),
            Some(gm_core::vocab::Verb::MoveSelf(ms))
                if matches!(ms.kind, gm_core::vocab::MoveKind::Dash { .. }) && ms.iframes > 0
        );
        (dash && gm_core::sim::tick_delta(now, mover.cooldowns[slot]) >= 0).then_some(i as u8 + 1)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::collide::BoxWorld;

    #[test]
    fn the_first_view_is_the_way_the_body_was_placed_whatever_the_view_was() {
        use gm_core::vocab::Mode;
        // The town's first spawns face 90, its map start 30; a wire yaw is under 360.
        assert_eq!(first_look(Mode::Action, 90.0, 12.0), (90.0, 0.0));
        assert_eq!(first_look(Mode::Fps, 90.0, -40.0), (90.0, 0.0));
        assert_eq!(first_look(Mode::Fps, 360.0, 0.0), (0.0, 0.0));
        // The orbit starts tilted, and keeps the tilt a player gave it.
        let start = crate::rpg::PITCH_START;
        assert_eq!(first_look(Mode::Rpg, 90.0, 0.0), (90.0, start));
        assert_eq!(first_look(Mode::Rpg, 90.0, 25.0), (90.0, 25.0));
    }

    #[test]
    fn re_aim_targets_the_point_under_the_crosshair() {
        let world = BoxWorld::floor();
        let eye = Vec3::new(0.0, 0.0, 46.0);
        let lens = crate::render::near_half(16.0 / 9.0);
        let cam = crate::camera::Rig::still(&world, &seat_of_eye(eye, 0.0, 0.0, lens)).eye;
        // A body 300 u ahead on the camera ray (the camera sits `SIDE` to the right,
        // which is -y at yaw 0): the ray hits it and the eye aims at the hit point, a few
        // degrees to the right of straight ahead.
        let body = Aabb::around(Vec3::new(300.0, -crate::camera::SIDE, 40.0), Hull::Player);
        let (yaw, pitch) = re_aim(&world, &[body], cam, 0.0, 0.0, eye);
        assert!(yaw > 350.0 && yaw < 359.0, "yaw {yaw}");
        assert!(pitch.abs() < 5.0, "pitch {pitch}");
        // With nothing to hit, the eye ray converges on the far point: nearly parallel.
        let (yaw, _) = re_aim(&world, &[], cam, 0.0, 0.0, eye);
        assert!(!(1.0..=359.0).contains(&yaw), "yaw {yaw}");
    }
}
