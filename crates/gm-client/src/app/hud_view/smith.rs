//! What the smith would make of what a bound character carries, and what he asks for it: the
//! objective's step to him says it before the walk and not at the counter (START.md 5; PLAY-B,
//! B-38 and B-21: a first journey leaves 5 silver, and the Warden's three parts cost 10 to
//! forge). Nothing of it is known here: the parts and the purse are the hub's inventory, the
//! fee is its answer to the forge's own question (`CraftView`), asked when the step begins and
//! when a fight gave something.

use super::*;
use crate::hub::{Answer, Pending};
use gm_hub_proto::player::{PlayerEcon, PlayerEconReply, PlayerRequest, PlayerResponse};
use gm_hub_proto::protocol::{ItemSummary, PLACE_NONE, PLACE_WEAPON};
use gm_words::{W, find, num, say, w};

/// The layers a weapon is not made without, as the content names them.
const NEEDED: [&str; 2] = ["core", "frame"];

/// Loose parts, one a layer.
#[derive(Clone, Debug, Default, PartialEq)]
struct Parts {
    items: Vec<i64>,
    names: Vec<String>,
}

/// What he would make of some parts, and his fee.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Make {
    pub parts: Vec<String>,
    pub fee: i64,
}

/// What he has to offer: the kind of weapon in the hand, made anew.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Offer {
    pub item: String,
    pub have: i64,
    /// The dearest first: every part, then without the ones a weapon can do without.
    pub makes: Vec<Make>,
}

#[derive(Default)]
pub(crate) struct Smith {
    /// Asked again: a fight gave something since.
    stale: bool,
    asked: bool,
    ask: Option<Pending<Answer>>,
    /// What is still to be asked the price of, the last first.
    left: Vec<Parts>,
    making: Option<Parts>,
    template: String,
    offer: Offer,
    /// The whole answer; `None` until it is here.
    pub(super) known: Option<Offer>,
}

/// The kinds of parts to ask about, in the order they are popped: with everything carried,
/// then without what is not needed. The template is the weapon in the hand.
fn choices(items: &[ItemSummary]) -> Option<(String, Vec<Parts>)> {
    let weapon = items
        .iter()
        .find(|i| i.worn && i.worn_in == PLACE_WEAPON)?
        .template
        .clone();
    let mut layers: Vec<(&str, i64, &str)> = Vec::new();
    let loose = items.iter().filter(|i| i.place == PLACE_NONE && !i.worn);
    for item in loose.filter(|i| i.template == "component") {
        if let [(layer, material)] = item.components.as_slice()
            && !layers.iter().any(|(known, ..)| known == layer)
        {
            layers.push((layer, item.id, material));
        }
    }
    if !NEEDED
        .iter()
        .all(|need| layers.iter().any(|(l, ..)| l == need))
    {
        return Some((weapon, Vec::new()));
    }
    let of = |keep: &dyn Fn(&str) -> bool| {
        let kept: Vec<_> = layers.iter().filter(|(l, ..)| keep(l)).collect();
        Parts {
            items: kept.iter().map(|(_, id, _)| *id).collect(),
            names: kept
                .iter()
                .map(|(.., material)| crate::goods::material_name(material))
                .collect(),
        }
    };
    let (all, bare) = (of(&|_| true), of(&|l| NEEDED.contains(&l)));
    let mut out = vec![bare];
    if out[0] != all {
        out.push(all);
    }
    Some((weapon, out))
}

/// The two lines under the step: what it costs, or in red what is lacking and where it comes
/// from; and what stays behind in the old weapon. `drops`: who leaves coin, and how much.
/// `moves`: what he asks for moving the Essence, for a character that has one.
pub(super) fn said(
    offer: &Offer,
    drops: Option<(&str, i64)>,
    moves: Option<i64>,
) -> (Option<String>, Option<String>) {
    // The best he can pay; else the cheapest there is.
    let pays = offer.makes.iter().find(|m| m.fee <= offer.have);
    let Some(make) = pays.or(offer.makes.last()) else {
        return (Some(w(W::StageAfterSmithBare).to_string()), None);
    };
    let (coin, have) = (num::coin(make.fee), num::coin_in(offer.have));
    let parts = match make.parts.as_slice() {
        [first @ .., last] if !first.is_empty() => {
            gm_words::joined(&[first.join(", "), last.clone()], W::ListAnd)
        }
        parts => parts.concat(),
    };
    let line = say(
        W::StageAfterSmithCosts,
        &[
            ("item", offer.item.as_str().into()),
            ("list", parts.as_str().into()),
            ("coin", coin.as_str().into()),
            ("have", have.as_str().into()),
        ],
    );
    if pays.is_some() {
        let stays = moves.map(|fee| {
            let fee = num::coin(fee);
            say(W::StageAfterSmithEssence, &[("coin", fee.as_str().into())])
        });
        return (
            Some(
                [Some(line), stays]
                    .into_iter()
                    .flatten()
                    .collect::<Vec<_>>()
                    .join(" "),
            ),
            None,
        );
    }
    let from = drops.map(|(who, coin)| {
        let coin = num::coin(coin);
        say(
            W::StageAfterSmithCoin,
            &[("who", who.into()), ("coin", coin.as_str().into())],
        )
    });
    (
        None,
        Some(
            [Some(line), from]
                .into_iter()
                .flatten()
                .collect::<Vec<_>>()
                .join(" "),
        ),
    )
}

/// Who leaves coin each time it falls: the first of the pack's.
pub(super) fn drops(pack: &ContentPack) -> Option<(String, i64)> {
    let paying = |c: &&gm_core::build::CreatureDef| c.loot.as_ref().is_some_and(|l| l.coin > 0);
    let boss = pack.creatures.iter().find(paying)?;
    let name = find("creature", &boss.key, "name").unwrap_or(&boss.name);
    Some((name.to_string(), i64::from(boss.loot.as_ref()?.coin)))
}

impl Smith {
    /// A fight gave something: what he can make of it is asked anew.
    pub(crate) fn again(&mut self) {
        self.stale = true;
    }

    /// The next thing to ask the hub, when nothing is on its way.
    fn next(&mut self) -> Option<PlayerEcon> {
        if self.ask.is_some() {
            return None;
        }
        if !self.asked || (self.stale && self.left.is_empty()) {
            (self.asked, self.stale) = (true, false);
            self.offer = Offer::default();
            return Some(PlayerEcon::Inventory);
        }
        let parts = self.left.pop()?;
        let op = PlayerEcon::CraftView {
            template: self.template.clone(),
            components: parts.items.clone(),
        };
        self.making = Some(parts);
        Some(op)
    }

    fn heard(&mut self, answer: Answer) {
        match answer {
            Ok(PlayerResponse::Econ(PlayerEconReply::Holder { coin, items })) => {
                self.offer.have = coin;
                if let Some((template, left)) = choices(&items) {
                    self.offer.item = crate::words::item_name(&template);
                    (self.template, self.left) = (template, left);
                }
            }
            Ok(PlayerResponse::Econ(PlayerEconReply::CraftView { fee, .. })) => {
                if let Some(parts) = self.making.take() {
                    self.offer.makes.push(Make {
                        parts: parts.names,
                        fee,
                    });
                }
            }
            // (He does not make that of those: then the step says nothing of it.)
            other => {
                log::debug!("the smith's offer: {other:?}");
                self.making = None;
            }
        }
        if self.left.is_empty() {
            self.known = Some(self.offer.clone());
        }
    }
}

impl App {
    /// The step to the smith is on: what he would make and ask is asked of the hub.
    pub(in crate::app) fn smith_asks(&mut self) {
        let wants = self.online.as_ref().is_some_and(|o| {
            let on = o.pack.as_ref().and_then(|pack| after::now(o, pack));
            matches!(on, Some(after::On::To(row)) if row.key == "smith")
        });
        let next = match &mut self.online {
            Some(o) if wants => {
                let smith = &mut o.hud.smith;
                if let Some(answer) = smith.ask.as_ref().and_then(|p| p.take()) {
                    smith.ask = None;
                    smith.heard(answer);
                }
                smith.next()
            }
            _ => None,
        };
        let Some(op) = next else { return };
        let ask = self.owner().map(|(hub, session, character)| {
            hub.call(PlayerRequest::Econ {
                session,
                character,
                op,
            })
        });
        if let Some(o) = &mut self.online {
            o.hud.smith.ask = ask;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(id: i64, layer: &str, material: &str) -> ItemSummary {
        ItemSummary {
            id,
            template: "component".into(),
            components: vec![(layer.into(), material.into())],
            place: PLACE_NONE,
            off: false,
            edge: [0; 9],
            worn: false,
            worn_in: PLACE_NONE,
            what: String::new(),
            does: Vec::new(),
            quantity: 1,
            cap: 0,
            fits: true,
            hands: String::new(),
            both_hands: false,
        }
    }

    fn sword() -> ItemSummary {
        ItemSummary {
            template: "sword".into(),
            place: PLACE_WEAPON,
            worn: true,
            worn_in: PLACE_WEAPON,
            ..part(1, "core", "core/tin")
        }
    }

    fn wardens() -> Vec<ItemSummary> {
        vec![
            sword(),
            part(7, "core", "core/iron"),
            part(8, "frame", "frame/ash"),
            part(9, "catalyst", "catalyst/basalt"),
        ]
    }

    #[test]
    fn he_is_asked_of_all_the_parts_and_of_the_needed_ones() {
        let (weapon, left) = choices(&wardens()).unwrap();
        assert_eq!(weapon, "sword");
        let items: Vec<&[i64]> = left.iter().map(|p| p.items.as_slice()).collect();
        assert_eq!(
            items,
            [&[7i64, 8][..], &[7, 8, 9][..]],
            "the last is asked first"
        );
        assert_eq!(left[1].names, ["Iron", "Ash", "Basalt"]);
        // No mount: nothing can be made, and nothing is asked.
        let some = [sword(), part(7, "core", "core/iron")];
        assert_eq!(choices(&some), Some(("sword".into(), Vec::new())));
        // Nothing in the hand: nothing is known of what one wants.
        assert_eq!(choices(&wardens()[1..]), None);
    }

    /// The end of a first journey, by the content as it is (B-38): 5 silver in the purse, the
    /// Warden's three parts at 10, two of them at 5.
    #[test]
    fn the_step_says_what_can_be_paid_and_else_what_is_lacking() {
        let makes = |have| Offer {
            item: "Sword".into(),
            have,
            makes: vec![
                Make {
                    parts: vec!["Iron".into(), "Ash".into(), "Basalt".into()],
                    fee: 10,
                },
                Make {
                    parts: vec!["Iron".into(), "Ash".into()],
                    fee: 5,
                },
            ],
        };
        let boss = Some(("The Warden", 2));
        let (line, lacks) = said(&makes(5), boss, Some(20));
        let line = line.unwrap();
        assert!(
            line.contains("Iron and Ash") && line.contains("5 silver"),
            "{line}"
        );
        assert!(
            !line.contains("Basalt") && line.contains("20 silver"),
            "{line}"
        );
        assert_eq!(lacks, None);
        let (line, _) = said(&makes(12), boss, None);
        assert!(line.unwrap().contains("Basalt"));
        let (line, lacks) = said(&makes(4), boss, Some(20));
        let lacks = lacks.unwrap();
        assert_eq!(line, None);
        for part in ["5 silver", "4 silver", "The Warden", "2 silver"] {
            assert!(lacks.contains(part), "{part} in {lacks}");
        }
        // Nothing to make one of: what he is there for.
        let (line, lacks) = said(&Offer::default(), boss, Some(20));
        assert!(line.is_some_and(|l| l.contains("parts you find")) && lacks.is_none());
    }
}
