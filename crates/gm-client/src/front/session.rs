use super::*;

impl Front {
    pub(super) fn send(&mut self, step: Step, req: PlayerRequest) {
        self.wait = Some((step, self.hub.call(req)));
    }

    /// The same request again in a moment, `left` more times after this one.
    pub(super) fn again_later(&mut self, step: Step, req: PlayerRequest, left: u32) {
        self.retry = Some((Instant::now() + RETRY_EVERY, step, req, left));
    }

    /// The notice the login screen shows (a browser's page shows it by its own form).
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn notice(&self) -> &str {
        &self.notice
    }

    /// Whether the hub is being asked something.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn busy(&self) -> bool {
        self.wait.is_some() || self.retry.is_some()
    }

    /// The page's form was sent (CLIENT.md 4.1): what the login screen's button does.
    #[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
    pub fn page_login(&mut self, email: String, password: String, register: bool) {
        if self.screen != Screen::Login || self.busy() {
            return;
        }
        self.email = email;
        self.password = password;
        self.sign_in(if register {
            Step::Register
        } else {
            Step::Login
        });
    }

    /// A request a person waits for: the last refusal goes, the screen says it is asking.
    pub(super) fn ask(&mut self, busy: &'static str) {
        self.notice.clear();
        self.busy = busy;
    }

    pub(super) fn sign_in(&mut self, step: Step) {
        let (email, password) = (self.email.trim().to_string(), self.password.clone());
        // Nothing of an earlier session is asked again under this one.
        self.retry = None;
        self.ask(w(W::UiLoginAsking));
        self.send(
            step,
            match step {
                Step::Register => PlayerRequest::Register { email, password },
                _ => PlayerRequest::Login { email, password },
            },
        );
    }

    /// The session requests are made on. (Asked without one, the hub refuses, and that
    /// refusal leads back to the login.)
    pub(super) fn session(&self) -> SessionId {
        self.account
            .as_ref()
            .map_or(SessionId([0; 16]), |a| a.session)
    }

    /// Whether another window or device plays the character picked: the list says it is in
    /// a zone, and not because this client has just left it there; or no zone let go of it
    /// when Play was pressed.
    pub(super) fn picked_elsewhere(&self) -> bool {
        self.characters.get(self.picked).is_some_and(|c| {
            self.elsewhere == Some(c.id) || (!self.left && c.location != LocationSummary::Offline)
        })
    }

    /// Play a character here that another window plays: that one is sent away, and the
    /// entry is asked for once the hub has told its zone.
    pub(super) fn play_here(&mut self, character: CharacterId) {
        self.ask(w(W::UiCharactersTakingOver));
        let session = self.session();
        self.send(
            Step::PlayHere,
            PlayerRequest::PlayHere { session, character },
        );
    }

    pub(super) fn enter(&mut self, character: CharacterId, zone: String) {
        self.ask(w(W::UiLoginWayIn));
        let session = self.session();
        let req = PlayerRequest::Enter {
            session,
            character,
            zone,
        };
        // A person's entry is tried again while the zone left is still saving.
        if self.auto.is_none() {
            let times = if self.left {
                RETRIES
            } else {
                RETRIES_ELSEWHERE
            };
            self.retry = Some((Instant::now(), Step::Enter, req, times));
            self.retry_now();
        } else {
            self.send(Step::Enter, req);
        }
    }

    /// Make the retry that is due.
    pub(super) fn retry_now(&mut self) {
        if self.wait.is_none()
            && let Some((at, step, req, left)) = self.retry.take()
        {
            if Instant::now() < at {
                self.retry = Some((at, step, req, left));
                return;
            }
            // Kept, one try shorter, until its answer says whether it is needed again.
            self.retry = Some((at, step, req.clone(), left));
            self.send(step, req);
        }
    }

    pub(super) fn create(&mut self, name: String, build: BuildChoice) {
        self.ask(w(W::UiLoginAsking));
        let session = self.session();
        self.send(
            Step::Create,
            PlayerRequest::CreateCharacter {
                session,
                name,
                build,
            },
        );
    }

    /// The name being typed, asked about at the hub (CLIENT.md 4.3): once it is sound by
    /// the hub's own rule and has stood unchanged for `NAME_PAUSE`, and never the same
    /// name twice. The answer is kept beside the name it is about; one that comes for a
    /// name since changed is dropped. A hub that is busy, or does not answer, is not asked
    /// about that name again: Begin asks it in earnest.
    pub(super) fn check_name(&mut self) {
        let typed = self.name.trim().to_string();
        if typed != self.check.seen {
            self.check.seen = typed.clone();
            self.check.changed = Some(Instant::now());
        }
        if let Some((asked, pending)) = &self.check.asking
            && let Some(answer) = pending.take()
        {
            let asked = asked.clone();
            self.check.asking = None;
            match answer {
                Ok(PlayerResponse::Name(answer)) => self.check.answered = Some((asked, answer)),
                _ => self.check.unasked = asked,
            }
        }
        let Ok(name) = gm_hub_proto::names::check_name(&typed) else {
            return;
        };
        let known = self
            .check
            .answered
            .as_ref()
            .is_some_and(|(of, _)| *of == name)
            || self.check.unasked == name;
        let rested = self
            .check
            .changed
            .is_none_or(|at| at.elapsed() >= NAME_PAUSE);
        if known || !rested || self.check.asking.is_some() || self.account.is_none() {
            return;
        }
        let session = self.session();
        let pending = self.hub.call(PlayerRequest::NameFree {
            session,
            name: name.clone(),
        });
        self.check.asking = Some((name, pending));
    }

    /// The zone would not have the character, or the connection to it ended: back to the
    /// characters, with the reason.
    pub fn back_to_characters(&mut self, why: &str) {
        self.notice = why.to_string();
        self.entering.clear();
        self.retry = None;
        (self.zones_asked, self.begin) = (None, None);
        // (Sent away because another window plays it now: nobody is saving, it is played.)
        self.left = why != w(W::SaidKickedTakenText);
        self.taking_over = false;
        if self.account.is_some() {
            self.screen = Screen::Characters;
            // Where the character is and how long it played have changed, once the zone
            // has saved it: the list is asked for until nobody is in a zone any more.
            let session = self.session();
            let req = PlayerRequest::Characters { session };
            self.retry = Some((Instant::now(), Step::Characters, req, RETRIES));
            self.retry_now();
        } else {
            self.screen = Screen::Login;
        }
    }

    /// A refusal: on autopilot it ends the program; a person reads it and tries again.
    pub(super) fn refused(&mut self, step: Step, e: RpcError) -> Action {
        log::info!("{step:?} refused: {e}");
        let text = words(step, &e);
        if self.auto.is_some() {
            return Action::Failed(text);
        }
        self.notice = text;
        if e == RpcError::Refused(HubError::Unauthorized) && self.account.take().is_some() {
            // The session ended: whatever else was asked or queued under it is void.
            self.wait = None;
            self.retry = None;
            self.busy = "";
            self.screen = Screen::Login;
            self.characters.clear();
            return Action::Session(None);
        }
        // (An answer that outlived its session changes no screen.)
        if step == Step::Enter && self.account.is_some() {
            self.screen = Screen::Characters;
        }
        // In a browser the page's form holds what was typed; here nothing keeps a
        // password that was refused.
        if cfg!(target_arch = "wasm32") && matches!(step, Step::Register | Step::Login) {
            self.password.clear();
            self.again.clear();
        }
        Action::None
    }

    /// The hub's answer to the request the machine waited on, if it has come.
    pub(super) fn poll(&mut self) -> Action {
        self.zones_came();
        self.retry_now();
        let Some((step, pending)) = &self.wait else {
            return Action::None;
        };
        let step = *step;
        let Some(answer) = pending.take() else {
            return Action::None;
        };
        self.wait = None;
        // What was asked may have to be asked again (see `RETRY_EVERY`).
        let retry = if self.retry.as_ref().is_some_and(|r| r.1 == step) {
            self.retry.take()
        } else {
            None
        };
        let again = match (&retry, &answer) {
            (Some((_, Step::Enter, _, left)), Err(RpcError::Refused(HubError::Busy))) => *left > 0,
            (Some((_, Step::Characters, _, left)), Ok(PlayerResponse::Characters(list))) => {
                *left > 0 && list.iter().any(|c| c.location != LocationSummary::Offline)
            }
            _ => false,
        };
        if again && let Some((_, step, req, left)) = retry {
            if step == Step::Enter && self.taking_over {
                self.busy = w(W::UiCharactersTakingOver);
            } else if step == Step::Enter && self.left {
                self.busy = w(W::UiLoginLeaving);
            }
            self.again_later(step, req, left - 1);
            if step == Step::Enter {
                return Action::None;
            }
        } else if !matches!(self.retry, Some((_, Step::Enter, _, _))) {
            // (An entry asked for while the list was on its way is still to be made.)
            self.busy = "";
        }
        match (step, answer) {
            // On autopilot `--register` means "make the account if it is not there".
            (Step::Register, Err(RpcError::Refused(HubError::Taken))) if self.auto.is_some() => {
                self.sign_in(Step::Login);
                Action::None
            }
            (Step::Register | Step::Login, Ok(PlayerResponse::Session { session, .. })) => {
                let account = Account {
                    session,
                    email: self.email.trim().to_string(),
                };
                // The password has done its work; nothing keeps it.
                self.password.clear();
                self.again.clear();
                if let Some(auto) = &mut self.auto {
                    auto.password.clear();
                }
                self.tab = 0;
                self.account = Some(account.clone());
                self.retry = None;
                self.send(Step::Characters, PlayerRequest::Characters { session });
                Action::Session(Some(account))
            }
            (Step::Characters, Ok(PlayerResponse::Characters(list))) => self.listed(list),
            (Step::Content, Ok(PlayerResponse::Content { pack, .. })) => {
                self.content = Some(pack);
                Action::None
            }
            (Step::Create, Ok(PlayerResponse::Character(c))) => self.created(c),
            (Step::PlayHere, Ok(PlayerResponse::Ok)) => {
                // Its zone was told: from here it is a character that is just leaving one.
                self.elsewhere = None;
                (self.left, self.taking_over) = (true, true);
                if let Some(id) = self.characters.get(self.picked).map(|c| c.id) {
                    self.enter(id, String::new());
                    self.busy = w(W::UiCharactersTakingOver);
                }
                Action::None
            }
            (Step::Enter, Err(RpcError::Refused(HubError::Busy))) if self.auto.is_none() => {
                // Nobody lets go of it: somebody plays it.
                self.elsewhere = self.characters.get(self.picked).map(|c| c.id);
                (self.left, self.taking_over) = (false, false);
                self.screen = Screen::Characters;
                Action::None
            }
            (Step::Enter, Ok(PlayerResponse::Ticket(ticket))) => {
                self.taking_over = false;
                self.entering = ticket.zone.clone();
                self.screen = Screen::Entering;
                self.prefer = self
                    .characters
                    .iter()
                    .find(|c| c.id == ticket.token.payload.character)
                    .map_or_else(String::new, |c| c.name.clone());
                Action::Enter {
                    name: self.prefer.clone(),
                    ticket: Box::new(ticket),
                }
            }
            (step, Ok(_)) => self.refused(step, RpcError::Refused(HubError::Internal)),
            (step, Err(e)) => self.refused(step, e),
        }
    }

    /// The account's characters came (or came again).
    fn listed(&mut self, list: Vec<CharacterSummary>) -> Action {
        // The one that was picked stays picked when the list comes again; the first
        // list picks the character played last.
        let was = self.characters.get(self.picked).map(|c| c.id);
        self.characters = list;
        let at = |found: Option<usize>| found.filter(|_| was.is_some());
        self.picked = at(self.characters.iter().position(|c| Some(c.id) == was))
            .or_else(|| self.characters.iter().position(|c| c.name == self.prefer))
            .unwrap_or(0);
        self.elsewhere = None;
        // The zone this client left has let go, or is not going to be asked about again.
        let away = |c: &CharacterSummary| c.location != LocationSummary::Offline;
        if self.retry.is_none() || !self.characters.iter().any(away) {
            self.left = false;
        }
        match self.auto.clone() {
            Some(auto) if !auto.character.is_empty() => {
                let found = self
                    .characters
                    .iter()
                    .find(|c| c.name == auto.character)
                    .map(|c| c.id);
                match (found, auto.preset) {
                    (Some(id), _) => self.enter(id, auto.zone),
                    (None, Some(preset)) => {
                        self.create(auto.character, BuildChoice::Preset(preset))
                    }
                    (None, None) => {
                        log::info!("no such character: with a build named it is created");
                        return Action::Failed(w(W::UiLoginErrorNoSuchCharacter).into());
                    }
                }
            }
            _ => {
                // From here a person chooses. The first list after the login decides
                // the screen; a list that was asked for again changes none (the person
                // may be naming a new character by then).
                self.auto = None;
                if self.screen == Screen::Login {
                    self.screen = if self.characters.is_empty() {
                        Screen::Create(CreateStep::Body)
                    } else {
                        Screen::Characters
                    };
                }
                self.ask_content();
            }
        }
        Action::None
    }

    /// The hub made the character. Its answer lists what the new character wears
    /// (ECONOMY.md 9.1): it stands in the list armed, should the list ever be shown.
    /// Begin begins (CLIENT.md 4.3): the way in is asked for at once, and the screen that
    /// says so stays up until the body is in the world. A refusal shows the characters,
    /// with the reason.
    fn created(&mut self, c: CharacterSummary) -> Action {
        let (id, zone) = (c.id, self.auto.as_ref().map(|a| a.zone.clone()));
        self.characters.push(c);
        self.picked = self.characters.len() - 1;
        self.name.clear();
        self.check = NameCheck::default();
        match zone {
            // The command line named where to (or nothing: where the hub says).
            Some(zone) => self.enter(id, zone),
            // Begin begins: the way in is asked for at once, by way of the places to
            // begin in when the hub runs several.
            None => {
                self.entering.clear();
                self.screen = Screen::Entering;
                self.play(id);
            }
        }
        Action::None
    }

    /// Ask for the content while it is missing: once a second, when nothing else is being
    /// asked (the first request may have been lost, and without the archetypes nobody
    /// can make a character).
    pub(super) fn ask_content(&mut self) {
        let due = self
            .content_asked
            .is_none_or(|at| at.elapsed() >= RETRY_EVERY);
        if self.content.is_none() && self.wait.is_none() && self.account.is_some() && due {
            self.content_asked = Some(Instant::now());
            let session = self.session();
            self.send(Step::Content, PlayerRequest::Content { session });
        }
    }
}
