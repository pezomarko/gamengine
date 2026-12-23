use super::*;

impl People {
    pub(super) fn people_page<C: Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        hub: Option<&dyn HubApi>,
        me: &str,
        social: &mut Social,
        here: &[Here],
        word: Option<&str>,
    ) -> PeopleAction {
        // The rows keep their places while the page is up: whoever is new is added at the
        // end, and the row of whoever left stays. Nothing slides under the pointer.
        let mut wanted: Vec<&str> = social
            .party
            .iter()
            .map(String::as_str)
            .filter(|m| !same(m, me))
            .collect();
        wanted.extend(social.asks.iter().map(|a| a.from.as_str()));
        let mut others: Vec<&str> = here.iter().map(|h| h.name.as_str()).collect();
        others.sort_unstable();
        wanted.extend(others);
        for who in wanted {
            if !self.rows.iter().any(|r| r == who) {
                self.rows.push(who.to_string());
            }
        }
        let body = |who: &str| here.iter().find(|h| h.name == who);
        let asks = |who: &str, trade: bool| {
            social
                .asks
                .iter()
                .find(|a| a.from == who && a.trade.is_some() == trade)
        };
        let rows: Vec<Vec<String>> = self
            .rows
            .iter()
            .map(|who| {
                let mut notes: Vec<&str> = Vec::new();
                if social.leads(who) {
                    notes.push("leads");
                } else if social.in_party(who) {
                    notes.push("party");
                }
                if asks(who, false).is_some() {
                    notes.push("invites you");
                }
                if asks(who, true).is_some() {
                    notes.push("asks to trade");
                }
                if body(who).is_none() {
                    // Of the party and not here; asking from another zone; or was here
                    // while this page has been up, and left.
                    notes.push(if social.in_party(who) {
                        "away"
                    } else if asks(who, false).is_some() {
                        "elsewhere"
                    } else {
                        "gone"
                    });
                }
                vec![who.clone(), notes.join(", ")]
            })
            .collect();

        let s = ui.scale;
        let gap = 5.0 * s;
        let line = ui.line();
        let h = ui.button_height();
        let list = ui.list_height(10);
        let inner = line + gap + list + gap + 2.0 * line + gap + h + gap + h;
        let panel = Rect::centred(ui.size(), PANEL_UNITS * s, ui.panel_height(inner, true));
        let inner = ui.panel(panel, "people");
        let mut col = Column::new(inner, gap);
        let top = col.take(line);
        let party = if social.party.is_empty() {
            "you are in no party".to_string()
        } else {
            format!("your party: {}", social.party.join(", "))
        };
        ui.label(top.x, top.y, top.w, ui::FAINT, &party);
        ui.focus_default(&id!("people.row"));
        ui.row_keys(self.rows.iter().map(String::as_str));
        ui.list(
            id!("people.row"),
            col.take(list),
            &[0.0, 0.36],
            &rows,
            &mut self.picked,
        );
        // What the zone answered to the last button is said here too: the page may lie
        // over the lines of the chat.
        let said = col.take(2.0 * line);
        match word {
            Some(word) if self.notice.is_empty() => {
                ui.paragraph(said, ui::TEXT, word);
            }
            _ => self.notice_lines(ui, said),
        }

        let picked = self.rows.get(self.picked).cloned();
        let who = picked.as_deref();
        let in_party = !social.party.is_empty();
        let i_lead = social.leads(me);
        // The zone takes one of these a second: a button is off for that long.
        let free = social
            .asked
            .is_none_or(|at| self.now.saturating_duration_since(at) > ZONE_GAP);
        let present = who.and_then(body);
        let member = who.is_some_and(|w| social.in_party(w));
        let invites = who.is_some_and(|w| asks(w, false).is_some());
        let may_invite = present.is_some() && !member && (!in_party || i_lead);

        let first = ui.buttons(
            col.take(h),
            &["Invite", "Join", "Decline", "Remove", "Leave"],
        );
        let second = ui.buttons(col.take(h), &["Trade", "Whisper", "Tavern", "Close"]);
        let mut say: Option<FromClient> = None;
        if ui.button_if(id!("people.invite"), first[0], "Invite", free && may_invite)
            && let Some(who) = who
        {
            say = Some(FromClient::PartyInvite {
                name: who.to_string(),
            });
        }
        for (at, label, join) in [(first[1], "Join", true), (first[2], "Decline", false)] {
            if ui.button_if(Id::of("people.answer", label), at, label, free && invites)
                && let Some(who) = who
            {
                say = Some(FromClient::PartyAnswer {
                    from: who.to_string(),
                    join,
                });
                // (A join is answered by the party itself, which takes every
                // invitation with it; one the zone refused is still there to answer.)
                if !join {
                    social.answered(who, false);
                }
            }
        }
        if ui.button_if(
            id!("people.remove"),
            first[3],
            "Remove",
            free && member && i_lead,
        ) && let Some(who) = who
        {
            say = Some(FromClient::PartyRemove {
                name: who.to_string(),
            });
        }
        if ui.button_if(id!("people.leave"), first[4], "Leave", free && in_party) {
            say = Some(FromClient::PartyLeave);
        }
        // A trade is asked of somebody who stands near; asking back opens it.
        let near = present.filter(|h| h.near);
        if ui.button_if(
            id!("people.trade"),
            second[0],
            "Trade",
            free && near.is_some() && hub.is_some(),
        ) && let Some(near) = near
        {
            say = Some(FromClient::TradeAsk { with: near.body });
            social.answered(&near.name, true);
        }
        let mut action = PeopleAction::None;
        if ui.button_if(id!("people.whisper"), second[1], "Whisper", who.is_some())
            && let Some(who) = who
        {
            // (A name is one word after `/w`: what is between its letters is left out.)
            action = PeopleAction::Whisper(who.replace(' ', ""));
        }
        if ui.button_if(id!("people.tavern"), second[2], "Tavern", hub.is_some())
            && let Some(hub) = hub
        {
            self.page = Page::Tavern;
            self.notice.clear();
            self.tavern = Tavern::default();
            self.read_tavern(hub);
        }
        if ui.button(id!("people.close"), second[3], "Close") || ui.key(Key::Escape) {
            return PeopleAction::Close;
        }
        if let Some(say) = say {
            social.asked = Some(self.now);
            self.notice.clear();
            return PeopleAction::Zone(say);
        }
        action
    }

    // ---------- a trade ----------
}
