//! The RPG mode on the client (MODES.md 5): a target, a click on the ground that becomes
//! a walk on the nav grid, and target-actions that wait for the body to be in range. (Who
//! has switched it on has the target struck again and again: `fight.rs`.)
//! Everything here makes ordinary frames: the zone sees inputs, the prediction and the
//! ledger are untouched; only the aim at the target is the zone's.

use glam::{Mat4, Vec3};
use gm_core::build::{Kit, Sheet};
use gm_core::collide::Aabb;
use gm_core::geom::ray_capsule;
use gm_core::movement::yaw_vectors;
use gm_core::sim::{Mover, buttons, capsule_at, sees};
use gm_core::trace::{CollisionWorld, Hull};
use gm_core::vocab::ArchetypeFrame;
use gm_nav::{NavGrid, Navigator};

mod alone;
mod fight;
mod round;
use crate::teach::How;
use fight::Field;
pub use fight::{Sides, Word};

/// What the pointer is over in the RPG mode (MODES.md 5.5), which picks the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hover {
    /// The ground, or nothing: a click walks there.
    Ground,
    /// A body that is not the target: a click targets it.
    Body,
    /// The target: a click is the primary at it, a right tap the secondary. (Any enemy,
    /// where one click has it fought: `Rpg::keeps_on`.)
    Attack,
    /// A key waits for a click (`Rpg::cast`): a click casts it at the body or the ground
    /// under the pointer.
    Cast,
}

/// What a key asks for with a target (MODES.md 5.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Primary,
    Secondary,
    /// An active slot, 1-based.
    Active(u8),
}

/// A body the RPG client may target or walk around: as the frame draws it.
#[derive(Clone, Copy, Debug)]
pub struct Body {
    pub id: u32,
    /// The hull origin.
    pub origin: Vec3,
    pub frame: ArchetypeFrame,
    /// Crouched (MODES.md 3.5): its capsule is `CROUCH_DROP` shorter.
    pub crouched: bool,
    pub enemy: bool,
    pub unhurt: bool,
}

impl Body {
    pub fn capsule(&self) -> gm_core::geom::Capsule {
        capsule_at(self.origin, Hull::Player, self.frame, self.crouched)
    }

    pub fn centre(&self) -> Vec3 {
        self.capsule().center()
    }

    pub fn bounds(&self) -> Aabb {
        let hull = if self.crouched {
            Hull::Crouch
        } else {
            Hull::Player
        };
        Aabb::around(self.origin, hull)
    }

    pub fn seen_from(&self, world: &dyn CollisionWorld, eye: Vec3) -> bool {
        sees(world, eye, self.centre(), &self.bounds())
    }
}

pub fn enemies_in_sight(
    world: &dyn CollisionWorld,
    mover: &Mover,
    all: &[Body],
) -> Vec<(u32, f32)> {
    let (at, eye) = (mover.mv.origin, mover.eye());
    all.iter()
        .filter(|b| b.enemy && b.seen_from(world, eye))
        .map(|b| (b.id, (b.origin - at).length()))
        .collect()
}

/// The frame a wire index names (`gm_model::rig::frame_index` the other way).
pub fn frame_of(index: u8) -> ArchetypeFrame {
    match index {
        0 => ArchetypeFrame::Colossus,
        2 => ArchetypeFrame::Caster,
        3 => ArchetypeFrame::Infiltrator,
        _ => ArchetypeFrame::Striker,
    }
}

/// The camera's distance behind the body (MODES.md 5.5), and its bounds.
pub const DIST_DEFAULT: f32 = 240.0;
pub const DIST_MIN: f32 = 120.0;
pub const DIST_MAX: f32 = 400.0;
/// How far down the orbit may look, degrees, and where it starts: at 20 the way ahead shows
/// over the body, which hides it when the camera is level (START.md 8.3).
pub const PITCH_MIN: f32 = 5.0;
pub const PITCH_MAX: f32 = 80.0;
pub const PITCH_START: f32 = 20.0;
/// The line of the frame the body's feet stand on, from its middle (0) to its lower edge
/// (1), where no HUD was drawn yet (`hud_view::HudPlaces::feet`).
pub const FEET: f32 = 0.40;
/// Somebody picked and not struck for this long: the next click is told.
const TOLD_AFTER: f32 = 0.6;
/// How far a click reaches into the world.
const PICK_REACH: f32 = 4096.0;
/// Within this of the goal a walk is over.
const ARRIVE: f32 = 24.0;
/// A walker slower than this has something before it.
const STUCK_SPEED: f32 = 60.0;
/// A straight walk (on a land) whose body has stood this long short of its goal is given
/// up, as a map's walk is when no way leads on, seconds.
const STOOD_SECS: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub floor: Vec3,
}

impl Spot {
    fn under(world: &dyn CollisionWorld, at: Vec3) -> Spot {
        let down = world.trace(Hull::Point, at, at - Vec3::Z * 1024.0);
        Spot {
            floor: if down.start_solid { at } else { down.end },
        }
    }

    pub fn stand(self) -> Vec3 {
        self.floor - Vec3::Z * Hull::Player.mins().z
    }
}

#[derive(Default)]
pub struct Rpg {
    pub target: Option<u32>,
    /// Where a click on the ground sends the body.
    pub walk: Option<Vec3>,
    /// The action waiting for the body to be in range of its target.
    pub act: Option<(Act, u32)>,
    visit: Option<u32>,
    /// The player's switch (`Settings::keep_striking`, off to begin with): one click on an
    /// enemy has it fought until it is dead (MODES.md 5.7).
    pub keeps_on: bool,
    sides: Sides,
    /// The target is fought: the weapon's first move again and again.
    fight: bool,
    blow_asked: bool,
    /// The body the last bolt was let go at.
    shot: Option<u32>,
    /// An item's key and the guard's, pressed during a blow of the fight: done as it ends.
    pub item: Option<u8>,
    guard: bool,
    /// The nearest the walk after the target has come, and the tick of that.
    chase: Option<(f32, u32)>,
    /// The side the body goes round the target by for a clear line, and until when.
    lane: Option<(f32, u32)>,
    /// Whether anything was asked at the target since it was picked, and for how long
    /// nothing was, in seconds.
    was_asked: bool,
    picked_for: f32,
    /// Told once an order: that the purse is empty, that somebody is in the way.
    told_purse: bool,
    told_way: bool,
    /// A key pressed with no target (MODES.md 5.3): the cursor is the cast's, and the
    /// next click says where (the director, 2026-10-19: "it should attack where mouse
    /// clicks").
    pub cast: Option<Act>,
    /// A cast placed on the ground: pressed once the body is within its range of the
    /// point and free; until then the body walks there.
    pub placed: Option<(Act, Spot)>,
    /// The point a placed cast was pressed at: the aim is held toward it while the
    /// cast's script runs, so an aimed area lands there and a bolt flies at it.
    aim: Option<Vec3>,
    keys_alone: bool,
    pressed: Option<Act>,
    when_free: Option<Act>,
    pub own_side: Vec<(u32, f32)>,
    /// The bodies Tab has been through since it last came round.
    cycled: Vec<u32>,
    nav: Option<NavGrid>,
    navigator: Navigator,
    /// The body stands on a land (WORLD.md 7): no grid is flooded from where it stands
    /// (it would be the whole land's), and a walk goes straight at its goal.
    pub on_land: bool,
    round: Option<(f32, u32)>,
    hung: Option<round::Hung>,
    /// On a straight walk: the goal and the tick from which the body has stood short of it.
    stood: Option<(Vec3, u32)>,
    pub dist: f32,
}

/// What a frame's input is made of in the RPG mode.
#[derive(Clone, Copy, Debug, Default)]
pub struct RpgFrame {
    pub forward: f32,
    pub side: f32,
    pub buttons: u16,
    pub ability: u8,
    pub target: u32,
    /// The item cell to use on this tick (`Input::use_slot`), 0 for none.
    pub use_slot: u8,
    /// The guard's key is not heard yet: a blow runs, and the guard comes up as it ends.
    pub guard_waits: bool,
    /// What the player is told of an order (MODES.md 5.3).
    pub word: Option<Word>,
    pub visits: Option<u32>,
    pub look: Option<(f32, f32)>,
}

/// What the hands hold beside the orders.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    /// The walking keys (or the stick), about the camera.
    pub axes: (f32, f32),
    /// The guard's key.
    pub guard: bool,
    pub camera: f32,
    pub faces: f32,
}

impl Rpg {
    pub fn new() -> Rpg {
        Rpg {
            dist: DIST_DEFAULT,
            ..Rpg::default()
        }
    }

    /// Another map: its grid is built again at the next click, and nobody of the last one
    /// is here.
    pub fn forget_map(&mut self) {
        self.nav = None;
        self.halt();
        self.target = None;
    }

    /// What is solid on this map changed (a door opened): the ways are worked out again at
    /// the next step of a walk.
    pub fn forget_ways(&mut self) {
        self.nav = None;
        self.navigator.clear();
    }

    pub fn clear_target(&mut self) {
        self.target = None;
        self.stand();
        (self.told_purse, self.told_way) = (false, false);
        (self.was_asked, self.picked_for) = (false, 0.0);
    }

    /// The target was picked and nothing asked at it for a moment: who picked it is told that
    /// the next click is the blow (MODES.md 5.5). Whoever goes on clicking is not.
    pub fn waits_for_a_click(&mut self, dt: f32) -> bool {
        self.picked_for += dt;
        self.target.is_some() && !self.was_asked && self.picked_for >= TOLD_AFTER
    }

    /// Escape (MODES.md 5.2): a waiting cast is let go first, then the target. Whether
    /// either was.
    pub fn escape(&mut self) -> bool {
        if self.cast.take().is_some() {
            return true;
        }
        if self.target.is_some() {
            self.clear_target();
            return true;
        }
        false
    }

    /// Movement keys: the walk, the fight and the waiting actions end, the target stays
    /// (and the aim of a cast already pressed: its script runs on).
    pub fn moved_by_hand(&mut self) {
        self.stand();
        self.walk = None;
        self.placed = None;
        self.navigator.clear();
    }

    /// Where the frame aims while a cast is placed on the ground (MODES.md 5.3): the
    /// yaw and pitch from `eye` to the point, while the cast waits or its script runs.
    pub fn aim_from(&self, eye: Vec3) -> Option<(f32, f32)> {
        let at = self.placed.map(|(_, spot)| spot.stand()).or(self.aim)?;
        let d = at - eye;
        let flat = d.truncate().length();
        Some((d.y.atan2(d.x).to_degrees(), (-d.z).atan2(flat).to_degrees()))
    }

    /// The ray from the camera through a pixel, from the last frame's view-projection. It
    /// begins at the end of the depth's range that is nearer the eye: a map's depth is 0
    /// there, a land's is 1 (its range runs the other way: WORLD.md 8), and a land's ray
    /// taken from 0 began on the far plane and looked back at the eye.
    pub fn ray(vp: Mat4, size: (f32, f32), cursor: (f32, f32)) -> Option<(Vec3, Vec3)> {
        let inv = vp.inverse();
        let x = cursor.0 / size.0.max(1.0) * 2.0 - 1.0;
        let y = 1.0 - cursor.1 / size.1.max(1.0) * 2.0;
        let zero = inv * glam::Vec4::new(x, y, 0.0, 1.0);
        let one = inv * glam::Vec4::new(x, y, 1.0, 1.0);
        if zero.w.abs() < 1e-6 || one.w.abs() < 1e-6 {
            return None;
        }
        let (zero, one) = (zero.truncate() / zero.w, one.truncate() / one.w);
        let eye = crate::render::eye_of(vp);
        let (near, far) = if one.distance_squared(eye) < zero.distance_squared(eye) {
            (one, zero)
        } else {
            (zero, one)
        };
        Some((near, (far - near).normalize_or_zero()))
    }

    /// The body under the pointer: the nearest capsule the ray meets before a wall.
    pub fn pick(
        world: &dyn CollisionWorld,
        from: Vec3,
        dir: Vec3,
        bodies: &[Body],
    ) -> Option<Body> {
        let wall = world.trace(Hull::Point, from, from + dir * PICK_REACH);
        let reach = PICK_REACH * wall.fraction;
        let mut best: Option<(f32, Body)> = None;
        for b in bodies {
            let cap = b.capsule();
            if let Some(t) = ray_capsule(from, dir, reach, &cap)
                && best.is_none_or(|(bt, _)| t < bt)
            {
                best = Some((t, *b));
            }
        }
        best.map(|(_, b)| b)
    }

    /// The enemy a finger is for that landed beside one (MODES.md 5.6): the nearest on
    /// the glass whose body, or whose name over it, is within `REACH` dots of `at` and in
    /// sight. A body across the Yard is ten dots wide on a phone and a finger is forty:
    /// without this a tap at it was a walk to the ground behind it.
    pub fn near(
        world: &dyn CollisionWorld,
        (vp, size, dot): (Mat4, (f32, f32), f32),
        at: (f32, f32),
        bodies: &[Body],
    ) -> Option<Body> {
        // (A name's plate stands over the head: 24 dots high with its gap, some 80 wide.)
        const REACH: f32 = 16.0;
        const NAME: (f32, f32) = (40.0, 24.0);
        let (from, _) = Rpg::ray(vp, size, at)?;
        let on_glass = |p: Vec3| {
            let clip = vp * p.extend(1.0);
            (clip.w > 1.0).then(|| {
                let (x, y) = (clip.x / clip.w, clip.y / clip.w);
                ((x + 1.0) * 0.5 * size.0, (1.0 - y) * 0.5 * size.1)
            })
        };
        // (By a name, how far, whose: a body under the finger goes before a name, which may
        // be one nobody drew; a dummy's reached over the Sparring Master behind it.)
        let mut best: Option<(bool, f32, Body)> = None;
        for b in bodies.iter().filter(|b| b.enemy) {
            let cap = b.capsule();
            let up = Vec3::Z * cap.radius;
            let ends = (
                on_glass(cap.a.max(cap.b) + up),
                on_glass(cap.a.min(cap.b) - up),
            );
            let (Some(head), Some(feet)) = ends else {
                continue;
            };
            let across = |x: f32, half: f32| ((at.0 - x).abs() - half).max(0.0);
            let along = |top: f32, foot: f32| (top - at.1).max(at.1 - foot).max(0.0);
            let body = across((head.0 + feet.0) * 0.5, 0.0).hypot(along(head.1, feet.1));
            let name = across(head.0, NAME.0 * dot).hypot(along(head.1 - NAME.1 * dot, head.1));
            let named = body > REACH * dot;
            let far = if named { name } else { body };
            if far > REACH * dot || best.is_some_and(|(n, d, _)| (n, d) <= (named, far)) {
                continue;
            }
            if world.trace(Hull::Point, from, cap.center()).fraction >= 1.0 {
                best = Some((named, far, *b));
            }
        }
        best.map(|(.., b)| b)
    }

    /// What the pointer would do where it is (MODES.md 5.5): the cursor says so.
    pub fn hover(&self, under: Option<&Body>) -> Hover {
        if self.waits().is_some() {
            return Hover::Cast;
        }
        match under {
            Some(b) if b.unhurt => Hover::Body,
            Some(b) if self.target == Some(b.id) || (self.keeps_on && self.sides.foe(b)) => {
                Hover::Attack
            }
            Some(_) => Hover::Body,
            None => Hover::Ground,
        }
    }

    /// A left click (MODES.md 5.2, 5.5): on a body not yet the target, it is targeted;
    /// on the target, the primary at it (Tales of Pirates, Ether Saga: the first click
    /// picks, the next attacks; the director, 2026-10-08); on the ground, a walk there.
    /// With a cast waiting (MODES.md 5.3), the click is where it goes: a body is targeted
    /// and the cast asked at it, the ground has it placed there. `on` is the body the press
    /// is on (`pick`; a finger's is not always the ray's: `near`). With `keeps_on` the first
    /// click on somebody to fight has it fought.
    pub fn press_on(
        &mut self,
        world: &dyn CollisionWorld,
        from: Vec3,
        dir: Vec3,
        on: Option<&Body>,
    ) {
        let cast = self.cast.take();
        if let Some(b) = on {
            let picked = self.target == Some(b.id);
            if !picked {
                self.clear_target();
                self.target = Some(b.id);
            }
            if b.unhurt && picked && cast.is_none() {
                self.stand();
                self.walk = None;
                self.placed = None;
                self.visit = Some(b.id);
                return;
            }
            let strikes = match self.keeps_on {
                true => self.sides.foe(b),
                false => picked && cast.is_none(),
            };
            if strikes {
                self.ask(Act::Primary);
            }
            if let Some(act) = cast {
                self.ask(act);
            }
            return;
        }
        if let Some(spot) = Self::ground(world, from, dir) {
            match cast {
                Some(act) => self.placed = Some((act, spot)),
                None => self.walk = Some(spot.stand()),
            }
            self.stand();
            self.navigator.clear();
        }
    }

    /// Where a ray meets the world: just short of the surface, then down to the floor under
    /// it.
    fn ground(world: &dyn CollisionWorld, from: Vec3, dir: Vec3) -> Option<Spot> {
        let wall = world.trace(Hull::Point, from, from + dir * PICK_REACH);
        if wall.fraction >= 1.0 {
            return None;
        }
        let at = from + dir * (PICK_REACH * wall.fraction - 4.0).max(0.0);
        Some(Spot::under(world, at))
    }

    /// Tab (MODES.md 5.2): the nearest enemy in sight not yet cycled; when every one has
    /// been, the round starts again. A fight goes on with the next.
    pub fn cycle(&mut self, candidates: &[(u32, f32)]) {
        let mut sorted: Vec<(u32, f32)> = candidates.to_vec();
        sorted.sort_by(|a, b| a.1.total_cmp(&b.1));
        let next = sorted
            .iter()
            .find(|(id, _)| !self.cycled.contains(id) && Some(*id) != self.target)
            .or_else(|| {
                self.cycled.clear();
                sorted.iter().find(|(id, _)| Some(*id) != self.target)
            })
            .map(|(id, _)| *id);
        if let Some(id) = next {
            self.cycled.push(id);
            let fights = self.fight;
            self.clear_target();
            self.target = Some(id);
            self.fight = fights;
        }
    }

    /// A key with a target (MODES.md 5.3): the action waits for the range and is pressed
    /// once; another press is another action. Nothing repeats by itself: the pace of a
    /// fight is the player's (the director, 2026-10-08), unless he has switched it on
    /// (`keeps_on`): then the primary is the order to fight.
    pub fn ask(&mut self, act: Act) {
        let Some(t) = self.target else { return };
        self.cast = None;
        self.was_asked = true;
        self.visit = None;
        if act == Act::Primary && self.keeps_on {
            self.begin_fight();
            self.blow_asked = true;
        } else {
            self.act = Some((act, t));
        }
        self.walk = None;
        self.placed = None;
    }

    /// A key with no target (MODES.md 5.3): the cast waits for a click to say where.
    pub fn wait_for_click(&mut self, act: Act) {
        self.cast = Some(act);
    }

    /// The cast that waits for its click, for whoever shows it. (Not one pressed since the last
    /// tick: whether it waits at all is told by its row, and that is read in the tick. For one
    /// frame the bar asked for a click that nothing waited for.)
    pub fn waits(&self) -> Option<Act> {
        self.cast.filter(|_| self.pressed.is_none())
    }

    /// The kit's slot an action names.
    pub fn slot_of(kit: &Kit, act: Act) -> Option<u8> {
        match act {
            Act::Primary => kit.primary,
            Act::Secondary => kit.secondary,
            Act::Active(n) => kit.actives.get(n as usize - 1).copied().flatten(),
        }
    }

    /// The press an action is: a button, or the active's number.
    fn press(out: &mut RpgFrame, act: Act) {
        match act {
            Act::Primary => out.buttons |= buttons::PRIMARY,
            Act::Secondary => out.buttons |= buttons::SECONDARY,
            Act::Active(n) => out.ability = n,
        }
    }

    /// The target as the frame last saw it is gone (dead, left, out of sight too long).
    pub fn lost(&mut self, present: impl Fn(u32) -> bool) {
        if let Some(t) = self.target
            && !present(t)
        {
            self.clear_target();
        }
    }

    /// The input of one tick (MODES.md 5.3): WASD as pressed, and with it an action asked at a
    /// target within reach; else the action waiting for its range, a cast placed on the ground,
    /// the walk to where a click was. `yaw` is the frame's; `tick` the last one the mover ran.
    #[allow(clippy::too_many_arguments)]
    pub fn frame(
        &mut self,
        world: &dyn CollisionWorld,
        sheet: &Sheet,
        mover: &Mover,
        bodies: &[Body],
        hands: Hands,
        yaw: f32,
        tick: u32,
        hz: u32,
    ) -> RpgFrame {
        let sides = self.sides.clone();
        let f = Field {
            sides: &sides,
            world,
            sheet,
            mover,
            bodies,
            tick,
            hz,
        };
        self.hear(&f, hands);
        let mut out = RpgFrame {
            target: self.target.unwrap_or(0),
            ..RpgFrame::default()
        };
        if self.at_once(&f, hands, &mut out) {
            return out;
        }
        let blow = std::mem::take(&mut self.blow_asked).then_some(Act::Primary);
        if hands.walks() {
            let asked = self.act.or(blow.zip(self.target));
            self.moved_by_hand();
            self.act = asked;
            let reaches = self.asked(&f, &mut out) == Some(None);
            if !reaches || mover.script.is_none() {
                self.act = None;
            }
            if mover.script.is_none() {
                self.aim = None;
            }
            (out.forward, out.side) = hands.axes_about(yaw);
            return out;
        }
        let free = self.hands_free(&f, hands.guard, &mut out);
        let ordered = if self.visit.is_some() {
            self.visiting(&f, &mut out)
        } else if self.fight {
            self.at_target(&f, free, &mut out)
        } else {
            self.asked(&f, &mut out)
        };
        // A cast placed on the ground (MODES.md 5.3), whose aim stands while its script runs.
        let (goal, pressed) = match self.at_the_place(&f, &mut out) {
            Some(cast) => cast,
            None => (ordered.unwrap_or(self.walk), false),
        };
        if !pressed && mover.script.is_none() {
            self.aim = None;
        }
        if let Some(goal) = goal {
            self.walk_to(&f, goal, yaw, &mut out);
        }
        out
    }

    fn visiting(&mut self, f: &Field, out: &mut RpgFrame) -> Option<Option<Vec3>> {
        let who = self.visit?;
        let Some(b) = f.bodies.iter().find(|b| b.id == who) else {
            self.visit = None;
            return None;
        };
        if (b.origin - f.mover.mv.origin).length() > gm_net::control::NPC_REACH * 0.95 {
            return Some(Some(b.origin));
        }
        self.visit = None;
        out.visits = Some(who);
        Some(None)
    }

    /// The action waiting for its range (MODES.md 5.3): pressed once the target is within
    /// it and in sight, else the body walks toward the target. Where to walk; the outer
    /// `None` without one.
    fn asked(&mut self, f: &Field, out: &mut RpgFrame) -> Option<Option<Vec3>> {
        let (act, target) = self.act?;
        let slot = Self::slot_of(&f.sheet.kit, act);
        let body = f.bodies.iter().find(|b| b.id == target);
        let (Some(slot), Some(b)) = (slot, body) else {
            self.act = None;
            return None;
        };
        let ab = &f.sheet.kit.abilities[slot as usize];
        if fight::harms(ab) && b.unhurt {
            self.act = None;
            out.word = Some(Word::NoFoe(target));
            return None;
        }
        if !f.reaches(b, ab) {
            return Some(Some(b.origin));
        }
        if f.ready(slot) {
            // (With too little in the purse the press begins nothing: that is said.)
            out.word = f.purse(act, slot, false);
            Self::press(out, act);
            self.act = None;
            self.shot = (out.word.is_none() && ab.shoots()).then_some(target);
        }
        Some(None)
    }

    /// A cast placed on the ground (MODES.md 5.3): within its range of the point it is
    /// pressed, aimed there; else the body walks to the point. Where to walk, and whether it
    /// was pressed; `None` without one.
    fn at_the_place(&mut self, f: &Field, out: &mut RpgFrame) -> Option<(Option<Vec3>, bool)> {
        let (act, spot) = self.placed?;
        let Some(slot) = Self::slot_of(&f.sheet.kit, act) else {
            self.placed = None;
            return None;
        };
        let ab = &f.sheet.kit.abilities[slot as usize];
        let range = f.range_of(ab);
        let eye = f.mover.eye();
        let (at, far) = if matches!(How::of(ab), How::Place | How::Side) {
            (spot.floor, (spot.floor - eye).length())
        } else {
            (spot.stand(), (spot.floor - eye).truncate().length())
        };
        // (What carries the body is the way there: it goes at once, however far the click.)
        if far > range * 0.95 && !alone::carries(ab) {
            return Some((Some(spot.stand()), false));
        }
        if !f.ready(slot) {
            return Some((None, false));
        }
        out.word = f.purse(act, slot, false);
        Self::press(out, act);
        // (At the point and at nobody: an aimed area that names a target is laid under it.)
        out.target = 0;
        self.aim = Some(at);
        self.placed = None;
        out.look = self.aim_from(eye);
        Some((None, true))
    }

    /// The axes that take the body toward `goal` along the nav grid. Where no path leads
    /// there, the order it was for is let go, and the player is told of an action.
    fn walk_to(&mut self, f: &Field, goal: Vec3, yaw: f32, out: &mut RpgFrame) {
        let (pos, tick) = (f.mover.mv.origin, f.tick);
        let straight = self.on_land;
        let steer = if straight {
            // Until the land's navigation serves this walk, a body that stands short of its
            // goal for a second (a wall before it) gives the walk up, as a map's walk is
            // given up where no way leads on (review RV1, finding 4).
            let stands = f.mover.mv.ground_speed() < STUCK_SPEED;
            self.stood = match self.stood {
                Some((g, since)) if stands && g == goal => Some((g, since)),
                _ if stands => Some((goal, tick)),
                _ => None,
            };
            let stood = self.stood.is_some_and(|(_, since)| {
                tick.wrapping_sub(since) as f32 >= STOOD_SECS * f.hz as f32
            });
            let arrived = (goal - pos).truncate().length() <= ARRIVE;
            gm_nav::Steer {
                toward: goal,
                arrived,
                blocked: stood && !arrived,
            }
        } else {
            let nav = self
                .nav
                .get_or_insert_with(|| NavGrid::build(f.world, &[pos]));
            self.navigator
                .steer(nav, f.world, pos, goal, ARRIVE, tick, f.hz)
        };
        if steer.arrived || steer.blocked {
            if self.walk == Some(goal) {
                self.walk = None;
            }
            if steer.blocked {
                let act = self.act.map(|(act, _)| act);
                let act = act.or(self.fight.then_some(Act::Primary));
                let placed = self.placed.take().map(|(act, _)| act);
                self.stand();
                out.word = act.or(placed).map(Word::NoWay).or(out.word);
            }
            return;
        }
        if self.hangs(f, goal) {
            out.word = Some(self.gives_up());
            return;
        }
        let wish = self.way_round(f, goal, steer.toward);
        let (fwd, right) = yaw_vectors(yaw);
        // (Stuck is who stands: the navigator says so too of a body that follows a target
        // which walks as fast, and it stepped aside every second.)
        let stands = f.mover.mv.ground_speed() < STUCK_SPEED;
        let side_step = if stands {
            self.navigator.sidestep(tick)
        } else {
            0.0
        };
        let wish = (wish - wish.perp() * side_step).normalize_or_zero();
        out.forward = wish.dot(fwd.truncate()).clamp(-1.0, 1.0);
        out.side = wish.dot(right.truncate()).clamp(-1.0, 1.0);
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod alone_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod fight_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod place_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod reach_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod round_tests;
#[cfg(all(test, not(target_arch = "wasm32")))]
mod run_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use gm_core::collide::BoxWorld;

    impl Rpg {
        /// A mouse's click: on the body the ray meets.
        fn click(&mut self, world: &dyn CollisionWorld, from: Vec3, dir: Vec3, bodies: &[Body]) {
            let on = Rpg::pick(world, from, dir, bodies);
            self.press_on(world, from, dir, on.as_ref());
        }
    }

    fn dummy(id: u32, x: f32, y: f32) -> Body {
        Body {
            id,
            origin: Vec3::new(x, y, 0.0),
            frame: ArchetypeFrame::Striker,
            crouched: false,
            enemy: true,
            unhurt: false,
        }
    }

    #[test]
    fn tab_finds_an_enemy_in_every_direction_and_none_behind_a_wall_or_a_body() {
        let pack = gm_core::sim::test_content::pack(gm_core::tick::TickRate::COMBAT);
        let sheet = Sheet::new(pack.build("blade").unwrap().clone(), &pack, 0);
        let mover = Mover::spawn(Vec3::ZERO, 0.0, &sheet);
        let found = |walls: Vec<Aabb>, all: &[Body]| {
            let world = BoxWorld { solids: walls };
            let mut rpg = Rpg::default();
            rpg.cycle(&enemies_in_sight(&world, &mover, all));
            rpg.target
        };
        for deg in 0..360 {
            let way = (deg as f32).to_radians();
            let (x, y) = (way.cos(), way.sin());
            for far in [33.0 / x.abs().max(y.abs()), 60.0, 600.0, 1500.0] {
                let foe = dummy(7, x * far, y * far);
                let friend = Body {
                    enemy: false,
                    ..dummy(8, -40.0 * x, -40.0 * y)
                };
                let farther = dummy(9, x * far * -1.5, y * far * -1.5);
                let all = [farther, friend, foe];
                assert_eq!(found(vec![], &all), Some(7), "{deg}, {far} off");
                assert_eq!(
                    found(vec![foe.bounds()], &all),
                    Some(7),
                    "{deg}, {far} off, in a world that holds him"
                );
                if far < 600.0 {
                    continue;
                }
                let mid = Vec3::new(x, y, 0.0) * far * 0.5;
                let wall = Aabb::new(mid - Vec3::splat(40.0), mid + Vec3::splat(40.0));
                assert_eq!(found(vec![wall], &all), Some(9), "{deg}, {far} off");
                let other = Aabb::around(mid, Hull::Player);
                assert_eq!(found(vec![foe.bounds(), other], &all), Some(9), "{deg}");
            }
        }
    }

    /// MODES.md 5.6: a tap beside an enemy, or on its name, is at it; one well clear of it
    /// is the ground's; a friend is no reason not to walk; and a wall is a wall.
    #[test]
    fn a_finger_beside_an_enemy_is_at_it() {
        let world = BoxWorld::floor();
        let size = (2340.0, 1080.0);
        let (eye, dot) = (Vec3::new(0.0, 0.0, 200.0), 3.0);
        let mut far = dummy(7, 900.0, 0.0);
        let vp = glam::camera::rh::proj::directx::perspective(1.0, size.0 / size.1, 4.0, 8192.0)
            * glam::camera::rh::view::look_at_mat4(eye, far.centre(), Vec3::Z);
        let near =
            |at, bodies: &[Body]| Rpg::near(&world, (vp, size, dot), at, bodies).map(|b| b.id);
        // The body is in the middle of the frame.
        let mid = (size.0 * 0.5, size.1 * 0.5);
        assert_eq!(near(mid, &[far]), Some(7));
        assert_eq!(near((mid.0 + 40.0, mid.1), &[far]), Some(7), "beside it");
        assert_eq!(
            near((mid.0 + 90.0, mid.1 + 90.0), &[far]),
            None,
            "clear of it"
        );
        // Over its head stands its name, forty dots to either side.
        let head = (0..400)
            .map(|up| mid.1 - up as f32)
            .find(|y| near((mid.0 + 150.0, *y), &[far]).is_some());
        assert!(head.is_some(), "a tap on the end of its name is at it");
        // A nearer one to the side, whose name's room reaches over the first (drawn or not):
        // the body beside the finger is meant, not the name over it.
        let (close, at) = (dummy(8, 700.0, 60.0), (mid.0 + 20.0, mid.1));
        assert_eq!(near(at, &[close]), Some(8), "alone, its name is enough");
        for both in [[far, close], [close, far]] {
            assert_eq!(near(at, &both), Some(7), "a body goes before a name");
        }
        far.enemy = false;
        assert_eq!(near(mid, &[far]), None);
    }

    #[test]
    fn the_first_click_targets_and_the_next_attacks() {
        let world = BoxWorld::floor();
        let bodies = [dummy(7, 200.0, 0.0), dummy(8, 300.0, 200.0)];
        let from = Vec3::new(0.0, 0.0, 40.0);
        let at = |b: &Body| (b.centre() - from).normalize();
        let mut rpg = Rpg::new();
        let picked = Rpg::pick(&world, from, at(&bodies[0]), &bodies);
        assert_eq!(picked.map(|b| b.id), Some(7));
        assert_eq!(rpg.hover(Some(&bodies[0])), Hover::Body);
        rpg.click(&world, from, at(&bodies[0]), &bodies);
        assert_eq!(rpg.target, Some(7));
        assert_eq!(rpg.act, None, "the first click only picks");
        assert_eq!(rpg.hover(Some(&bodies[0])), Hover::Attack);
        assert_eq!(rpg.hover(Some(&bodies[1])), Hover::Body);
        assert_eq!(rpg.hover(None), Hover::Ground);
        rpg.click(&world, from, at(&bodies[0]), &bodies);
        assert_eq!(
            rpg.act,
            Some((Act::Primary, 7)),
            "the next is the primary at it"
        );
        // Another body: a new target, the waiting action let go.
        rpg.click(&world, from, at(&bodies[1]), &bodies);
        assert_eq!(rpg.target, Some(8));
        assert_eq!(rpg.act, None);
        // The ground: a walk, the target kept.
        rpg.click(&world, from, Vec3::new(0.6, 0.0, -0.8).normalize(), &bodies);
        assert!(rpg.walk.is_some());
        assert_eq!(rpg.target, Some(8));
    }

    /// A key with no target waits for a click (MODES.md 5.3): on the ground the cast is
    /// placed there, pressed once the body is within range, aimed at the point while its
    /// script runs; on a body, the body is targeted and the cast asked at it.
    #[test]
    fn a_cast_without_a_target_goes_where_the_click_is() {
        use gm_core::build::{Build, Sheet, Worn};
        use gm_core::sim::test_content;
        use gm_core::tick::TickRate;
        let rate = TickRate::COMBAT;
        let pack = test_content::pack(rate);
        let build: Build = pack.build("shaman").unwrap().clone();
        let sheet = Sheet::wearing(build, Worn::NONE, &pack, 1);
        let kit = &sheet.kit;
        let hands = Hands::default();
        // The aimed area among the kit's actives (the briar: Aim 500), as the key's number.
        let n = (1..=4u8)
            .find(|&n| {
                kit.actives[n as usize - 1]
                    .is_some_and(|s| kit.abilities[s as usize].range == 500.0)
            })
            .expect("an aimed active of range 500");
        let other = if n == 1 { 2 } else { 1 };
        let world = BoxWorld::floor();
        let bodies = [dummy(7, 900.0, 0.0)];
        let mover = Mover::new(Vec3::new(0.0, 0.0, 28.0), 0.0);
        let mut rpg = Rpg::new();
        rpg.wait_for_click(Act::Active(n));
        assert_eq!(rpg.hover(None), Hover::Cast);
        assert_eq!(rpg.hover(Some(&bodies[0])), Hover::Cast);
        // Escape lets the cast go.
        assert!(rpg.escape());
        assert_eq!(rpg.hover(None), Hover::Ground);
        // A click on the ground far off: the cast is placed, and the body walks toward it.
        rpg.wait_for_click(Act::Active(n));
        let from = Vec3::new(0.0, 0.0, 200.0);
        let far = Vec3::new(700.0, 0.0, 0.0);
        rpg.click(&world, from, (far - from).normalize(), &bodies);
        assert_eq!(rpg.cast, None);
        let (act, at) = rpg.placed.expect("placed on the ground");
        assert_eq!(act, Act::Active(n));
        assert!((at.floor.x - 700.0).abs() < 8.0, "{at:?}");
        let f = rpg.frame(&world, &sheet, &mover, &bodies, hands, 0.0, 1, rate.hz());
        assert_eq!(f.ability, 0, "out of range: not pressed yet");
        assert!(f.forward > 0.5, "walks toward the point: {f:?}");
        assert!(
            rpg.aim_from(mover.eye()).is_some(),
            "aimed at the point meanwhile"
        );
        // Within range: pressed, aimed at the point, held while the script would run.
        let near = Vec3::new(300.0, 0.0, 0.0);
        rpg.wait_for_click(Act::Active(n));
        rpg.click(&world, from, (near - from).normalize(), &bodies);
        let f = rpg.frame(&world, &sheet, &mover, &bodies, hands, 0.0, 1, rate.hz());
        assert_eq!(f.ability, n, "pressed");
        assert_eq!(rpg.placed, None);
        let (yaw, pitch) = rpg.aim_from(mover.eye()).expect("the aim is held");
        assert!(yaw.abs() < 1.0, "toward +x: {yaw}");
        assert!(pitch > 0.0, "down at the ground: {pitch}");
        // No script started (the mover is bare): the aim is let go on the next tick.
        rpg.frame(&world, &sheet, &mover, &bodies, hands, 0.0, 2, rate.hz());
        assert_eq!(rpg.aim_from(mover.eye()), None);
        // A click on a body with the cast waiting: targeted, and the cast asked at it.
        rpg.wait_for_click(Act::Active(other));
        rpg.click(
            &world,
            from,
            (bodies[0].centre() - from).normalize(),
            &bodies,
        );
        assert_eq!(rpg.target, Some(7));
        assert_eq!(rpg.act, Some((Act::Active(other), 7)));
        assert_eq!(rpg.cast, None);
    }

    #[test]
    fn the_click_a_waiting_cast_orders_is_where_it_goes_and_what_it_hits() {
        use crate::teach::{Click, How};
        use gm_core::build::{Sheet, Worn};
        use gm_core::sim::test_content;
        use gm_core::tick::TickRate;
        use gm_core::vocab::{Origin, Shape, Verb};
        let rate = TickRate::COMBAT;
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let content = gm_content::load_dir(std::path::Path::new(dir), rate).expect("the content");
        let bare = test_content::pack(rate);
        let build = bare.build("shaman").unwrap().clone();
        let mut sheet = Sheet::wearing(build, Worn::NONE, &bare, 1);
        let slot = Rpg::slot_of(&sheet.kit, Act::Active(1)).expect("an active") as usize;
        let world = BoxWorld::floor();
        let foe = dummy(7, 2000.0, 0.0);
        let from = Vec3::new(1800.0, 0.0, 300.0);
        let mut rpg = Rpg::new();
        for def in &content.abilities {
            let key = &def.key;
            sheet.kit.abilities[slot] = def.ability.clone();
            let click = How::of(&def.ability).click();
            rpg.halt();
            rpg.clear_target();
            rpg.wait_for_click(Act::Active(1));
            let (to, on) = match click {
                Click::Ground => (Vec3::new(2000.0, 0.0, 0.0), None),
                Click::Enemy | Click::Friend => (foe.centre(), Some(&foe)),
            };
            rpg.press_on(&world, from, (to - from).normalize(), on);
            let spot = rpg.placed.map_or(foe.origin, |(_, spot)| spot.stand());
            // (A charge from as far as it carries; a dash or a leap from anywhere.)
            let carried = alone::carries(&def.ability);
            let reach = match key.as_str() {
                "charge" => 280.0,
                _ if def.ability.range > 0.0 => def.ability.range,
                _ => 64.0,
            };
            let start = Vec3::new(spot.x - reach - 20.0, 0.0, 28.0);
            let mut mover = Mover::new(start, 0.0);
            let mut tick = 0;
            let pressed = loop {
                let hands = Hands::default();
                let f = rpg.frame(&world, &sheet, &mover, &[foe], hands, 0.0, tick, rate.hz());
                if f.ability != 0 {
                    break f;
                }
                assert!(mover.mv.origin.x < 2000.0, "{key}: never pressed");
                mover.mv.origin.x += 4.0;
                tick += 1;
            };
            let away = (spot - mover.mv.origin).truncate().length();
            assert!(
                carried || tick > 0 && away <= reach * if key == "charge" { 1.0 } else { 0.95 },
                "{key}: pressed {away} away"
            );
            assert_eq!(pressed.target, on.map_or(0, |b| b.id), "{key}");
            if click != Click::Ground {
                continue;
            }
            assert!(rpg.aim_from(mover.eye()).is_some(), "{key}: aimed there");
            for step in &def.ability.steps {
                let hits = match &step.verb {
                    Verb::AreaEffect(area) if area.harmful() => {
                        let wide = match area.shape {
                            Shape::Sphere { radius } | Shape::Cylinder { radius, .. } => radius,
                            Shape::Cone { length, .. } => length,
                            Shape::Box { half_extents } => half_extents[0],
                        };
                        let there = match area.origin {
                            Origin::Aim { range } => range - away,
                            _ => wide - away,
                        };
                        wide > 0.0 && there >= 0.0
                    }
                    Verb::MeleeArc(arc) => arc.arc_deg >= 360.0,
                    _ => true,
                };
                assert!(
                    hits,
                    "{key}: who stands at the click is not hit from {away}"
                );
            }
        }
    }
}
