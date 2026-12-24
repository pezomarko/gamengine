//! What the people's screens and the smith's say of things and of refusals, in the words
//! table's words (WORDS.md 2.11, 3.5, 3.7): an item's or a part's name, its line, what it
//! does in numbers, its tip; and the servers' own sentences made the table's.
//!
//! The hub still words what an item does itself (`ItemSummary::what` and `does`: `a weapon,
//! 40 of 250`, `slash +3.6%`, `blows cost 90% of their stamina`), and refuses in its own
//! words. Until the servers take those from the table (WORDS.md 7.4) this file says each
//! of today's shapes over again; a line of a shape it does not know is let through with a
//! capital.

use gm_core::vocab::Mode;
use gm_hub_proto::protocol::{
    HubError, ItemSummary, PLACE_ACCESSORY, PLACE_ARMOUR, PLACE_HEAD, PLACE_LEGS, PLACE_NONE,
    PLACE_OFF, PLACE_WEAPON,
};
use gm_words::{Arg, W, find, num, say, w};

use crate::bag::{ItemLooks, key};
use crate::hub::RpcError;
use crate::id;
use crate::ui::{self, Canvas, Rect, SlotThing, Style, TipLines, Ui};

/// How many characters a tip's line is wrapped to.
const TIP_WIDE: usize = 44;

// ---------- a window as large as what is in it ----------

/// A page as tall as nothing on a screen is: what a dry run draws into, to find how tall
/// the content comes out.
pub fn endless(width: f32) -> Rect {
    Rect::new(0.0, 0.0, width, 1.0e5)
}

/// The rectangle of a window (`Ui::window`) whose inside is `size`, in the middle of the
/// frame: what the window keeps for its frame and its bar is asked of the window itself.
pub fn around<C: Canvas>(ui: &Ui<'_, C>, size: (f32, f32)) -> Rect {
    let side = 200.0 * ui.scale;
    let probe = Rect::new(0.0, 0.0, side, side);
    let mut inner = probe;
    ui.dry_run(|ui| {
        inner = ui
            .window(&id!("probe"), probe, (Style::Text, ""), &[], &mut 0)
            .inner;
    });
    Rect::centred(
        ui.size(),
        size.0.ceil() + side - inner.w,
        size.1.ceil() + side - inner.h,
    )
}

// ---------- a thing ----------

/// A part of a craft: worn nowhere, and no stack.
fn is_part(item: &ItemSummary) -> bool {
    item.place == PLACE_NONE && item.cap == 0
}

/// A material by its name (`core/iron` is `Iron`).
pub fn material_name(material: &str) -> String {
    match find("material", material, "name") {
        Some(name) => name.to_string(),
        None => sentence_start(&crate::bag::material(material)),
    }
}

/// A layer of a craft by its name (`catalyst` is `Element Stone`), and by its plural.
pub fn layer_name(layer: &str) -> &str {
    find("layer", layer, "name").unwrap_or(layer)
}

pub fn layer_plural(layer: &str) -> &str {
    find("layer", layer, "plural").unwrap_or(layer)
}

/// What a thing is called: its template's name in the table, a part's material's.
pub fn item_name(item: &ItemSummary) -> String {
    match item.components.first() {
        Some((_, m)) if is_part(item) => material_name(m),
        _ => crate::words::item_name(&item.template),
    }
}

/// The name with how many there are of a stack: `Bandage ×3`.
pub fn title(item: &ItemSummary) -> String {
    match item.cap {
        0 => item_name(item),
        _ => format!("{} {}", item_name(item), num::times(item.quantity)),
    }
}

/// The kind of thing it is: `Weapon`, `Armour`, `Supplies`; for a part its layer.
pub fn kind(item: &ItemSummary) -> &str {
    match item.place {
        PLACE_WEAPON => w(W::KindWeapon),
        PLACE_OFF => w(W::KindShield),
        PLACE_ARMOUR | PLACE_HEAD | PLACE_LEGS => w(W::KindArmour),
        PLACE_ACCESSORY => w(W::KindTrinket),
        _ if item.cap > 0 => w(W::KindStack),
        _ => item
            .components
            .first()
            .map_or(w(W::KindPart), |(layer, _)| layer_name(layer)),
    }
}

/// The table's sentence about it.
pub fn line(item: &ItemSummary) -> Option<&'static str> {
    match item.components.first() {
        Some((_, m)) if is_part(item) => find("material", m, "line"),
        _ => find("item", &item.template, "line"),
    }
}

/// A kind of damage as the hub's lines name it, in the table's word.
fn damage_word(kind: &str) -> Option<String> {
    if let Some(rest) = kind.strip_prefix("other ") {
        let rest = damage_word(rest)?.to_lowercase();
        return Some(say(W::ItemfactOtherKind, &[("kind", (&rest).into())]));
    }
    let key = match kind {
        "slash" => W::DamageSlash,
        "pierce" => W::DamagePierce,
        "blunt" => W::DamageBlunt,
        "physical" => W::DamagePhysical,
        "fire" => W::DamageFire,
        "water" => W::DamageWater,
        "grass" => W::DamageGrass,
        "electric" => W::DamageElectric,
        "ground" => W::DamageGround,
        "air" => W::DamageAir,
        "elements" => W::DamageElements,
        _ => return None,
    };
    Some(w(key).to_string())
}

/// The effect a verb or a noun of the hub's names: `burns`, `weakenings`, or the element
/// it comes of.
fn effect(word: &str) -> Option<&'static str> {
    let status = match word {
        "burns" | "fire" => "burn",
        "chills" | "water" => "chill",
        "shocks" | "electric" => "shock",
        "weakens" | "weakenings" | "grass" => "weaken",
        "slows" | "ground" => "slow",
        "exposes" | "exposures" | "air" => "expose",
        _ => return None,
    };
    find("status", status, "name")
}

/// The `90` of `90% of their stamina`.
fn percent(text: &str) -> Option<f32> {
    text.split(' ').next()?.strip_suffix('%')?.parse().ok()
}

/// `90%` of a cost as the change it is: `−10%`.
fn against_whole(text: &str) -> Option<String> {
    Some(num::signed_pct(percent(text)? / 100.0))
}

/// `one blow in five for 2.0 s` after its verb: how many blows to one, and how long.
fn one_in(text: &str) -> Option<(i64, String)> {
    const COUNT: [&str; 9] = [
        "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten",
    ];
    let (count, secs) = text.strip_prefix("one blow in ")?.split_once(" for ")?;
    let n = COUNT.iter().position(|c| *c == count)? as i64 + 2;
    Some((n, seconds(secs)?))
}

/// `2.0 s` as a player reads it.
fn seconds(text: &str) -> Option<String> {
    let secs: f32 = text.strip_suffix(" s")?.parse().ok()?;
    Some(num::secs((secs * 1000.0).round() as u32))
}

/// How much less or longer an effect lasts, `60%` of its time being 40% less.
fn lasts(key: W, effect: &str, percent: f32) -> String {
    let pct = num::pct((percent / 100.0 - 1.0).abs());
    say(key, &[("effect", effect.into()), ("pct", (&pct).into())])
}

fn on_hit(effect: &str, n: i64, secs: &str) -> String {
    let args = [
        ("effect", effect.into()),
        ("n", Arg::Int(n)),
        ("secs", secs.into()),
    ];
    if n <= 1 {
        say(W::ItemfactOnHitEvery, &args)
    } else {
        say(W::ItemfactOnHitOneIn, &args)
    }
}

/// `slash +3.6%`, `physical -1.8%`: a kind of damage dealt or taken.
fn damage(text: &str) -> Option<String> {
    let (kind, by) = text.rsplit_once(' ')?;
    let change: f32 = by.strip_suffix('%')?.parse().ok()?;
    let key = if change >= 0.0 {
        W::ItemfactDamage
    } else {
        W::ItemfactTaken
    };
    let pct = num::signed_pct(1.0 + change / 100.0);
    Some(say(
        key,
        &[
            ("kind", (&damage_word(kind)?).into()),
            ("pct", (&pct).into()),
        ],
    ))
}

/// What a material does in a craft, as the smith's wares say it.
fn of_material(text: &str) -> Option<Vec<String>> {
    if let Some(rest) = text.strip_prefix("edge ") {
        let n: i64 = rest.split(' ').next()?.parse().ok()?;
        return Some(vec![say(W::ItemfactAdds, &[("n", Arg::Int(n))])]);
    }
    if let Some(rest) = text.strip_prefix("blows and blocks cost ") {
        // (All of it is nothing to tell.)
        if percent(rest)? == 100.0 {
            return Some(Vec::new());
        }
        let pct = against_whole(rest)?;
        return Some(vec![say(W::ItemfactWorkStamina, &[("pct", (&pct).into())])]);
    }
    if let Some(rest) = text.strip_prefix("wards ") {
        // (An opal wards whatever the item's own stone is.)
        let of = effect(rest.split(':').next()?).unwrap_or(w(W::ItemfactPartStone));
        return Some(vec![
            lasts(W::ItemfactPartWorn, of, 50.0),
            lasts(W::ItemfactPartWeapon, of, 150.0),
        ]);
    }
    // `fire: a landing blow burns 20% of the time for 2.0 s; worn, that lasts 60% as long
    // on you`
    let (_, rest) = text.split_once(": a landing blow ")?;
    let (blow, worn) = rest.split_once("; worn, that lasts ")?;
    let (verb, rest) = blow.split_once(' ')?;
    let (_, secs) = rest.split_once(" of the time for ")?;
    let (chance, secs) = (percent(rest)?, seconds(secs)?);
    let e = effect(verb)?;
    let args = [
        ("n", Arg::Int((100.0 / chance.max(1.0)).round() as i64)),
        ("effect", e.into()),
        ("secs", (&secs).into()),
    ];
    Some(vec![
        say(W::ItemfactPartOnHit, &args),
        lasts(W::ItemfactPartWorn, e, percent(worn)?),
    ])
}

/// What a made thing's parts do for it.
fn of_craft(text: &str) -> Option<String> {
    if let Some(rest) = text.strip_prefix("heals ") {
        let n: i64 = rest.split(',').next()?.trim().parse().ok()?;
        return Some(say(W::ItemfactHeals, &[("n", Arg::Int(n))]));
    }
    for (start, key) in [
        ("blows cost ", W::ItemfactBlowStamina),
        ("blocks cost ", W::ItemfactBlockStamina),
    ] {
        if let Some(rest) = text.strip_prefix(start) {
            let pct = against_whole(rest)?;
            return Some(say(key, &[("pct", (&pct).into())]));
        }
    }
    let (first, rest) = text.split_once(' ')?;
    if first == "its" {
        let (noun, rest) = rest.split_once(" last ")?;
        // (Only what a stone or a gem does: longer on whom one strikes, less on oneself.)
        let part = percent(rest).filter(|p| *p > 100.0)?;
        return Some(lasts(W::ItemfactEffectOnThem, effect(noun)?, part));
    }
    let e = effect(first)?;
    if let Some(rest) = rest.strip_prefix("last ") {
        let part = percent(rest).filter(|p| *p < 100.0)?;
        return Some(lasts(W::ItemfactEffectOnYou, e, part));
    }
    if let Some(secs) = rest.strip_prefix("every blow for ") {
        return Some(on_hit(e, 1, &seconds(secs)?));
    }
    let (n, secs) = one_in(rest)?;
    Some(on_hit(e, n, &secs))
}

/// How good a made thing is, from the hub's `a weapon, 220 of 250`.
fn quality(what: &str) -> Option<String> {
    let (n, max) = what.rsplit_once(", ")?.1.split_once(" of ")?;
    let (n, max): (i64, i64) = (n.parse().ok()?, max.parse().ok()?);
    let args = [("n", Arg::Int(n)), ("max", Arg::Int(max))];
    Some(say(W::ItemfactQuality, &args))
}

/// Everything a thing does in numbers, the strongest first, then how good it is. (When
/// the hub says a weapon does not fit, its last line is its own words for that: `fit`
/// says it for the character who looks.)
pub fn facts(item: &ItemSummary) -> Vec<String> {
    let part = is_part(item);
    let mut out = Vec::new();
    let said = match item.fits {
        true => &item.does[..],
        false => &item.does[..item.does.len().saturating_sub(1)],
    };
    for text in said {
        if let Some(said) = of_material(text) {
            out.extend(said);
        } else if let Some(said) = damage(text).or_else(|| of_craft(text)) {
            out.push(said);
        } else if !part {
            out.push(sentence_start(text));
        }
        // (A part's note, `the standard`, is what the table's line says of it.)
    }
    out.extend(quality(&item.what));
    out
}

/// How many of a stack are carried, of the most one may carry: `3 of 5 carried`.
pub fn carried(item: &ItemSummary) -> Option<String> {
    (item.cap > 0).then(|| {
        let args = [
            ("n", Arg::Int(item.quantity as i64)),
            ("max", Arg::Int(item.cap as i64)),
        ];
        say(W::ItemfactCount, &args)
    })
}

/// A place of the body by its name (`Main hand`).
pub fn slot_name(place: u8) -> &'static str {
    w(match place {
        PLACE_WEAPON => W::SlotWeapon,
        PLACE_OFF => W::SlotOff,
        PLACE_ARMOUR => W::SlotArmour,
        PLACE_HEAD => W::SlotHead,
        PLACE_LEGS => W::SlotLegs,
        _ => W::SlotAccessory,
    })
}

/// Why a character of this control style cannot use a thing, when the hub says its hands
/// cannot (ITEMS.md 2, GEAR.md 5.1: the First Person style takes what shoots and nothing
/// else; the other two take anything but a gun). The hub decides; the style picks the
/// sentence.
pub fn fit(item: &ItemSummary, style: Mode) -> Option<String> {
    if item.fits {
        return None;
    }
    let name = item_name(item);
    Some(match style {
        Mode::Fps => say(
            W::UiInventoryWearStyle,
            &[
                ("style", w(W::StyleFpsName).into()),
                ("item", (&name).into()),
            ],
        ),
        Mode::Action | Mode::Rpg => w(W::SaidBuildGunStyleText).to_string(),
    })
}

/// What is worn in the place a thing would take, for judging it against what one has
/// (PLAN.md 6); `None` for what is worn nowhere, what is worn already, and while what is
/// worn (`worn`, the inventory) is not known.
pub fn compared(item: &ItemSummary, worn: Option<&[ItemSummary]>) -> Option<String> {
    let worn = worn.filter(|_| item.place != PLACE_NONE && !item.worn)?;
    let now = worn
        .iter()
        .find(|w| w.worn && w.place == item.place && w.id != item.id);
    Some(match now {
        Some(now) => {
            let name = item_name(now);
            match facts(now).first() {
                Some(first) => say(
                    W::UiInventoryYouWear,
                    &[("item", (&name).into()), ("text", first.into())],
                ),
                None => say(W::UiInventoryYouWearPlain, &[("item", (&name).into())]),
            }
        }
        None => w(W::UiGearWearingNothing).to_string(),
    })
}

/// What a script reads on a cell: the name, the first thing it does, and what is to be
/// said of it here.
fn said(item: &ItemSummary, note: &str) -> String {
    let first = facts(item).into_iter().next();
    let kind = kind(item).to_string();
    let mut out = format!("{}  {}", title(item), first.unwrap_or(kind));
    if !note.is_empty() {
        out.push_str("  ");
        out.push_str(note);
    }
    out
}

/// The thing a grid shows for an item; `note` is what is to be said of it here (`New`).
pub fn thing(looks: &ItemLooks<'_>, item: &ItemSummary, note: &str) -> SlotThing {
    SlotThing {
        id: item.id,
        key: key(item),
        name: item_name(item),
        said: said(item, note),
        // (A stack is worn nowhere and made of nothing: its picture is its template's.)
        icon: looks.icon(item).or_else(|| {
            let template = looks.manifest?.template(&item.template);
            template?.icon.clone()
        }),
        count: (item.cap > 0).then_some(item.quantity),
        ..Default::default()
    }
}

/// The lines of a thing's tip: its name, what kind it is, its line, what it does, what it
/// is made of.
pub fn tip(item: &ItemSummary) -> TipLines {
    let mut lines = vec![(title(item), ui::FOCUS)];
    let mut add = |text: &str, colour| {
        for l in ui::wrap(text, TIP_WIDE) {
            lines.push((l, colour));
        }
    };
    add(kind(item), ui::FAINT);
    if let Some(line) = line(item) {
        add(line, ui::TEXT);
    }
    for fact in facts(item) {
        add(&fact, ui::TEXT);
    }
    if !is_part(item) && !item.components.is_empty() {
        let of: Vec<String> = item
            .components
            .iter()
            .map(|(_, m)| material_name(m))
            .collect();
        let list = of.join(", ");
        add(
            &say(W::ItemfactMadeOf, &[("list", (&list).into())]),
            ui::FAINT,
        );
    }
    lines
}

/// A thing's tip for the character who looks: `tip`, then why its hands cannot use it
/// and what it wears in that place now.
pub fn tip_for(item: &ItemSummary, worn: Option<&[ItemSummary]>, style: Mode) -> TipLines {
    let mut lines = tip(item);
    let more = [
        (fit(item, style), ui::WARN),
        (compared(item, worn), ui::FAINT),
    ];
    for (text, colour) in more {
        for l in text.iter().flat_map(|t| ui::wrap(t, TIP_WIDE)) {
            lines.push((l, colour));
        }
    }
    lines
}

// ---------- what a server said ----------

/// Somebody else's words with a capital.
pub fn sentence_start(text: &str) -> String {
    let mut letters = text.chars();
    match letters.next() {
        Some(first) => first.to_uppercase().chain(letters).collect(),
        None => String::new(),
    }
}

/// A server's sentence (the hub's in a refusal, the zone's in an answer) in the table's
/// words, where the table has one for it; else as it was said, as a sentence.
pub fn heard(text: &str) -> String {
    let known = match text {
        "not enough coin" | "not enough coin for the fee" => W::SaidNoCoinPlainText,
        "the inventory is full" => W::SaidBagFullText,
        "the price changed: look again" | "the fee changed: look again" => W::SaidPriceChangedText,
        "the smith does not sell that" => W::SaidNotSoldHereText,
        "a craft needs exactly one core and one frame" => W::SaidForgeNeedsText,
        "a trinket needs exactly one catalyst" => W::SaidForgeRingNeedsText,
        "a part is no longer in the inventory" => W::SaidForgePartGoneText,
        "that is not made at a forge" => W::SaidForgeNotMadeText,
        "one thing at a time: try again in a moment" => W::SaidOneAtATimeText,
        "not now" | "you cannot buy now" | "you cannot craft now" => W::SaidNotNowText,
        "you are between zones: try again in a moment" => W::SaidBetweenPlacesText,
        "the hub is busy: try again" => W::SaidTryAgainText,
        "the hub could not be asked: try again" => W::SaidNoAnswerText,
        "you cannot hire your own character" => W::SaidHireOwnText,
        "that character is not for hire now: its owner must list it again"
        | "the avatar's owner is playing it" => W::SaidHireGoneText,
        "the other is not here any more: the trade is called off" => W::UiTradeOff,
        _ => {
            let mut said = sentence_start(text.trim());
            if said.ends_with(|c: char| c.is_alphanumeric()) {
                said.push('.');
            }
            return said;
        }
    };
    w(known).to_string()
}

/// A refusal of the hub's in the table's words.
pub fn refusal(e: &RpcError) -> String {
    w(match e {
        RpcError::Refused(HubError::Invalid(why)) => return heard(why),
        RpcError::Refused(HubError::Cooldown) => W::SaidTradeChangedText,
        RpcError::Refused(HubError::Insufficient) => W::SaidNoCoinPlainText,
        RpcError::Refused(HubError::Full) => W::SaidBagFullText,
        RpcError::Refused(HubError::Busy) => W::SaidTryAgainText,
        RpcError::Refused(HubError::NotFound) => W::SaidNotPossibleText,
        RpcError::Refused(HubError::Unauthorized) => W::SaidTradeNotYoursText,
        RpcError::Refused(_) => W::SaidServerTroubleText,
        RpcError::Other(_) => W::SaidNoAnswerText,
    })
    .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gm_words::lint;

    fn part(material: &str, does: &[&str]) -> ItemSummary {
        ItemSummary {
            id: 1,
            template: "component".into(),
            components: vec![(
                material.split('/').next().unwrap().into(),
                material.to_string(),
            )],
            place: PLACE_NONE,
            edge: [0; 9],
            worn: false,
            worn_in: PLACE_NONE,
            off: false,
            quantity: 1,
            cap: 0,
            fits: true,
            hands: String::new(),
            both_hands: false,
            what: "a core, for crafting".into(),
            does: does.iter().map(|d| d.to_string()).collect(),
        }
    }

    /// Every sentence the content itself says of a material is one this file knows: none
    /// reaches a player as the hub wrote it.
    #[test]
    fn every_material_of_the_content_is_said_in_the_table_s_words() {
        let lists = lint::shipped();
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../assets/content");
        let items = gm_content::items::load_items(std::path::Path::new(dir)).expect("the items");
        let mut seen = 0;
        for (material, _) in items.wares() {
            let does = items.material_words(material);
            let does: Vec<&str> = does.iter().map(String::as_str).collect();
            let item = part(material, &does);
            assert!(find("material", material, "line").is_some(), "{material}");
            let said = facts(&item);
            assert!(!said.is_empty(), "{material}: {does:?}");
            for line in said.iter().chain([&item_name(&item)]) {
                let found = lint::drawn(line, &lists);
                assert!(found.is_empty(), "{material}: {line:?} breaks {found:?}");
            }
            // The edge, and a job for each line that is not the note.
            let jobs = does
                .iter()
                .filter(|d| d.contains(" blow") || d.starts_with("wards"));
            let jobs = jobs.filter(|d| !d.contains("cost 100%")).count();
            assert!(said.len() > jobs, "{material}: {does:?} became {said:?}");
            seen += 1;
        }
        assert!(seen > 15, "{seen}");
    }

    #[test]
    fn what_a_craft_does_is_said_as_a_player_reads_it() {
        let mut sword = part("core/iron", &[]);
        sword.template = "sword".into();
        sword.place = PLACE_WEAPON;
        sword.what = "a weapon, 40 of 250".into();
        sword.does = [
            "slash +3.6%",
            "burns one blow in five for 2.0 s",
            "its burns last 150% as long",
            "blows cost 90% of their stamina",
        ]
        .iter()
        .map(|d| d.to_string())
        .collect();
        assert_eq!(
            facts(&sword),
            [
                "Slash damage +4%",
                "One blow in 5 leaves the target Burning for 2 s",
                "Burning from your blows lasts 50% longer",
                "Blows cost \u{2212}10% stamina",
                "Quality 40 of 250",
            ]
        );
        assert_eq!(title(&sword), "Sword");
        assert_eq!(kind(&sword), "Weapon");
        assert_eq!(kind(&part("frame/oak", &[])), "Mount");
        assert_eq!(
            of_craft("chills last 60% as long on you").as_deref(),
            Some("Chilled on you lasts 40% less")
        );
        assert_eq!(
            damage("physical -1.8%").unwrap(),
            "Weapon damage taken \u{2212}2%"
        );
    }

    #[test]
    fn a_server_s_sentence_becomes_the_table_s_or_at_least_a_sentence() {
        assert_eq!(
            heard("a craft needs exactly one core and one frame"),
            "A craft needs one core and one mount."
        );
        assert_eq!(
            heard("walk up to the smith first"),
            "Walk up to the smith first."
        );
        assert_eq!(heard("Already a sentence."), "Already a sentence.");
        let refused = RpcError::Refused(HubError::Invalid("the price changed: look again".into()));
        assert_eq!(refusal(&refused), "The price just changed. Look again.");
    }
}
