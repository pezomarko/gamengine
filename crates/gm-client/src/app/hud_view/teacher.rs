//! The Yard's teacher on the screen (START.md 5, "The Sparring Master teaches"; LOOK.md 3.10):
//! what he says, on paper over his head, for as long as it is asked; the tracker's task in each
//! of his rounds; and a word over the own head for a guard that failed.

use super::*;
use gm_core::trial::Round;
use gm_core::vocab::{Guard, Mode};
use gm_net::control::{Lesson, TakingPart, Turned};
use gm_words::{W, say, w};

/// What is not asked for any more is still read for so long.
const READ_SECS: f32 = 5.0;
/// The paper is so many dots wide at most.
const WIDE: f32 = 190.0;

/// What the teacher said last, and when.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Taught {
    pub by: u32,
    pub said: Lesson,
    pub at: Instant,
}

/// What stands over a head: whose words, where the head is.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct SpeechFacts {
    pub at: Vec3,
    pub words: String,
}

/// What the own body has to turn a blow with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hands {
    Holds,
    Taps,
    Bare,
}

fn hands(c: &ClientState) -> Hands {
    match c.sheet.kit.guard_verb() {
        Some(Guard::Block(_)) => Hands::Holds,
        Some(Guard::Parry(_)) => Hands::Taps,
        None => Hands::Bare,
    }
}

/// The key of an action as a sentence names it, or what the finger's button says.
fn key_of(cells: &[HotbarCell], kind: &str, style: Mode, platform: Platform) -> String {
    let cell = cells.iter().find(|c| c.kind == kind);
    if platform == Platform::Touch {
        return cell.map_or_else(String::new, |c| c.name.clone());
    }
    let token = match (kind, cell) {
        ("guard", _) => "guard",
        (_, Some(cell)) => cell.action.name(),
        (_, None) => return String::new(),
    };
    crate::words::cap(token, style, platform).unwrap_or_default()
}

/// The body's own skill as a sentence names it: `Bull Rush (1)`.
fn skill_of(cells: &[HotbarCell], style: Mode, platform: Platform) -> String {
    let Some(cell) = cells.iter().find(|c| c.kind == "skill") else {
        return String::new();
    };
    let key = key_of(cells, "skill", style, platform);
    if platform == Platform::Touch || key.is_empty() {
        return cell.name.clone();
    }
    let args = [
        ("body_skill", cell.name.as_str().into()),
        ("cell", key.as_str().into()),
    ];
    say(W::MasterSkillKey, &args)
}

/// What a lesson says, for the hands of this body; its keys are not filled in.
fn words(said: Lesson, hands: Hands) -> &'static str {
    w(match (said, hands) {
        (Lesson::NotYet, _) => W::MasterNotYet,
        (Lesson::Busy, _) => W::MasterBusy,
        (Lesson::Rests, _) => W::MasterRests,
        (Lesson::Outside, _) => W::MasterOutside,
        (Lesson::Strike { practice: false }, _) => W::MasterStrike,
        (Lesson::Strike { practice: true }, _) => W::MasterPractice,
        (Lesson::Turn, Hands::Holds) => W::MasterTurnHold,
        (Lesson::Turn, Hands::Taps) => W::MasterTurnTap,
        (Lesson::Turn, Hands::Bare) => W::MasterTurnLeave,
        (Lesson::Skill { after }, _) => match after {
            Turned::Blocked => W::MasterSkillBlocked,
            Turned::Parried => W::MasterSkillParried,
            Turned::Left => W::MasterSkillLeft,
            Turned::No => W::MasterSkill,
        },
        (Lesson::Yields, _) => W::MasterYields,
        (Lesson::BreaksOff, _) => W::MasterBreaksOff,
        (Lesson::Early, _) => W::MasterEarly,
        (Lesson::Late, _) => W::MasterLate,
        (Lesson::Striking, _) => W::MasterStriking,
        (Lesson::Aside, _) => W::MasterAside,
    })
}

/// What the round that is on asks for.
fn asked(said: Lesson) -> Option<Round> {
    match said {
        Lesson::Strike { .. } => Some(Round::Strike),
        Lesson::Turn => Some(Round::Turn),
        Lesson::Skill { .. } => Some(Round::Skill),
        _ => None,
    }
}

impl Online {
    /// The sentence of a lesson, its keys filled in.
    fn lesson_words(&self, said: Lesson, platform: Platform) -> Option<String> {
        let c = self.client.as_ref()?;
        let (cells, style) = (shown_cells(self), c.sheet.kit.mode);
        let key = key_of(&cells, "guard", style, platform);
        let skill = skill_of(&cells, style, platform);
        let text = words(said, hands(c));
        let args = [
            ("guard", key.as_str().into()),
            ("body_skill", skill.as_str().into()),
        ];
        Some(gm_words::fill(text, &args))
    }

    /// What the teacher has over his head this frame: what he asks for, until it is done; what
    /// else he said for as long as it is read. A person of the place spoken to (`hud.said`,
    /// WORLD.md 16, "A person who speaks") has its line there as long.
    pub(super) fn speech(&self, platform: Platform) -> Option<SpeechFacts> {
        let said = self
            .hud
            .said
            .as_ref()
            .filter(|s| s.2.elapsed().as_secs_f32() < READ_SECS);
        let (by, words) = match (said, self.hud.taught) {
            (Some((by, line, _)), _) => (*by, line.clone()),
            (None, Some(taught)) => {
                let round = self.hud.part.as_ref().and_then(|p| p.round);
                let stands = asked(taught.said).is_some_and(|a| round.is_some_and(|r| r.asks == a));
                if !stands && taught.at.elapsed().as_secs_f32() >= READ_SECS {
                    return None;
                }
                (taught.by, self.lesson_words(taught.said, platform)?)
            }
            (None, None) => return None,
        };
        let c = self.client.as_ref()?;
        let others = c.others_at(c.render_tick(0.0));
        let him = others.iter().find(|e| e.id == by)?;
        Some(SpeechFacts {
            at: him.pos + Vec3::Z * (40.0 - crouch_drop_of(him)),
            words,
        })
    }

    /// The tracker's task in a teacher's round, and which round it is.
    pub(super) fn round_task(
        &self,
        part: &TakingPart,
        platform: Platform,
    ) -> Option<(String, String)> {
        let round = part.round?;
        let c = self.client.as_ref()?;
        let (cells, style) = (shown_cells(self), c.sheet.kit.mode);
        let task = w(match (round.asks, hands(c)) {
            (Round::Strike, _) => W::MasterTaskStrike,
            (Round::Turn, Hands::Holds) => W::MasterTaskTurnHold,
            (Round::Turn, Hands::Taps) => W::MasterTaskTurnTap,
            (Round::Turn, Hands::Bare) => W::MasterTaskTurnLeave,
            (Round::Skill, _) => W::MasterTaskSkill,
        });
        let key = key_of(&cells, "guard", style, platform);
        let skill = skill_of(&cells, style, platform);
        let args = [
            ("guard", key.as_str().into()),
            ("body_skill", skill.as_str().into()),
            ("done", round.done.into()),
            ("need", round.need.into()),
        ];
        let which = [
            ("n", u32::from(round.n).into()),
            ("max", u32::from(round.of).into()),
        ];
        Some((gm_words::fill(task, &args), say(W::MasterRound, &which)))
    }

    /// The nearest creature of a stage's own kind (`TrialDef::creature`) in sight: whom its
    /// marker stands on. One who teaches the own body is him, however near another is.
    pub(super) fn stage_s_own(&self, pack: &ContentPack, trial: &str) -> Option<(u32, Vec3)> {
        let kind = &pack.trials.iter().find(|t| t.key == trial)?.creature;
        let (def, _) = pack.creature(kind).filter(|_| !kind.is_empty())?;
        let c = self.client.as_ref()?;
        let me = c.mover.mv.origin;
        let others = c.others_at(c.render_tick(0.0));
        let is = |id: &u32| matches!(self.kinds.get(id), Some(BodyKind::Creature { def: d }) if *d == def);
        let own = self
            .hud
            .part
            .as_ref()
            .and_then(|p| p.round)
            .and(self.hud.taught);
        let far = |e: &gm_net::client::RenderEntity| match own.is_some_and(|t| t.by == e.id) {
            true => 0.0,
            false => (e.pos - me).length(),
        };
        others
            .iter()
            .filter(|e| e.alive() && is(&e.id))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
            .map(|e| (e.id, e.pos))
    }
}

impl App {
    /// `FromZone::Teaches`: what the teacher says is kept for his head and written in the log;
    /// why an own guard failed floats up over the own head.
    pub(in crate::app) fn hud_lesson(&mut self, by: u32, said: Lesson) {
        let platform = self.hands().platform;
        let Some(o) = self.online.as_mut() else {
            return;
        };
        if said.own() {
            let Some(c) = o.client.as_ref() else { return };
            let head = c.mover.mv.origin + Vec3::Z * 44.0;
            let word = words(said, Hands::Bare);
            self.scene.effects.word(head, word);
            return;
        }
        o.hud.taught = Some(Taught {
            by,
            said,
            at: Instant::now(),
        });
        let line = o.lesson_words(said, platform);
        let name = name_of(o, by);
        if let Some(line) = line {
            log::info!("<{name}> {line}");
            self.screens.chat.told(say(
                W::MasterSaid,
                &[("who", (&name).into()), ("line", (&line).into())],
            ));
        }
    }
}

/// What a teacher says, on paper over his head, clear of the way's mark (`marks`) and of the
/// plates that stand still: where it lies, for the names to keep off.
pub(super) fn hud_speech<C: HudCanvas>(
    ui: &mut Ui<'_, C>,
    vp: glam::Mat4,
    speech: &SpeechFacts,
    marks: &[Rect],
    still: &[Rect],
) -> Option<Rect> {
    let s = ui.scale;
    let (fw, fh) = ui.size();
    let (x, y) = project(vp, (fw, fh), speech.at)?;
    if x < 0.0 || x > fw || y < 0.0 || y > fh {
        return None;
    }
    let lines = ui::wrap_measured(&speech.words, WIDE * s, |t| ui.measure(Style::Text, t));
    let wide = lines
        .iter()
        .map(|l| ui.measure(Style::Text, l))
        .fold(0.0, f32::max);
    let line = ui.line_of(Style::Text);
    let (w_, h) = (wide + 14.0 * s, lines.len() as f32 * line + 9.0 * s);
    // Over his name's plate; under what stands at the frame's top where that is in the way.
    let mut r = Rect::new(
        (x - w_ * 0.5)
            .round()
            .clamp(4.0 * s, (fw - w_ - 4.0 * s).max(0.0)),
        (y - h - 28.0 * s).round().max(4.0 * s),
        w_,
        h,
    );
    // (The way's mark stands on the same head, and its words over that.)
    for p in marks {
        if r.meet(*p).is_some() {
            r.y = r.y.min(p.y - h - 3.0 * s);
        }
    }
    for p in still {
        if r.meet(*p).is_some() && p.y < fh * 0.5 {
            r.y = r.y.max(p.y + p.h + 3.0 * s);
        }
    }
    ui.paper(r);
    ui.set_ground(ui::Ground::Paper);
    for (i, l) in lines.iter().enumerate() {
        ui.text(
            Style::Text,
            Ink::Bone,
            r.x + 7.0 * s,
            r.y + 5.0 * s + i as f32 * line,
            l,
        );
    }
    ui.set_ground(ui::Ground::Wood);
    saw(ui, Id::lit("hud.speech"), &speech.words, r);
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// START.md 5: what he asks for is said by what the hands have: a shield is held, a parry
    /// tapped, and who has neither is told to leave his reach when his weapon glows (the drill's
    /// tell: no shape is drawn on the ground since 2027-01-01); the tracker says the same.
    #[test]
    fn he_asks_for_what_the_hands_can_do() {
        let turn = |hands| words(Lesson::Turn, hands);
        assert!(turn(Hands::Holds).contains("hold {guard}"));
        assert!(turn(Hands::Taps).contains("tap {guard}"));
        assert!(turn(Hands::Bare).contains("step out of my reach"));
        assert!(!turn(Hands::Bare).contains("guard"));
        // Asked for until it is done; anything else is read and gone.
        assert_eq!(asked(Lesson::Turn), Some(Round::Turn));
        assert_eq!(asked(Lesson::Yields), None);
    }

    /// The key of the guard as this style has it, and the skill with its own.
    #[test]
    fn the_keys_are_the_hands_own() {
        let skill = HotbarCell {
            key: "3",
            action: keys::Action::Skill(1),
            ability: "purify".into(),
            name: "Purify".into(),
            kind: "skill",
            state: "ready",
            ready: 1.0,
            left_secs: 0.0,
            stage: 0,
            count: None,
            earned_at: None,
            next: false,
            opened_by: 0,
            icon: None,
        };
        let cells = [skill];
        assert_eq!(skill_of(&cells, Mode::Rpg, Platform::Native), "Purify (3)");
        assert_eq!(
            skill_of(&cells, Mode::Action, Platform::Native),
            "Purify (1)"
        );
        assert_eq!(skill_of(&cells, Mode::Rpg, Platform::Touch), "Purify");
        assert_eq!(
            key_of(&cells, "guard", Mode::Rpg, Platform::Native),
            "Shift"
        );
        assert_eq!(key_of(&cells, "guard", Mode::Action, Platform::Native), "X");
    }
}
