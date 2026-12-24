//! The page of people (PARTY.md 8.1): the party on the left, the players of this zone on
//! the right, and what can be done with the one picked.

use super::*;

/// The page's width inside its window, and its two columns' split, in dots.
const WIDE: f32 = 470.0;
const PARTY_WIDE: f32 = 190.0;
/// The rows the list of players shows, and the party's (five at most, less oneself).
const NEAR_ROWS: usize = 8;
const PARTY_ROWS: usize = 4;

/// What was pressed on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Do {
    Invite,
    Join,
    Decline,
    Trade,
    Whisper,
    Remove,
    Leave,
    Tavern,
}

/// A list: the names and faces, the row made of each, and which of them wait for an answer.
struct Names {
    who: Vec<String>,
    faces: Vec<Option<String>>,
    rows: Vec<Vec<String>>,
    marks: Vec<RowMark>,
}

/// The page as it is to be drawn.
struct View {
    party: Names,
    near: Names,
    /// This player leads the party.
    lead: bool,
    said: (String, [f32; 4]),
    /// Why each button is off, if it is.
    off: Vec<(Do, Option<String>)>,
}

impl View {
    fn why(&self, what: Do) -> Option<&str> {
        self.off
            .iter()
            .find(|(d, _)| *d == what)
            .and_then(|(_, why)| why.as_deref())
    }
}

/// What the page knows of the others, for the rows and the reasons.
struct Known<'a> {
    me: &'a str,
    social: &'a Social,
    here: &'a [Here],
}

impl Known<'_> {
    fn body(&self, who: &str) -> Option<&Here> {
        self.here.iter().find(|h| h.name == who)
    }

    fn asks(&self, who: &str, trade: bool) -> bool {
        self.social
            .asks
            .iter()
            .any(|a| a.from == who && a.trade.is_some() == trade)
    }

    /// What a row says beside a name.
    fn note(&self, who: &str) -> String {
        let member = self.social.in_party(who);
        let invites = self.asks(who, false) && !member;
        let mut notes = Vec::new();
        if invites {
            notes.push(w(W::UiPeopleInvitesYou));
        }
        if self.asks(who, true) {
            notes.push(w(W::UiPeopleAsksTrade));
        }
        // (The party's column is narrow: what waits for an answer goes first.)
        if member && !notes.is_empty() {
            return notes.join(w(W::RulesJoin));
        }
        if self.social.leads(who) {
            notes.push(w(W::UiPeopleLeads));
        }
        if self.body(who).is_none() {
            // Of the party and not here; asking from another place; or was here while this
            // page has been up, and left.
            notes.push(w(match (member, invites) {
                (true, _) => W::UiPeopleAway,
                (false, true) => W::UiPeopleElsewhere,
                (false, false) => W::UiPeopleGone,
            }));
        }
        notes.join(w(W::RulesJoin))
    }

    /// Why `what` cannot be done with `who` picked; `free`: the zone takes a request now;
    /// `account`: there is a hub to ask.
    fn off(&self, what: Do, who: Option<&str>, free: bool, account: bool) -> Option<String> {
        let of = |key: W, who: &str| Some(say(key, &[("who", who.into())]));
        let leader = self.social.party.first().map_or("", String::as_str);
        let in_party = !self.social.party.is_empty();
        let i_lead = self.social.leads(self.me);
        let off = match (what, who) {
            (Do::Tavern, _) if account => None,
            (Do::Tavern | Do::Trade, _) if !account => Some(w(W::UiPeopleWhyOffline).into()),
            (Do::Leave | Do::Remove, _) if !in_party => Some(w(W::UiPeopleNoParty).into()),
            (Do::Leave, _) => None,
            (_, None) => Some(w(W::UiPeopleWhyPick).to_string()),
            (Do::Invite, Some(who)) if self.social.in_party(who) => of(W::UiPeopleWhyMember, who),
            (Do::Invite, Some(who)) if self.body(who).is_none() => of(W::UiPeopleWhyGone, who),
            (Do::Invite, _) if in_party && !i_lead => of(W::UiPeopleWhyLeadInvite, leader),
            (Do::Join | Do::Decline, Some(who)) if !self.asks(who, false) => {
                of(W::UiPeopleWhyNoInvite, who)
            }
            (Do::Remove, Some(who)) if !self.social.in_party(who) => {
                of(W::UiPeopleWhyNotMember, who)
            }
            (Do::Remove, _) if !i_lead => of(W::UiPeopleWhyLeadRemove, leader),
            (Do::Trade, Some(who)) => match self.body(who) {
                None => of(W::UiPeopleWhyGone, who),
                Some(h) if !h.near => Some(w(W::SaidTradeFarText).to_string()),
                Some(_) => None,
            },
            _ => None,
        };
        let asks_zone = !matches!(what, Do::Whisper | Do::Tavern);
        off.or_else(|| (asks_zone && !free).then(|| w(W::UiPeopleWhyWait).to_string()))
    }
}

/// A list of names with their notes: the name picked in it stays lit; the name picked now.
fn names<C: Canvas>(
    ui: &mut Ui<'_, C>,
    id: ui::Id,
    r: Rect,
    list: &Names,
    picked: &mut Option<String>,
) {
    let was = picked
        .as_ref()
        .and_then(|p| list.who.iter().position(|n| n == p))
        .unwrap_or(NONE);
    let mut at = was;
    ui.row_keys(list.who.iter().map(String::as_str));
    ui.row_faces(list.faces.iter().cloned());
    ui.list_marked(id, r, &[0.0, 0.5], &list.rows, &list.marks, &mut at);
    if at != was {
        *picked = list.who.get(at).cloned();
    }
}

/// The page into `r`: what was pressed.
fn draw<C: Canvas>(
    ui: &mut Ui<'_, C>,
    r: Rect,
    v: &View,
    picked: &mut Option<String>,
) -> Option<Do> {
    let s = ui.scale;
    let gap = 5.0 * s;
    let (line, h) = (ui.line(), ui.button_height());
    let mut pressed = None;
    let mut button = |ui: &mut Ui<'_, C>, id, at, key: W, what| {
        if ui.button_or(id, at, w(key), v.why(what)) {
            pressed = Some(what);
        }
    };
    let mut col = Column::new(r, gap);
    let top = col.take(line + gap + ui.face_list_height(NEAR_ROWS));
    let mut cols = Row::new(top, 14.0 * s);
    let mut left = Column::new(cols.take(PARTY_WIDE * s), gap);
    let head = left.take(line);
    heading(ui, head, w(W::UiPeopleInParty));
    if v.lead {
        let words = w(W::UiPeopleYouLead);
        let x = head.x + head.w - ui.measure(Style::Text, words);
        ui.text(Style::Text, Ink::Dim, x, head.y, words);
    }
    let place = left.take(ui.face_list_height(PARTY_ROWS));
    if v.party.who.is_empty() {
        let inner = ui.inset(place);
        ui.paragraph(inner, ui::FAINT, w(W::UiPeopleHowParty));
    } else {
        names(ui, id!("people.party"), place, &v.party, picked);
    }
    let mut tavern = left.take_bottom(h);
    tavern.w = PARTY_WIDE * s;
    let leave = left.take_bottom(h);
    button(ui, id!("people.leave"), leave, W::UiPeopleLeave, Do::Leave);
    button(
        ui,
        id!("people.tavern"),
        tavern,
        W::UiPeopleTavern,
        Do::Tavern,
    );

    let mut right = Column::new(cols.rest(), gap);
    heading(ui, right.take(line), w(W::UiPeopleHere));
    let place = right.take(ui.face_list_height(NEAR_ROWS));
    if v.near.who.is_empty() {
        let inner = ui.inset(place);
        ui.paragraph(inner, ui::FAINT, w(W::UiPeopleNobody));
    } else {
        names(ui, id!("people.near"), place, &v.near, picked);
    }
    let said = col.take(2.0 * line);
    if !v.said.0.is_empty() {
        ui.paragraph(said, v.said.1, &v.said.0);
    }
    let keys = [
        (id!("people.invite"), W::UiPeopleInvite, Do::Invite),
        (id!("people.join"), W::UiPeopleJoin, Do::Join),
        (id!("people.decline"), W::UiPeopleDecline, Do::Decline),
        (id!("people.trade"), W::UiPeopleTrade, Do::Trade),
        (id!("people.whisper"), W::UiPeopleWhisper, Do::Whisper),
        (id!("people.remove"), W::UiPeopleRemove, Do::Remove),
    ];
    let cells = Row::new(col.take(h), gap).split(keys.len());
    for ((id, key, what), at) in keys.into_iter().zip(cells) {
        button(ui, id, at, key, what);
    }
    pressed
}

impl People {
    /// The players whose rows the page keeps: whoever is new is added at the end, and the
    /// row of whoever left stays. Nothing slides under the pointer. Who keeps a stall is a
    /// merchant and no row of this list, unless they ask something of this player.
    fn keep_rows(&mut self, me: &str, social: &Social, here: &[Here]) {
        let mut others: Vec<&str> = here
            .iter()
            .filter(|h| !h.sells)
            .map(|h| h.name.as_str())
            .collect();
        others.sort_unstable();
        let asking = social.asks.iter().map(|a| a.from.as_str());
        for who in asking.chain(others) {
            if !same(who, me) && !self.rows.iter().any(|r| r == who) {
                self.rows.push(who.to_string());
            }
        }
    }

    fn people_view(&self, known: &Known<'_>, account: bool, word: Option<&str>) -> View {
        let listed = |who: Vec<String>| Names {
            faces: who.iter().map(|who| face_in(known.here, who)).collect(),
            rows: who
                .iter()
                .map(|who| vec![who.clone(), known.note(who)])
                .collect(),
            // Who asks something is waiting: the row calls for a look.
            marks: who
                .iter()
                .map(
                    |who| match known.asks(who, false) || known.asks(who, true) {
                        true => RowMark::Marked,
                        false => RowMark::Plain,
                    },
                )
                .collect(),
            who,
        };
        let social = known.social;
        let party = social
            .party
            .iter()
            .filter(|m| !same(m, known.me))
            .cloned()
            .collect();
        let near = self
            .rows
            .iter()
            .filter(|who| !social.in_party(who))
            .cloned()
            .collect();
        // The zone takes one of these a second: a button is off for that long.
        let free = social
            .asked
            .is_none_or(|at| self.now.saturating_duration_since(at) > ZONE_GAP);
        let who = self.picked.as_deref();
        let off = [
            Do::Invite,
            Do::Join,
            Do::Decline,
            Do::Trade,
            Do::Whisper,
            Do::Remove,
            Do::Leave,
            Do::Tavern,
        ]
        .map(|what| (what, known.off(what, who, free, account)));
        // What the zone answered to the last button is said here too: the page may lie
        // over the lines of the chat.
        let said = match word {
            Some(word) if self.notice.is_empty() => (goods::heard(word), ui::TEXT),
            _ => self.said(),
        };
        View {
            party: listed(party),
            near: listed(near),
            lead: social.leads(known.me),
            said,
            off: off.into(),
        }
    }

    pub(super) fn people_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<&dyn HubApi>,
        me: &str,
        social: &mut Social,
        here: &[Here],
        word: Option<&str>,
    ) -> PeopleAction {
        self.keep_rows(me, social, here);
        let known = Known { me, social, here };
        let v = self.people_view(&known, hub.is_some(), word);
        let mut picked = self.picked.clone();
        let wide = endless(WIDE * ui.scale);
        let size = ui.dry_run(|ui| {
            draw(ui, wide, &v, &mut picked.clone());
        });
        let title = (Style::Title, w(W::UiPeopleTitle));
        let window = ui.window(&id!("people"), around(ui, size), title, &[], &mut 0);
        ui.focus_default(&id!("people.near"));
        let pressed = draw(ui, window.inner, &v, &mut picked);
        self.picked = picked;
        if window.closed {
            return PeopleAction::Close;
        }
        match pressed {
            Some(what) => self.people_do(what, hub, social, here),
            None => PeopleAction::None,
        }
    }

    /// A button was pressed: what is said to the zone, or done here.
    fn people_do(
        &mut self,
        what: Do,
        hub: Option<&dyn HubApi>,
        social: &mut Social,
        here: &[Here],
    ) -> PeopleAction {
        let who = self.picked.clone().unwrap_or_default();
        let say = match what {
            Do::Invite => FromClient::PartyInvite { name: who },
            Do::Join => FromClient::PartyAnswer {
                from: who,
                join: true,
            },
            Do::Decline => {
                // (A join is answered by the party itself, which takes every invitation
                // with it; one the zone refused is still there to answer.)
                social.answered(&who, false);
                FromClient::PartyAnswer {
                    from: who,
                    join: false,
                }
            }
            Do::Remove => FromClient::PartyRemove { name: who },
            Do::Leave => FromClient::PartyLeave,
            Do::Trade => {
                // A trade is asked of somebody who stands near; asking back opens it.
                let Some(near) = here.iter().find(|h| h.name == who) else {
                    return PeopleAction::None;
                };
                social.answered(&who, true);
                FromClient::TradeAsk { with: near.body }
            }
            // (A name is one word after `/w`: what is between its letters is left out.)
            Do::Whisper => return PeopleAction::Whisper(who.replace(' ', "")),
            Do::Tavern => {
                if let Some(hub) = hub {
                    self.page = Page::Tavern;
                    self.notice.clear();
                    self.tavern = Tavern::default();
                    self.read_tavern(hub);
                }
                return PeopleAction::None;
            }
        };
        social.asked = Some(self.now);
        self.notice.clear();
        PeopleAction::Zone(say)
    }
}
