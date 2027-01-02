use super::*;
use crate::notice::{HudLayout, Prompt};
use gm_words::{W, find, say, w};

impl App {
    /// A screen has the pointer and the keys: one before the game, or the game menu
    /// (CLIENT.md 6).
    pub(super) fn screen_up(&self) -> bool {
        self.screens.front_up
            || self.screens.menu.is_some()
            || self.screens.bag.is_some()
            || self.screens.smithy.is_some()
            || self.screens.forge.is_some()
            || self.screens.rack.is_some()
            || self.screens.people.is_some()
            || self.screens.gm_up()
            || self.screens.character_page.is_some()
            || self.screens.journey.is_some()
            || self.screens.title.is_some()
            || self.card_up()
    }

    /// The hub and the session and character it is asked about, while one is played.
    pub(super) fn owner(
        &self,
    ) -> Option<(
        &Hub,
        gm_hub_proto::protocol::SessionId,
        gm_hub_proto::protocol::CharacterId,
    )> {
        let playing = self.online.as_ref().is_some_and(|o| o.client.is_some());
        match (
            &self.session.hub,
            &self.session.account,
            self.session.character,
        ) {
            (Some(hub), Some(account), Some(character)) if playing => {
                Some((hub, account.session, character))
            }
            _ => None,
        }
    }

    /// The stall the body stands at (ITEMS.md 5): the nearest one in reach, by the rule
    /// the zone decides a purchase with.
    pub(super) fn stall_in_reach(online: Option<&Online>) -> Option<&StallEntry> {
        let o = online?;
        let c = o.client.as_ref()?;
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        let far = |s: &StallEntry| (Vec3::from(s.pos) - feet).truncate().length_squared();
        o.stalls
            .iter()
            .filter(|s| gm_net::control::stall_in_reach(s.pos, feet.into()))
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// Somebody of `role` nothing hurts (the smith, the trainer: ITEMS.md 6.6) stands within
    /// `reach` of the own body, alive: the rule the zone decides with.
    pub(super) fn npc_in_reach(online: Option<&Online>, role: &str, reach: f32) -> Option<u32> {
        let o = online?;
        let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
        let of_role = |id: &u32| {
            matches!(o.kinds.get(id), Some(BodyKind::Creature { def })
                if pack.creatures.get(*def as usize).is_some_and(|d| d.npc && d.role == role))
        };
        let me = c.mover.mv.origin;
        c.others_at(c.render_tick(0.0))
            .iter()
            .find(|e| e.alive() && of_role(&e.id) && (e.pos - me).length() <= reach)
            .map(|e| e.id)
    }

    /// One of `points` of the map is in the own body's reach, by the stall's rule.
    pub(super) fn in_reach(&self, mut points: impl Iterator<Item = Vec3>) -> bool {
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return false;
        };
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        points.any(|p| gm_net::control::stall_in_reach(p.into(), feet.into()))
    }

    /// A forge of the map (ITEMS.md 6.6) is in the own body's reach.
    pub(super) fn forge_in_reach(&self) -> bool {
        self.in_reach(self.forges.iter().map(|f| f.origin))
    }

    /// Standing by a campfire (SKILLS.md 5): the prompt says how to rest.
    pub(super) fn rest_prompt(&self) -> Option<Prompt> {
        let c = self.online.as_ref()?.client.as_ref()?;
        (!c.mover.seated() && self.in_reach(self.campfires.iter().copied())).then(|| Prompt {
            action: keys::Action::Sit,
            name: String::new(),
            does: w(W::UseCampfire).to_string(),
            why_not: None,
        })
    }

    /// What `E` would do where the body stands, as the prompt lane says it (CLIENT.md
    /// 4.7): the shrine (SKILLS.md 5), a chest or a door (START.md 5, "Doors"), the forge, the smith, then a stall (ITEMS.md 6.6).
    pub(super) fn use_prompt(&self) -> Option<Prompt> {
        let at = |name: &str, does: String| Prompt {
            action: keys::Action::Use,
            name: name.to_string(),
            does,
            why_not: None,
        };
        if self.in_reach(self.shrines.iter().copied()) {
            let name = crate::words::place("shrine").0;
            return Some(at(name, w(W::UseShrine).to_string()));
        }
        if let Some((_, prompt)) = self.fixture_prompt() {
            return Some(prompt);
        }
        self.session.hub.as_ref()?;
        if let Some((_, key)) = self.take_in_reach() {
            let word = |field| find("quest", &key, field).unwrap_or_default();
            return Some(at(word("at"), word("take").to_string()));
        }
        if let Some(does) = self.altar_first() {
            return Some(at("", w(does).to_string()));
        }
        if self.rack_in_reach() {
            return Some(at("", w(W::UseRack).to_string()));
        }
        if self.forge_in_reach() {
            let does = w(W::PersonForgePrompt).to_string();
            return Some(at(w(W::PersonForgeName), does));
        }
        if Self::npc_in_reach(self.online.as_ref(), "smith", NPC_REACH).is_some() {
            let does = w(W::PersonSmithPrompt).to_string();
            return Some(at(w(W::PersonSmithName), does));
        }
        if let Some((_, role)) = self.speaker_in_reach(None) {
            let word = |field| find("person", &role, field).unwrap_or_default();
            return Some(at(word("name"), word("prompt").to_string()));
        }
        if let Some(way) = self.way_in_reach() {
            let home = self.online.as_ref().and_then(|o| o.home.as_deref());
            return Some(Self::way_prompt(way.as_deref(), home));
        }
        // (A stall's sentence names whose it is: it needs no name before it.)
        Self::stall_in_reach(self.online.as_ref())
            .map(|s| at("", say(W::UseStall, &[("name", s.owner.as_str().into())])))
    }

    /// A place where the thing of a quest heard on this client is taken, open and not taken
    /// yet, in the own body's reach by the stall's rule (START.md 5, "Taking a thing at a
    /// place"; TB-309): the map's `gm_goal` of its place, by its number, and the quest's key.
    fn take_in_reach(&self) -> Option<(u8, String)> {
        let o = self.online.as_ref()?;
        let (c, pack, j) = (
            o.client.as_ref()?,
            o.pack.as_ref()?,
            o.hud.journey.as_ref()?,
        );
        let goals = &self.hud_kept.marks.goals;
        let heard = |k: &str| (self.settings.taught).had(&self.opts.name, &crate::quests::heard(k));
        pack.quests.iter().filter(|q| heard(&q.key)).find_map(|q| {
            let place = crate::quests::to_take(pack, &c.sheet, &j.passed, q)?;
            let reach = |g: &&gm_bsp::Goal| g.key == place && self.in_reach([g.origin].into_iter());
            let i = goals.iter().position(|g| reach(&g))?;
            Some((i as u8, q.key.clone()))
        })
    }

    /// What `E` does at an altar in reach, where the altar comes before a person: always, but
    /// while it would refuse the Rite for a stage before it and a person who speaks stands in
    /// reach (Sveti Ćiril at the church's), who is asked instead (START.md 3.2, TB-294).
    fn altar_first(&self) -> Option<W> {
        let does = self.altar_does()?;
        (!self.rite_early() || self.speaker_in_reach(None).is_none()).then_some(does)
    }

    /// A way out of the zone within the body's reach (CLIENT.md 4.7): a door of the map
    /// (with the zone it leads to) or a signpost (the place its `gm_sign` boards hang on,
    /// with no zone of its own).
    fn way_in_reach(&self) -> Option<Option<String>> {
        let c = self.online.as_ref()?.client.as_ref()?;
        let feet = c.mover.mv.origin + Vec3::Z * Hull::Player.mins().z;
        match self.bsp.door_at(feet) {
            Some(door) => Some(Some(door.to)),
            None => self
                .in_reach(self.bsp.signs().into_iter().map(|sign| sign.origin))
                .then_some(None),
        }
    }

    /// The prompt at a way out: the key that takes it, and what it does (the sentence
    /// names where it leads). The door to the Town takes one home to where its journey
    /// began (HUB.md 3.12), so it names that place when this connection knows it
    /// (`home`, CLIENT.md 4.2): "Back to Monastery Valley" for one from the valley.
    fn way_prompt(to: Option<&str>, home: Option<&str>) -> Prompt {
        let does = match (to, home) {
            (Some("dungeon"), _) => w(W::UseDoorDungeon).to_string(),
            (Some("arena"), _) => w(W::UseDoorArena).to_string(),
            (Some("town"), Some(home)) => {
                let the = crate::words::place(home).1;
                say(W::UseDoorHome, &[("place", the.into())])
            }
            (Some("town"), None) => w(W::UseDoorTown).to_string(),
            _ => w(W::UseSignpost).to_string(),
        };
        Prompt {
            action: keys::Action::Use,
            name: String::new(),
            does,
            why_not: None,
        }
    }

    /// `E` at a door (CLIENT.md 4.7): through it, and no list first. When the zone lets
    /// nobody through it says why (`FromZone::TravelRefused`).
    fn go_through(&mut self, to: String) {
        if let Some(o) = &mut self.online {
            o.net.send_control(FromClient::Travel(to));
        }
    }

    /// The card of the ways out (CLIENT.md 4.7), as `E` at a signpost opens it; `want` is the
    /// zone the journey's card asked for.
    pub(super) fn open_ways(&mut self, want: Option<String>) {
        if let Some((hub, session, _)) = self.owner() {
            self.screens.menu = Some(GameMenu::at_sign(hub, session, want));
            self.release_keys();
        }
    }

    /// The zone refused a travel (`FromZone::TravelRefused`): said in the card that
    /// asked for it; false when no card did.
    pub(super) fn travel_refused(&mut self, reason: &str) -> bool {
        self.screens
            .menu
            .as_mut()
            .is_some_and(|menu| menu.travel.refused(reason))
    }

    /// `E`: the shrine, the chest or the door, the forge, the smith or the stall the body stands at.
    pub(super) fn open_use(&mut self) {
        if self.in_reach(self.shrines.iter().copied()) {
            if let Some(o) = &mut self.online {
                o.net.send_control(FromClient::Shrine);
            }
            self.screens.lessons.washed();
        } else if let Some((fixture, _)) = self.fixture_prompt() {
            self.use_fixture(fixture);
        } else if let Some((place, _)) = self.take_in_reach() {
            if let Some(o) = &mut self.online {
                o.net.send_control(FromClient::Take { place });
            }
        } else if self.altar_first().is_some() {
            self.ask_altar();
        } else if self.rack_in_reach() && self.owner().is_some() {
            self.look_at_rack();
        } else if self.forge_in_reach() {
            self.open_forge();
        } else if let Some(smith) = Self::npc_in_reach(self.online.as_ref(), "smith", NPC_REACH) {
            self.open_smithy(smith);
        } else if let Some((who, role)) = self.speaker_in_reach(None) {
            self.speak(who, &role);
        } else if let Some(way) = self.way_in_reach() {
            match way {
                Some(door) => self.go_through(door),
                None => self.open_ways(None),
            }
        } else {
            self.open_stall();
        }
    }

    pub(super) fn speak_to(&mut self, who: u32) {
        if Self::npc_in_reach(self.online.as_ref(), "smith", NPC_REACH) == Some(who) {
            self.open_smithy(who);
        } else if let Some((id, role)) = self.speaker_in_reach(Some(who)) {
            self.speak(id, &role);
        }
    }

    /// Somebody of the place who speaks and keeps no shop (W6 3: a role with a `hello`
    /// line) within the smith's reach of the own body, alive: its id and its role. Of
    /// several, the one the body faces, else the nearest (`one_faced`); `who` asks for that
    /// one alone (a click on him). The prompt, `E` and a click go through here, and agree.
    fn speaker_in_reach(&self, who: Option<u32>) -> Option<(u32, String)> {
        let o = self.online.as_ref()?;
        let (c, pack) = (o.client.as_ref()?, o.pack.as_ref()?);
        let me = c.mover.mv.origin;
        // (A giver of questions speaks by the pack's table: brother Toma has no greeting.)
        let speaks = |role: &str| {
            let line = |field| find("person", role, field).is_some_and(|l| !l.is_empty());
            line("hello") || line("hello_shut") || crate::quests::gives(pack, role)
        };
        let near = c.others_at(c.render_tick(0.0));
        let speakers = near
            .iter()
            .filter(|e| e.alive() && (e.pos - me).length() <= NPC_REACH)
            .filter(|e| who.is_none_or(|w| w == e.id))
            .filter_map(|e| {
                let Some(BodyKind::Creature { def }) = o.kinds.get(&e.id) else {
                    return None;
                };
                let d = pack.creatures.get(*def as usize)?;
                (d.npc && speaks(&d.role)).then(|| (e.pos, (e.id, d.role.clone())))
            });
        one_faced(me, c.mover.yaw, speakers)
    }

    /// `E` at a person who speaks (WORLD.md 16, "A person who speaks"): its `hello` over its
    /// head, as long as a teacher's line stands; a watchman's by whether the gate nearest
    /// him is open to the character (`hello_open`, `hello_shut`; with no gate on the land,
    /// open once it is bound). A giver of questions says his next (START.md 5, "What
    /// brother Toma says"), and one he asks is heard on this client from then on. The zone
    /// is told whom the player spoke to, whoever it is: a quest's deed is the zone's to judge
    /// (START.md 5, "Speaking to people").
    fn speak(&mut self, who: u32, role: &str) {
        let gates = self.land.as_ref().map_or(&[][..], |l| l.world.gates());
        let Some(o) = &mut self.online else {
            return;
        };
        o.net.send_control(FromClient::Talk { to: who });
        o.hud.spoke = None;
        let (Some(c), Some(j)) = (&o.client, &o.hud.journey) else {
            return;
        };
        if let Some(pack) = o.pack.as_ref().filter(|p| crate::quests::gives(p, role)) {
            let talk = crate::quests::talk(&mut o.hud.talks, role);
            let (line, asked) = talk.speak(pack, &c.sheet, &j.passed, role);
            if let Some(key) = asked {
                let mark = crate::quests::heard(&key);
                self.settings.taught.learn(&self.opts.name, &mark);
                crate::quests::now_on(&mut o.hud.asked, key);
                o.hud.spoke = Some(role.to_string());
            }
            o.hud.said = Some((who, line, Instant::now()));
            return;
        }
        let near = c.others_at(c.render_tick(0.0));
        let Some(at) = near.iter().find(|e| e.id == who).map(|e| e.pos) else {
            return;
        };
        let far = |g: &&gm_land::gate::Gate| (g.bar.mins + g.bar.maxs).distance(at * 2.0);
        let gate = gates.iter().min_by(|a, b| far(a).total_cmp(&far(b)));
        let open = gate.map_or(j.bound, |g| !g.shut_to(&j.passed, j.bound));
        let field = if open { "hello_open" } else { "hello_shut" };
        let line = find("person", role, field).or_else(|| find("person", role, "hello"));
        o.hud.said = line.map(|line| (who, line.to_string(), Instant::now()));
    }

    /// The smith's wares (ITEMS.md 6.6): of the smith with this entity id.
    pub(super) fn open_smithy(&mut self, smith: u32) {
        let manifest = self.content.manifest.as_ref();
        let face = self.online.as_ref();
        let face = face.and_then(|o| face_of(o, manifest, smith));
        match self.owner() {
            Some((hub, session, character)) => {
                let mut smithy = Smithy::open(hub, session, character, Instant::now());
                smithy.face = face;
                self.screens.smithy = Some(smithy);
                self.screens.menu = None;
                self.release_keys();
            }
            None => log::info!("there is nothing to buy without a hub"),
        }
    }

    /// The forge (ITEMS.md 6.6).
    pub(super) fn open_forge(&mut self) {
        match self.owner() {
            Some((hub, session, character)) => {
                self.screens.forge = Some(Forge::open(hub, session, character, Instant::now()));
                self.screens.menu = None;
                self.release_keys();
            }
            None => log::info!("there is nothing to forge without a hub"),
        }
    }

    /// What the smith's shop asked for: a buy is said to the zone (ITEMS.md 6.6).
    pub(super) fn smithy_act(&mut self, action: SmithyAction) {
        match action {
            SmithyAction::None => {}
            SmithyAction::Close => self.screens.smithy = None,
            SmithyAction::Buy { material, price } => {
                if let Some(o) = &mut self.online {
                    o.net.send_control(FromClient::SmithBuy { material, price });
                }
            }
            SmithyAction::Infuse { fee } => {
                if let Some(o) = &mut self.online {
                    o.net.send_control(FromClient::Infuse { fee });
                }
            }
        }
    }

    /// What the forge asked for: a craft is said to the zone (ITEMS.md 6.6).
    pub(super) fn forge_act(&mut self, action: ForgeAction) {
        match action {
            ForgeAction::None => {}
            ForgeAction::Close => self.screens.forge = None,
            ForgeAction::Forge {
                template,
                components,
                fee,
            } => {
                if let Some(o) = &mut self.online {
                    o.net.send_control(FromClient::Forge {
                        template,
                        components,
                        fee,
                    });
                }
            }
        }
    }

    /// `I`: the inventory of the character being played, in its own window; with it up
    /// already, shown or hidden. Beside my character's window it stays the keeper of
    /// what is worn while that is up (CLIENT.md 4.5).
    pub(super) fn open_inventory(&mut self) {
        // At a stall the inventory stands beside what is for sale: `I` shows or hides it
        // there, and the stall stays.
        if let Some(bag) = &mut self.screens.bag
            && bag.page == crate::bag::Page::Stall
        {
            bag.show_or_hide();
            return;
        }
        if let Some(bag) = &mut self.screens.bag
            && bag.page == crate::bag::Page::Inventory
        {
            bag.show_grid = !bag.show_grid;
            if !bag.show_grid && self.screens.character_page.is_none() {
                self.screens.bag = None;
            }
            return;
        }
        match self.owner() {
            Some((hub, session, character)) => {
                self.screens.bag = Some(Bag::inventory(hub, session, character, Instant::now()));
                self.screens.menu = None;
                self.release_keys();
            }
            None => log::info!("there is no inventory without a hub"),
        }
    }

    /// `O`: my character's window on its gear (CLIENT.md 4.5): what the body wears, with
    /// the places at its sides.
    pub(super) fn open_equipment(&mut self) {
        self.open_sheet_on(Tab::Gear);
    }

    /// `C`: my character's window on its build: points, elements, control style.
    pub(super) fn open_sheet(&mut self) {
        self.open_sheet_on(Tab::Me);
    }

    /// `P`: the people here and of the party. (Without a hub there are no parties, and
    /// the zone says so to whoever asks.)
    pub(super) fn open_people(&mut self) {
        if !self.online.as_ref().is_some_and(|o| o.client.is_some()) {
            return;
        }
        // (Without a hub the page still says who is here; it asks the hub nothing.)
        let nobody = (gm_hub_proto::protocol::SessionId([0; 16]), 0);
        let (session, character) = self.owner().map_or(nobody, |(_, s, c)| (s, c));
        self.screens.people = Some(People::here(session, character, Instant::now()));
        self.screens.menu = None;
        self.screens.bag = None;
        self.screens.character_page = None;
        self.release_keys();
    }

    /// `K`: my character's window on its skills (CLIENT.md 4.5).
    pub(super) fn open_character(&mut self) {
        self.open_sheet_on(Tab::Skills);
    }

    /// `G`: the game master's page (GM.md 4), for a character the zone granted it to.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn open_gm(&mut self) {
        let Some(o) = &self.online else { return };
        if o.client.is_none() {
            return;
        }
        if !o.gm {
            log::info!("the zone did not make this character a game master");
            return;
        }
        self.screens.gm_page = Some(GmPage::default());
        self.screens.menu = None;
        self.screens.bag = None;
        self.screens.people = None;
        self.screens.character_page = None;
        self.release_keys();
    }

    /// What the game master's page asked for: the zone is asked, and answers.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn gm_act(&mut self, action: GmAction) {
        match action {
            GmAction::None => {}
            GmAction::Close => self.screens.gm_page = None,
            GmAction::Send(op) => {
                if let Some(o) = &mut self.online {
                    o.gm_note = w(W::UiGmAsked).into();
                    o.net.send_control(FromClient::Gm(op));
                }
            }
        }
    }

    /// What the page of people asked for.
    pub(super) fn people_act(&mut self, action: PeopleAction) {
        match action {
            PeopleAction::None => {}
            PeopleAction::Close => self.screens.people = None,
            PeopleAction::Zone(say) => {
                if let Some(o) = &mut self.online {
                    o.net.send_control(say);
                }
            }
            PeopleAction::Whisper(name) => {
                self.screens.people = None;
                self.screens.chat.open_with(format!("/w {name} "));
            }
        }
    }

    /// `E`: what the stall the body stands at has for sale.
    pub(super) fn open_stall(&mut self) {
        let near = Self::stall_in_reach(self.online.as_ref());
        let Some((id, owner)) = near.map(|s| (s.id, s.owner.clone())) else {
            return;
        };
        let face = self.online.as_ref().zip(near);
        let face = face.and_then(|(o, s)| face_of_keeper(o, self.content.manifest.as_ref(), s));
        match self.owner() {
            Some((hub, session, character)) => {
                let now = Instant::now();
                let stall = Bag::stall(hub, session, character, id, &owner, now);
                self.screens.bag = Some(stall.kept_by(face));
                self.screens.character_page = None;
                self.screens.menu = None;
                self.release_keys();
            }
            None => log::info!("there is nothing to look at without a hub"),
        }
    }

    /// The keys are the toolkit's: a screen is up, or the chat line is open.
    pub(super) fn capturing(&self) -> bool {
        self.screen_up() || self.screens.chat.open
    }

    /// Whether the game would hold the pointer for mouse look if it had the window.
    /// The character plays the RPG mode (MODES.md 5): the pointer is free, the camera
    /// turns while the secondary button is held.
    pub(super) fn rpg_mode(&self) -> bool {
        self.online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .is_some_and(|c| c.sheet.kit.mode == gm_core::vocab::Mode::Rpg)
    }

    pub(super) fn wants_pointer(&self) -> bool {
        !self.rpg_mode()
            && !self.screen_up()
            && self.opts.bench_frames.is_none()
            && self.opts.script.is_none()
            && self.opts.replay.is_none()
    }

    /// A person is at the client: when a zone's connection ends, the characters are shown
    /// again. A client on autopilot or joined directly ends with its connection.
    pub(super) fn returns_to_screens(&self) -> bool {
        self.screens
            .front
            .as_ref()
            .is_some_and(|f| !f.on_autopilot())
    }

    /// A key the screens act on was pressed, by a person or by a script (CLIENT.md 6).
    pub(super) fn ui_key(&mut self, key: Key) {
        // While a scene is watched no key opens anything; Escape leaves the watching.
        if self.screens.moments.watching() {
            if key == Key::Escape {
                self.scene_leave();
            }
            return;
        }
        if key == Key::Controls {
            self.open_controls();
            return;
        }
        // A card stands alone over the windows (4.8): what is under it hears nothing.
        if self.card_up() {
            self.screen_key_press(key);
            return;
        }
        // The keys of my character's window and of the inventory while one of them is
        // up (CLIENT.md 4.5): each shows, turns to or hides its own.
        let inventory = self
            .screens
            .bag
            .as_ref()
            .is_some_and(|b| b.page == crate::bag::Page::Inventory);
        if matches!(
            key,
            Key::Inventory | Key::Equipment | Key::Sheet | Key::Character
        ) && (self.screens.character_page.is_some()
            || self.screens.bag.as_ref().is_some_and(|b| b.hears(key)))
            && self.screens.menu.is_none()
        {
            match key {
                Key::Inventory => self.open_inventory(),
                Key::Equipment => self.open_equipment(),
                Key::Character => self.open_character(),
                _ => self.open_sheet(),
            }
            return;
        }
        // The map's key puts it away again, and opens it from the character's windows.
        let mapped =
            inventory || self.screens.character_page.is_some() || self.screens.journey.is_some();
        if key == Key::Journey && mapped && self.screens.menu.is_none() {
            match self.screens.journey.take() {
                Some(_) => {}
                None => self.open_journey_map(None),
            }
            return;
        }
        if self.screens.menu.is_none() && self.screens.people.take_if(|p| p.hears(key)).is_some() {
            return;
        }
        if self.capturing() {
            self.screen_key_press(key);
            return;
        }
        // In the game: Enter opens the chat line, Escape the menu (a replay has the menu too:
        // it is where Quit is).
        match key {
            Key::Enter if self.online.as_ref().is_some_and(|o| o.client.is_some()) => {
                self.screens.chat.open_line();
                self.release_keys();
            }
            // In the RPG mode a waiting cast, then a target, is let go first (MODES.md
            // 5.2, 5.3).
            Key::Escape if self.rpg_mode() && self.rpg.escape() => {}
            Key::Escape if self.opts.bench_frames.is_none() => {
                self.screens.menu = Some(GameMenu::default());
                self.release_keys();
            }
            Key::Tab if self.rpg_mode() => self.rpg_cycle(),
            Key::Inventory => self.open_inventory(),
            Key::Equipment => self.open_equipment(),
            Key::Sheet => self.open_sheet(),
            Key::People => self.open_people(),
            Key::Journey => self.open_journey_map(None),
            Key::Use => self.open_use(),
            #[cfg(not(target_arch = "wasm32"))]
            Key::Gm => self.open_gm(),
            Key::Character => self.open_character(),
            // A script's `F` (CLIENT.md 9): the first item cell, the kit's, as a person's
            // key is (MODES.md 11.3); a frame's press, let go the same frame.
            Key::Kit if self.online.is_some() => {
                let key = keys::first(keys::Action::Item(1), self.style(), self.input.platform());
                if let Some(keys::Input::Key(code)) = key {
                    self.input.just_pressed.insert(code);
                }
            }
            _ => {}
        }
    }

    /// The press of `key` for the screen that is up: as the key, and by the name on its cap
    /// for the thing that has it drawn on it. (Enter's and Escape's are their keys.)
    fn screen_key_press(&mut self, key: Key) {
        let typing = self.typing();
        let input = &mut self.screens.ui_input;
        input.keys.push(key);
        let cap = key.cap();
        if !typing && !cap.is_empty() && !matches!(key, Key::Enter | Key::Escape) {
            input.caps.push(cap.to_string());
        }
    }

    /// `F1`, where a player looks for help: the menu on its page of the keys, wherever the
    /// menu may open, every other window giving way; again, and it is put away. It says and
    /// changes nothing else. (Until 2026-12-25 it asked the zone for another build, which the
    /// zone refused in red everywhere but in the arena.)
    fn open_controls(&mut self) {
        if self.screens.front_up
            || self.screens.title.is_some()
            || self.screens.chat.open
            || self.card_up()
            || self.opts.bench_frames.is_some()
        {
            return;
        }
        match &mut self.screens.menu {
            Some(menu) if menu.page == crate::menu::Page::Keys => self.screens.menu = None,
            Some(menu) => menu.page = crate::menu::Page::Keys,
            None => {
                self.close_windows();
                self.screens.menu = Some(GameMenu::at_controls());
                self.release_keys();
            }
        }
    }

    /// Every window of the game's put away, for the one that takes the frame.
    pub(super) fn close_windows(&mut self) {
        self.screens.journey = None;
        self.screens.menu = None;
        self.screens.bag = None;
        self.screens.smithy = None;
        self.screens.forge = None;
        self.screens.rack = None;
        self.screens.people = None;
        self.screens.character_page = None;
        self.screens.close_gm();
    }

    /// Characters were typed.
    pub(super) fn ui_text(&mut self, text: &str) {
        if self.capturing() {
            self.screens
                .ui_input
                .text
                .extend(text.chars().filter(|c| !c.is_control()));
        }
    }

    /// The left button went down at `at` while a screen is up.
    pub(super) fn ui_press(&mut self, at: (f32, f32), double: bool) {
        self.pointer.cursor = at;
        self.screens.ui_input.pressed = true;
        self.screens.ui_input.down = true;
        self.screens.ui_input.double = double;
    }

    pub(super) fn ui_release(&mut self) {
        self.screens.ui_input.released = true;
        self.screens.ui_input.down = false;
    }

    /// What a person changed is written down; a run that changed nothing leaves the
    /// file alone (CLIENT.md 8).
    pub(super) fn keep_settings(&mut self) {
        if self.settings == self.prefs.kept {
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(path) = &self.prefs.path {
            self.settings.save(path);
        }
        #[cfg(target_arch = "wasm32")]
        self.settings.save();
        self.prefs.kept = self.settings.clone();
    }

    /// What the settings say, done: called when one changes and when the window is ready.
    pub(super) fn apply_settings(&mut self) {
        self.sound
            .set_volume(self.settings.volume, self.settings.mute);
        self.sound.set_ambience(self.settings.ambience);
        self.sound
            .music
            .set_volume(self.settings.music, self.settings.no_music);
        // The world's detail holds from the next map that is built (CONTENT.md 15.2).
        crate::art::set_quality(crate::art::Quality::of(self.settings.world_detail));
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(a) = &self.active {
            let wanted = self
                .settings
                .fullscreen
                .then_some(winit::window::Fullscreen::Borderless(None));
            if a.window.fullscreen().is_some() != wanted.is_some() {
                a.window.set_fullscreen(wanted);
            }
        }
    }

    /// Ctrl+V: what the clipboard holds goes where typing would (CLIENT.md 3). In a browser
    /// the clipboard is the page's, and the page's own form is where a password goes.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn paste(&mut self) {
        /// More than any field takes.
        const MOST: usize = 1024;
        let (tx, rx) = std::sync::mpsc::channel();
        let read = std::thread::Builder::new()
            .name("gm-paste".into())
            .spawn(
                move || match arboard::Clipboard::new().and_then(|mut c| c.get_text()) {
                    Ok(text) => {
                        let _ = tx.send(text.chars().take(MOST).collect());
                    }
                    Err(e) => log::debug!("nothing to paste: {e}"),
                },
            );
        if read.is_ok() {
            self.pointer.pasting = Some(rx);
        }
    }

    /// What a paste brought, typed where the keyboard is now.
    #[cfg(not(target_arch = "wasm32"))]
    pub(super) fn pasted(&mut self) {
        let Some(rx) = &self.pointer.pasting else {
            return;
        };
        match rx.try_recv() {
            Ok(text) => {
                self.pointer.pasting = None;
                self.ui_text(&text);
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => self.pointer.pasting = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    /// What the screens, the menu and the chat line asked for in this frame.
    /// What the inventory or the stall asked for: buying and wearing are said to the
    /// zone (ITEMS.md 5).
    pub(super) fn bag_act(&mut self, action: BagAction) {
        let say = match action {
            BagAction::None => return,
            // The inventory's window is closed; the inventory stays, unseen, while my
            // character's window shows what is worn.
            BagAction::Close => {
                let beside = self.screens.character_page.is_some()
                    && self
                        .screens
                        .bag
                        .as_ref()
                        .is_some_and(|b| b.page == crate::bag::Page::Inventory);
                if !beside {
                    self.screens.bag = None;
                }
                return;
            }
            BagAction::Gear => {
                self.open_sheet_on(Tab::Gear);
                return;
            }
            BagAction::Buy {
                stall,
                listing,
                price,
            } => FromClient::StallBuy {
                stall,
                listing,
                price,
            },
            BagAction::Wear { item } => FromClient::Wear { item },
            BagAction::WearIn { item, place } => FromClient::WearIn { item, place },
            BagAction::TakeOff { item } => FromClient::TakeOff { item },
            BagAction::Use { cell } => {
                self.input.use_asked = self.in_zone().then_some(cell as u8 + 1);
                return;
            }
        };
        if let Some(o) = &mut self.online {
            o.net.send_control(say);
        }
    }

    pub(super) fn act(
        &mut self,
        front: Action,
        menu: MenuAction,
        said: Option<Said>,
        event_loop: &ActiveEventLoop,
    ) {
        if let (Some(said), Some(o)) = (said, &mut self.online) {
            // A line to the zone, to the party or to one character; and the two things
            // the chat line can ask of the party (PARTY.md 5).
            o.net.send_control(match said {
                Said::Say(text) => FromClient::Chat(text),
                Said::Party(text) => FromClient::PartySay(text),
                Said::Whisper { to, text } => FromClient::Whisper { to, text },
                Said::Invite(name) => {
                    o.social.asked = Some(Instant::now());
                    FromClient::PartyInvite { name }
                }
                Said::Leave => {
                    o.social.asked = Some(Instant::now());
                    FromClient::PartyLeave
                }
            });
        }
        match menu {
            MenuAction::None => {}
            MenuAction::Resume => self.screens.menu = None,
            // A row of the menu does what its key does in the game (`keys::screen_key`).
            MenuAction::Open(action) => {
                self.screens.menu = None;
                if let Some(key) = keys::screen_key(action) {
                    self.ui_key(key);
                }
            }
            // The card stays up for the zone's answer: a ticket takes the body away (the
            // card sees the place change and closes), a refusal is said in the card
            // (`travel_refused`).
            MenuAction::Travel(zone) => {
                if let Some(o) = &mut self.online {
                    o.net.send_control(FromClient::Travel(zone));
                }
            }
            MenuAction::Leave => self.leave_zone(""),
            MenuAction::Quit => event_loop.exit(),
            MenuAction::Changed => self.apply_settings(),
            MenuAction::Style(style) => self.ask_style(style),
            // The tap that pressed the button is a gesture the browser still honours.
            MenuAction::PageFullscreen => {
                #[cfg(target_arch = "wasm32")]
                crate::web::tell_page("fullscreen", "toggle");
                self.screens.menu = None;
            }
            MenuAction::PageTitle => {
                #[cfg(target_arch = "wasm32")]
                crate::web::tell_page("title", "");
                self.screens.menu = None;
                self.screens.title = self.screens.walk.take().and_then(|walk| walk.0);
            }
        }
        match front {
            Action::None => {}
            Action::Session(account) => {
                if let Some(hub) = &self.session.hub {
                    hub.set_session(account.as_ref().map(|a| a.session));
                }
                if let Some(a) = &account
                    && self.returns_to_screens()
                {
                    self.settings.email = a.email.clone();
                }
                self.session.account = account;
            }
            Action::Enter { ticket, name } => self.enter_zone(*ticket, name, event_loop),
            Action::CancelEntering => self.hang_up(),
            Action::Quit => event_loop.exit(),
            Action::Failed(why) => self.give_up(event_loop, &why, &why),
        }
    }

    /// What only a page has (CLIENT.md 4.1, WEB.md 3.4): its own form is the login screen,
    /// and the browser gives and takes the pointer as it sees fit.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn page_frame(&mut self) {
        use crate::front::Screen;
        if let Some(front) = &mut self.screens.front {
            let at_login =
                self.screens.front_up && front.screen == Screen::Login && !front.on_autopilot();
            // The form is shown while the login screen is up, with the last refusal.
            let tell = match (at_login, front.busy()) {
                (true, false) => format!("login {}", front.notice()),
                (true, true) => "login-wait ".to_string(),
                (false, _) => "screen ".to_string(),
            };
            if tell != self.web.told {
                // The first time the form is asked for: whose name to fill in (the last
                // account's, CLIENT.md 8), as the native login has it filled in.
                if at_login && !self.settings.email.is_empty() {
                    crate::web::tell_page("account", &self.settings.email);
                }
                if let Some((kind, text)) = tell.split_once(' ') {
                    crate::web::tell_page(kind, text);
                }
                self.web.told = tell;
            }
            if at_login
                && !front.busy()
                && let Some((email, password, register, asks)) = crate::web::take_login()
            {
                self.web.asks_to_save = asks;
                front.page_login(email, password, register);
            }
        }
        if let Some(letters) = crate::web::take_layout() {
            keys::set_layout(&letters);
        }
        self.page_keyboard();
        // The pointer: Escape gives it back to the browser and never reaches the page, so
        // losing it is what Escape is here: the menu opens, or the chat line is dropped.
        let locked = crate::web::pointer_locked();
        if self.pointer.grabbed && !locked {
            let waited = self
                .pointer
                .grab_asked
                .is_none_or(|at| at.elapsed().as_secs_f32() > 0.5);
            if self.web.was_locked {
                self.pointer.grabbed = false;
                if self.screens.chat.open {
                    self.screens.chat.drop_line();
                } else if !self.screen_up() {
                    self.ui_key(Key::Escape);
                }
            } else if waited {
                // It was asked for and never given: the next click asks again.
                self.pointer.grabbed = false;
            }
        }
        // Given later than it was waited for: it is the game's all the same.
        if locked && !self.pointer.grabbed && self.wants_pointer() {
            self.pointer.grabbed = true;
        }
        self.web.was_locked = locked;
    }

    /// The phone's keyboard is the browser's (WEB.md 3.6): the page is told which text
    /// field of the canvas has the keys and what it holds, and where the fields are, so
    /// that a finger on one brings the keyboard up; what the keyboard typed comes back
    /// through the page as the keys and text a keyboard of the window's would have sent.
    #[cfg(target_arch = "wasm32")]
    pub(super) fn page_keyboard(&mut self) {
        for typed in crate::web::take_typed() {
            match typed.strip_prefix('k') {
                Some(name) => {
                    if let Some(key) = Key::parse(name) {
                        self.ui_key(key);
                    }
                }
                None => {
                    if let Some(text) = typed.strip_prefix('t') {
                        self.ui_text(text);
                    }
                }
            }
        }
        let field = if self.capturing() {
            self.screens.ui.typing_in().map(|label| {
                let head = format!("{label}: ");
                self.screens
                    .ui
                    .seen
                    .iter()
                    .filter(|s| s.kind == ui::SeenKind::Field)
                    .find_map(|s| s.text.strip_prefix(&head))
                    .unwrap_or("")
                    .to_string()
            })
        } else {
            None
        };
        if field != self.web.told_field {
            match &field {
                Some(value) => crate::web::tell_page("field", value),
                None => crate::web::tell_page("no-field", ""),
            }
            self.web.told_field = field;
        }
        // The fields' places, for a finger (a mouse needs no keyboard brought up).
        let mut rects = Vec::new();
        if self.pointer.fingers.seen && self.capturing() {
            let dpr = self
                .active
                .as_ref()
                .map_or(1.0, |a| a.window.scale_factor() as f32)
                .max(0.5);
            for s in self
                .screens
                .ui
                .seen
                .iter()
                .filter(|s| s.kind == ui::SeenKind::Field)
            {
                rects.extend([
                    s.rect.x / dpr,
                    s.rect.y / dpr,
                    s.rect.w / dpr,
                    s.rect.h / dpr,
                ]);
            }
        }
        if rects != self.web.told_fields {
            crate::web::tell_fields(&rects);
            self.web.told_fields = rects;
        }
    }

    /// What the script does this frame goes in where a person's events would (CLIENT.md 9).
    /// `false`: the script failed and the program is ending.
    pub(super) fn run_script(&mut self, event_loop: &ActiveEventLoop) -> bool {
        #[cfg(not(target_arch = "wasm32"))]
        if !self.burst_written(event_loop) {
            return false;
        }
        let Some(script) = &mut self.screens.ui_script else {
            return true;
        };
        if !std::mem::take(&mut self.screens.ui_drawn) {
            return true;
        }
        // A picture asked for and not yet taken (a shot, a burst): the lines after it wait
        // for it.
        #[cfg(not(target_arch = "wasm32"))]
        let events = {
            let busy = self.screens.shot.is_some() || self.screens.burst.is_some();
            script.run(
                &self.screens.ui,
                &self.scene.script_seen,
                Instant::now(),
                busy,
            )
        };
        // (The browser's path as it was, to the byte: WEB.md 9.)
        #[cfg(target_arch = "wasm32")]
        let events = match script.step(&self.screens.ui, Instant::now()) {
            Ok(events) => events,
            Err(e) => {
                self.fail(event_loop, &e);
                return false;
            }
        };
        #[cfg(not(target_arch = "wasm32"))]
        let events = match events {
            Ok(events) => events,
            Err(e) => {
                self.fail(event_loop, &e);
                return false;
            }
        };
        for event in events {
            match event {
                crate::script::Event::Press { at, double } => self.ui_press(at, double),
                crate::script::Event::Release => self.ui_release(),
                crate::script::Event::Move(at) => self.pointer.cursor = at,
                crate::script::Event::Text(text) => self.ui_text(&text),
                crate::script::Event::Key(key) => self.ui_key(key),
                crate::script::Event::Say(text) => {
                    #[cfg(not(target_arch = "wasm32"))]
                    println!("ui-script: {text}");
                    #[cfg(target_arch = "wasm32")]
                    crate::web::tell_page("say", &text);
                }
                #[cfg(not(target_arch = "wasm32"))]
                crate::script::Event::Look(yaw, pitch) => {
                    // (A script's hand is one.)
                    let by = (yaw - self.sim.yaw + 540.0).rem_euclid(360.0) - 180.0;
                    let up = pitch - self.sim.pitch;
                    self.screens.lessons.turned(by.abs() + up.abs());
                    self.sim.yaw = yaw.rem_euclid(360.0);
                    self.sim.pitch = pitch.clamp(-89.0, 89.0);
                }
                #[cfg(not(target_arch = "wasm32"))]
                crate::script::Event::Hold(held, down) => self.script_hold(held, down),
                #[cfg(not(target_arch = "wasm32"))]
                crate::script::Event::Fixture(key, state) => self.script_fixture(&key, &state),
                // The frame being made now is the one kept (`App::present`).
                #[cfg(not(target_arch = "wasm32"))]
                crate::script::Event::Shot(name) => {
                    if self.opts.shots.is_none() {
                        self.fail(
                            event_loop,
                            &format!("shot {name}: no --shots DIR was given"),
                        );
                        return false;
                    }
                    self.screens.shot = Some((name, Instant::now()));
                }
                // The frame being made now is the burst's first (`App::present`).
                #[cfg(not(target_arch = "wasm32"))]
                crate::script::Event::Burst(n, name) => {
                    if let Err(e) = self.ask_burst(n, name) {
                        self.fail(event_loop, &e);
                        return false;
                    }
                }
                crate::script::Event::Quit => {
                    log::info!("ui-script: ok");
                    #[cfg(not(target_arch = "wasm32"))]
                    println!("ui-script: ok");
                    #[cfg(target_arch = "wasm32")]
                    {
                        if let Some(o) = &mut self.online {
                            o.net.close();
                        }
                        if let Some(hub) = &self.session.hub {
                            hub.logout();
                        }
                        crate::web::tell_page("done", "ui-script: ok");
                    }
                    event_loop.exit();
                }
            }
        }
        true
    }

    /// A burst asked for (CLIENT.md 9.1): refused without `--shots`, or when its frames
    /// would keep more than `shot::BURST_MOST_BYTES` on the GPU.
    #[cfg(not(target_arch = "wasm32"))]
    fn ask_burst(&mut self, n: u32, name: String) -> Result<(), String> {
        if self.opts.shots.is_none() {
            return Err(format!("shots {n} {name}: no --shots DIR was given"));
        }
        let (w, h) = self
            .active
            .as_ref()
            .map_or((0, 0), |a| (a.config.width, a.config.height));
        let bytes = crate::shot::burst_bytes(n, w, h);
        if bytes > crate::shot::BURST_MOST_BYTES {
            return Err(format!(
                "shots {n} {name}: {n} frames of {w}x{h} would keep {} MiB; a burst keeps {} MiB at most",
                bytes >> 20,
                crate::shot::BURST_MOST_BYTES >> 20
            ));
        }
        self.screens.burst = Some(crate::shot::Taking::Keeping(crate::shot::Burst::new(
            name, n,
        )));
        Ok(())
    }

    /// A burst's pictures written: each is told (`ui-script: shot NAME-01`, as a `shot`'s
    /// is, so that `stage.sh` packs and checks it) and the script goes on. `false`: one
    /// could not be written, and the run ends in an error.
    #[cfg(not(target_arch = "wasm32"))]
    fn burst_written(&mut self, event_loop: &ActiveEventLoop) -> bool {
        let Some(crate::shot::Taking::Writing(w)) = &self.screens.burst else {
            return true;
        };
        let Some(written) = w.done() else {
            return true;
        };
        self.screens.burst = None;
        match written {
            Ok(names) => {
                for name in names {
                    log::info!("shot {name}");
                    println!("ui-script: shot {name}");
                }
                true
            }
            Err(e) => {
                self.fail(event_loop, &format!("shots: {e}"));
                false
            }
        }
    }

    /// The scale the HUD and the screens are drawn at this frame (CLIENT.md 3).
    pub(super) fn ui_scale(&self) -> f32 {
        let size = self.active.as_ref().map_or((1280.0, 720.0), |a| {
            (a.config.width as f32, a.config.height as f32)
        });
        ui::scale_for(size, PANEL_UNITS, self.ui_scale_choice())
    }

    /// The scale asked for: the setting; by the window when it is 0, except on a touch
    /// screen, whose pixels are small under a finger: there by the device's pixel ratio
    /// (CLIENT.md 3, MODES.md 5.6), still never larger than the panels can fit.
    pub(super) fn ui_scale_choice(&self) -> u8 {
        if self.settings.ui_scale != 0 || !self.pointer.fingers.seen {
            return self.settings.ui_scale;
        }
        let dpr = self
            .active
            .as_ref()
            .map_or(1.0, |a| a.window.scale_factor() as f32);
        let touch = ui::touch_scale(dpr);
        match self.active.as_ref() {
            Some(a) if self.screens.front_up => {
                ui::front_scale((a.config.width as f32, a.config.height as f32), touch)
            }
            _ => touch,
        }
    }
}

/// The cosine of how far off the body's way a person may stand and still be the one it faces:
/// 45 degrees to either side.
const FACED: f32 = 0.707;

/// Of the people in reach (where each stands, and what is said of him), the one the body at
/// `me` turned to `yaw` faces (within 45 degrees of its way: the most faced of them), else the
/// nearest (TB-326: the first in the list spoke, and with two in reach that was often the one
/// behind).
fn one_faced<T>(me: Vec3, yaw: f32, near: impl Iterator<Item = (Vec3, T)>) -> Option<T> {
    let way = gm_core::movement::yaw_vectors(yaw).0.truncate();
    let key = |at: Vec3| {
        let to = (at - me).truncate();
        let cos = to.normalize_or_zero().dot(way);
        if cos >= FACED { -cos } else { to.length() }
    };
    let keyed = near.map(|(at, said)| (key(at), said));
    keyed
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, said)| said)
}

/// What a frame draws of the screens (moved from `frame.rs`).
impl App {
    /// The screens, the menu and the chat, over the HUD (CLIENT.md 4 to 6): drawn, and
    /// what they asked for this frame. The renderer and the toolkit's memory are taken
    /// out of `self` for the drawing, so that the screens can ask the client what they
    /// need, and put back after.
    pub(super) fn screens_frame(&mut self, chosen: u8, returns: bool) -> Actions {
        let mut actions = Actions::default();
        let Some(mut a) = self.active.take() else {
            return actions;
        };
        let screen = self.screen_name();
        let mut state = std::mem::take(&mut self.screens.ui);
        let mut input = std::mem::take(&mut self.screens.ui_input);
        input.last_cursor = input.cursor;
        input.cursor = self.pointer.cursor;
        input.time = self.clock.started.elapsed().as_secs_f32();
        state.paperdolls.clear();
        let mut ui = Ui::begin_at(
            &mut a.renderer.hud,
            &mut state,
            &input,
            screen,
            PANEL_UNITS,
            chosen,
        );
        ui.touch = self.pointer.fingers.seen;
        if let Some(title) = &self.screens.title {
            match crate::menu::title(&mut ui, title) {
                Some(true) => {
                    let begun = self.screens.title.take();
                    self.screens.walk = Some(crate::menu::Walk(begun));
                }
                Some(false) => actions.front[1] = Action::Quit,
                None => {}
            }
        } else if self.screens.front_up {
            if let Some(front) = &mut self.screens.front {
                let looks = crate::front::Looks(self.content.manifest.as_ref());
                actions.front = front.frame(&mut ui, looks);
            }
        } else {
            self.game_screens(&mut ui, &mut actions, returns);
        }
        ui.end();
        if std::mem::take(&mut state.presses) > 0 {
            self.sound.play(crate::sound::synth::Cue::Click);
        }
        self.screens.ui_drawn = true;
        self.screens.ui = state;
        // What happened is used up; a button still held is still held.
        self.screens.ui_input = UiInput {
            down: input.down,
            // The pointer stays where it is: the paperdoll turns by how far it moved
            // since last frame, not by where it is.
            cursor: input.cursor,
            ..Default::default()
        };
        self.active = Some(a);
        actions
    }

    /// Which screen is up, by name (the UI scripts and the gates read it).
    pub(super) fn screen_name(&self) -> &'static str {
        match (&self.screens.front, &self.screens.menu, &self.screens.bag) {
            _ if self.screens.title.is_some() => "title",
            (Some(front), _, _) if self.screens.front_up => front.screen.name(),
            _ if self.screens.moments.watching() => "scene",
            // A card stands alone: the windows wait under it.
            _ if self.card_up() => self.card_name().unwrap_or("game"),
            (_, Some(menu), _) => menu.page.name(),
            // (The inventory unseen beside my character's window is not the screen.)
            (_, _, Some(bag)) if bag.show_grid || self.screens.character_page.is_none() => {
                bag.name()
            }
            _ if self.screens.smithy.is_some() => {
                self.screens.smithy.as_ref().map_or("", |s| s.name())
            }
            _ if self.screens.forge.is_some() => {
                self.screens.forge.as_ref().map_or("", |f| f.name())
            }
            _ if self.screens.rack.is_some() => self.screens.rack.as_ref().map_or("", |r| r.name()),
            _ if self.screens.people.is_some() => {
                self.screens.people.as_ref().map_or("", |p| p.page.name())
            }
            #[cfg(not(target_arch = "wasm32"))]
            _ if self.screens.gm_up() => self.screens.gm_page.as_ref().map_or("", |g| g.name()),
            _ if self.screens.character_page.is_some() => self
                .screens
                .character_page
                .as_ref()
                .map_or("", |p| p.name()),
            _ if self.screens.journey.is_some() => {
                self.screens.journey.as_ref().map_or("", |m| m.name())
            }
            _ if self.screens.chat.open => "chat",
            _ => "game",
        }
    }

    /// The screens of the game: the chat line, the inventory or the stall, the people,
    /// the game master's and the character's pages, the menu, or the corner's hints.
    pub(super) fn game_screens<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
        returns: bool,
    ) {
        self.moments_frame();
        if self.scene_drawn(ui) {
            return;
        }
        // A card stands alone over the dimmed world: the chat's plate and whatever window is
        // open wait under it (two plates of one layer would show each other's words).
        if self.card_up() {
            self.notice_lanes(ui);
            return;
        }
        let playing = self.online.as_ref().is_some_and(|o| o.client.is_some());
        // The game goes away under an open inventory as under the menu; a body that
        // stopped playing (a travel, the zone gone) has neither.
        if !playing {
            self.screens.bag = None;
            self.screens.character_page = None;
            self.screens.smithy = None;
            self.screens.forge = None;
            self.screens.rack = None;
            self.screens.people = None;
            self.screens.journey = None;
            self.screens.close_gm();
        }
        let me = self.opts.name.clone();
        self.bag_screen(ui, actions, &me);
        self.smithy_screen(ui, actions);
        self.rack_screen(ui, actions);
        self.people_screen(ui, actions, &me);
        self.pages_screen(ui, actions);
        self.journey_screen(ui, actions);
        self.menu_screen(ui, actions, playing, returns);
        self.chat_screen(ui, actions, playing);
        self.notice_lanes(ui);
    }

    /// The chat, after the windows: where the HUD leaves the log its room (`lanes_at`), what
    /// the windows that are up leave of it, and none at all while a lesson needs the height
    /// (`chat_folds`). The line being typed and a window are never up together.
    fn chat_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
        playing: bool,
    ) {
        if !playing {
            // Between two zones nothing is drawn of it: nor does it keep the keys.
            if self.screens.chat.open {
                self.screens.chat.drop_line();
            }
            return;
        }
        let lanes = self.lanes_at(ui);
        // (A row of the log with its plate is 20 dots high.)
        let least = (hud_view::CHAT_LEAST * ui.scale, 20.0 * ui.scale);
        let room = ui.free_of_windows(lanes.chat, least);
        match room.filter(|_| !self.chat_folds(&lanes)) {
            Some(room) => {
                let known = match self.screens.chat.open {
                    true => self.online.as_ref().map(Online::known_names),
                    false => None,
                };
                let (ignored, known) = (&mut self.settings.ignored, known.unwrap_or_default());
                actions.said =
                    self.screens
                        .chat
                        .frame_in(ui, ignored, &known, room, lanes.chat_top);
            }
            None => self.screens.chat.plate = None,
        }
    }

    /// The place of the journey's the own body stands at, by its key; `None` at no such
    /// place. What the sign says of a zone newly come to: a new character stands in the
    /// Yard, and the Town is what lies round it.
    fn place_arrived_at(&self) -> Option<&str> {
        let o = self.online.as_ref()?;
        let at = o.client.as_ref()?.mover.mv.origin;
        let stages = &o.pack.as_ref()?.stages;
        self.hud_kept.marks.place_of(at, &o.zone_name, stages)
    }

    /// The named place the own body stands in (WORLD.md 16, "A place says its name"): the
    /// first `gm_area` that holds it and has a name, as the first box wins for fog; empty
    /// at none.
    fn area_at(&self) -> &str {
        let Some(c) = self.online.as_ref().and_then(|o| o.client.as_ref()) else {
            return "";
        };
        let at = c.mover.mv.origin;
        let named = |a: &&gm_bsp::Area| a.contains(at) && find("place", &a.key, "name").is_some();
        let mut areas = self.hud_kept.marks.areas.iter();
        areas.find(named).map_or("", |a| a.key.as_str())
    }

    /// Where the lanes and the chat stand this frame: the HUD, drawn before them, knows
    /// where its plates really are (the tracker's foot, the bar).
    fn lanes_at<C: ui::Canvas>(&self, ui: &Ui<'_, C>) -> HudLayout {
        let mut at = HudLayout::of(ui.size(), ui.scale, ui.touch);
        if let Some(places) = &self.hud_kept.layout {
            places.lanes(&mut at);
            at.log_under_squad(self.screens.notices.teaching().is_some());
        }
        if self.view.viewport == Viewport::First {
            at = at.first_person();
        }
        at
    }

    /// On land, the zone of the land the own body is in for what the game says of it
    /// (`land::zone_said`): `None` on a map and before the body is in the zone.
    fn land_zone(&self) -> Option<String> {
        let land = self.land.as_ref()?;
        let c = self.online.as_ref()?.client.as_ref()?;
        let at = c.mover.mv.origin;
        let was = self.screens.notices.here();
        let zone = crate::land::zone_said(land.world.zones(), at.x, at.y, was);
        Some(zone.unwrap_or_default().to_string())
    }

    /// What the game says, in its lanes (CLIENT.md 4.7), drawn last: the prompt at the
    /// thing in reach, toasts, a banner, a lesson and the corner plate while nothing is
    /// over the game; with a window up, only a card. Nothing before the body is in the
    /// world (START.md 14: the first view), and what was said goes to the chat log too.
    pub(super) fn notice_lanes<C: ui::Canvas>(&mut self, ui: &mut Ui<'_, C>) {
        let covered = self.screens.menu.is_some()
            || self.screens.bag.is_some()
            || self.screens.smithy.is_some()
            || self.screens.forge.is_some()
            || self.screens.rack.is_some()
            || self.screens.people.is_some()
            || self.screens.gm_up()
            || self.screens.character_page.is_some()
            || self.screens.journey.is_some();
        let playing = self.in_zone();
        let prompt = (playing && !covered)
            .then(|| self.use_prompt().or_else(|| self.rest_prompt()))
            .flatten();
        self.screens.notices.prompt(prompt);
        self.requests_over();
        self.lessons_frame(playing && !covered && self.screens.notices.card_up().is_none());
        let tally = self.tally_frame().filter(|_| playing);
        let here = self.online.as_ref().map_or("", |o| o.zone_name.as_str());
        // On land the place is the land's zone the body stands in (WORLD.md 2.4): its
        // name is said in a banner on entering it, as a zone's is on arrival.
        let on_land = self.land_zone();
        let here = on_land.as_deref().unwrap_or(here);
        // The air's sound is the zone's too, as a map's is its worldspawn's (SOUND.md 3):
        // heard from the frame the body is in the zone.
        if playing
            && here != self.screens.notices.here()
            && let Some(land) = self.land.as_ref()
            && let Some(air) = crate::land::zone_ambience(land.world.zones(), here)
        {
            self.sound.air_named(air);
        }
        // Offline the zone the body stands in names the air too, as online (SOUND.md 3.3,
        // since 2026-12-27); the same word again changes nothing.
        #[cfg(not(target_arch = "wasm32"))]
        if self.opts.offline
            && let Some(land) = self.land.as_ref()
        {
            let at = self.sim.origin();
            let zones = land.world.zones();
            if let Some(key) =
                gm_land::regions::zone_at(zones, at.x, at.y).map(|z| &zones[z.zone].key)
                && let Some(air) = crate::land::zone_ambience(zones, key)
            {
                self.sound.air_named(air);
            }
        }
        // Its music is the zone's too, as a map's is its worldspawn's (MUSIC.md 11), and the
        // holy places are the land's: taken when the body is in another zone than the last
        // (the music keeps which), so that a join and a border are one rule.
        if playing && let Some(land) = self.land.as_ref() {
            self.sound.music.land_zone(here, || {
                (
                    crate::land::zone_music(land.world.zones(), here),
                    gm_bsp::music::holy_places_in(land.world.places()),
                )
            });
        }
        if playing {
            let place = self.place_arrived_at().unwrap_or(here).to_string();
            let (here, area) = (here.to_string(), self.area_at().to_string());
            self.screens.notices.arrive(&here, &place, &area);
            #[cfg(not(target_arch = "wasm32"))]
            self.screens.notices.demo_once();
        }
        let at = self.lanes_at(ui);
        let frame = crate::notice::Frame {
            tally,
            time: self.clock.started.elapsed().as_secs_f32(),
            keys: self.style(),
            platform: self.hands().platform,
            playing,
            covered,
            typing: self.screens.chat.open,
            idle: self.screens.lessons.idle(),
            here,
        };
        if self.screens.walk.is_some() && !covered {
            crate::notice::walk(ui, &at, &frame);
        }
        let card = self.screens.notices.frame(ui, &at, &frame);
        let asked = card.map(|(card, slot)| {
            let action = self.screens.cards.frame(ui, card, slot, &frame);
            (card, action)
        });
        for line in self.screens.notices.take_said() {
            self.screens.chat.told(line);
        }
        if let Some((card, action)) = asked {
            self.card_act(card, action);
        }
    }

    /// The inventory or a stall (ITEMS.md 6), and beside the inventory my character's
    /// window when it is up (CLIENT.md 4.5): the inventory draws first (its window is the
    /// one on top), then hands the window what it knows of the gear.
    pub(super) fn bag_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
        me: &str,
    ) {
        let keeps_stall = self
            .online
            .as_ref()
            .is_some_and(|o| o.stalls.iter().any(|s| s.owner == me));
        let hands = self.hands();
        let alive = self
            .online
            .as_ref()
            .and_then(|o| o.client.as_ref())
            .is_none_or(|c| c.own_alive);
        let (Some(bag), Some(hub), None) =
            (&mut self.screens.bag, &self.session.hub, &self.screens.menu)
        else {
            return;
        };
        // What a dead body still wanted to put on is not wanted any more.
        if !alive {
            bag.drop_unsent();
        }
        let looks = crate::bag::ItemLooks {
            manifest: self.content.manifest.as_ref(),
            ..Default::default()
        };
        let (mut sheet, mut online) = (self.screens.character_page.as_mut(), self.online.as_mut());
        if sheet.is_some() {
            ui.fit_window(crate::character::WIDE, crate::character::HIGH);
        }
        let hub_pack = self.screens.front.as_ref().and_then(|f| f.pack());
        let marks = &self.hud_kept.marks;
        let heard = self.settings.taught.of(&self.opts.name);
        let mut out = crate::character::SheetOut::default();
        let mut beside =
            |ui: &mut Ui<'_, C>, gear: crate::character::GearFacts<'_>, dock: Option<f32>| {
                let (Some(sheet), Some(o)) = (sheet.as_deref_mut(), online.as_deref_mut()) else {
                    return crate::character::GearEvents::default();
                };
                let facts = sheet_view::SheetFacts {
                    name: me,
                    manifest: looks.manifest,
                    hub_pack,
                    hands,
                    gear,
                    dock,
                    marks,
                    heard,
                };
                out = sheet_view::sheet_frame(sheet, o, ui, facts);
                std::mem::take(&mut out.gear)
            };
        let now = Instant::now();
        actions.bag = bag.frame_with(ui, hub, keeps_stall, now, looks, hands, &mut beside);
        actions.character = out;
    }

    /// The smith's shop or the forge (ITEMS.md 6.6), when one is open and nothing is over it.
    pub(super) fn smithy_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
    ) {
        if self.screens.menu.is_some() || self.screens.bag.is_some() {
            return;
        }
        let looks = crate::bag::ItemLooks {
            manifest: self.content.manifest.as_ref(),
            ..Default::default()
        };
        let now = Instant::now();
        let essence = self.online.as_ref().and_then(essence_of);
        // What the smith takes to move it: the pack's row (journey.toml, `[essence] fee`).
        let pack = self.online.as_ref().and_then(|o| o.pack.as_ref());
        let fee = pack.map_or(0, |p| i64::from(p.essence_fee));
        if let (Some(smithy), Some(hub)) = (&mut self.screens.smithy, &self.session.hub) {
            actions.smithy = smithy.frame(ui, hub, looks, (essence, fee), now);
        } else if let (Some(forge), Some(hub)) = (&mut self.screens.forge, &self.session.hub) {
            actions.forge = forge.frame(ui, hub, looks, now);
        }
    }

    /// The people here and of the party, a trade, the tavern (PARTY.md 8). Who is here:
    /// the bodies that are people, whether each stands near enough to trade with (the rule
    /// the zone decides with), and whether it keeps a stall open.
    pub(super) fn people_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
        me: &str,
    ) {
        let (Some(people), Some(o), None, None) = (
            &mut self.screens.people,
            &mut self.online,
            &self.screens.menu,
            &self.screens.bag,
        ) else {
            return;
        };
        let Some(c) = &o.client else { return };
        let mine: [f32; 3] = c.mover.mv.origin.into();
        let others = c.others_at(c.render_tick(0.0));
        let manifest = self.content.manifest.as_ref();
        let mut here: Vec<Here> = o
            .names
            .iter()
            .filter(|(id, _)| **id != c.my_id && o.kinds.get(id) == Some(&BodyKind::Human))
            .map(|(id, (name, _, _))| Here {
                body: *id,
                name: name.clone(),
                near: others
                    .iter()
                    .find(|e| e.id == *id)
                    .is_some_and(|e| gm_net::control::trade_in_reach(mine, e.pos.into())),
                sells: o.stalls.iter().any(|s| s.owner == *name),
                face: face_of(o, manifest, *id),
            })
            .collect();
        here.sort_by(|a, b| a.name.cmp(&b.name));
        let hub = self
            .session
            .hub
            .as_ref()
            .filter(|_| self.session.account.is_some() && self.session.character.is_some())
            .map(|hub| hub as &dyn HubApi);
        let unix = web_time::SystemTime::now()
            .duration_since(web_time::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let word = self
            .screens
            .chat
            .zone_said(std::time::Duration::from_secs(8));
        actions.people = people.frame_with(
            ui,
            hub,
            me,
            &mut o.social,
            &here,
            word,
            Instant::now(),
            unix,
            crate::bag::ItemLooks {
                manifest,
                pack: o.pack.as_ref(),
            },
        );
    }

    /// The game master's page (GM.md 4) and the character's page (CLIENT.md 4.5), each
    /// under nothing else.
    pub(super) fn pages_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
    ) {
        #[cfg(not(target_arch = "wasm32"))]
        if let (Some(page), Some(o), None, None, None) = (
            &mut self.screens.gm_page,
            &self.online,
            &self.screens.menu,
            &self.screens.bag,
            &self.screens.people,
        ) && let (Some(c), Some(pack)) = (&o.client, &o.pack)
        {
            let view = GmView {
                pack,
                own: &c.sheet.build,
                tuning: &o.tuning,
                rate: o.rate,
                note: &o.gm_note,
            };
            actions.gm = page.frame(ui, &view);
        }
        let gm_up = self.screens.gm_up();
        let hands = self.hands();
        if let (Some(sheet), Some(o), None, None, None, false) = (
            &mut self.screens.character_page,
            &mut self.online,
            &self.screens.menu,
            &self.screens.bag,
            &self.screens.people,
            gm_up,
        ) {
            ui.fit_window(crate::character::WIDE, crate::character::HIGH);
            let facts = sheet_view::SheetFacts {
                name: &self.opts.name,
                manifest: self.content.manifest.as_ref(),
                hub_pack: self.screens.front.as_ref().and_then(|f| f.pack()),
                hands,
                gear: Default::default(),
                dock: None,
                marks: &self.hud_kept.marks,
                heard: self.settings.taught.of(&self.opts.name),
            };
            actions.character = sheet_view::sheet_frame(sheet, o, ui, facts);
        }
    }

    /// The menu when it is open and nothing is over it. (Without one, in the game, the
    /// corner's plate and the prompt at the thing in reach are the notices' lanes:
    /// `notice_lanes`.)
    /// Whether the Controls page may offer another control style (`Offers::restyle`).
    fn restyle(&self) -> Option<Option<&'static str>> {
        let o = self.online.as_ref()?;
        o.client.as_ref()?;
        if self.session.hub.is_none() || self.session.character.is_none() {
            return None;
        }
        let bound = o.hud.journey.as_ref().is_some_and(|j| j.bound);
        Some(match bound {
            true => Some(w(W::UiControlsStyleBound)),
            false => o.build_link.why_off(Instant::now()),
        })
    }

    /// The Controls page asked for another control style: the build as it is shown, in
    /// that style, goes the way a change in my character's window goes (`character_act`
    /// sends it when the zone will take it).
    fn ask_style(&mut self, style: keys::Style) {
        let Some(o) = &mut self.online else { return };
        let Some(c) = &o.client else { return };
        let build = &c.sheet.build;
        let mut to = o.build_link.shown(build);
        if to.mode != style {
            to.mode = style;
            o.build_link.change(to, build);
        }
    }

    pub(super) fn menu_screen<C: ui::Canvas>(
        &mut self,
        ui: &mut Ui<'_, C>,
        actions: &mut Actions,
        playing: bool,
        returns: bool,
    ) {
        // Whose keys the Keys page lists: the style played, on what the hands are on.
        let style = self.style();
        let platform = if self.pointer.fingers.seen {
            Platform::Touch
        } else {
            self.input.platform()
        };
        let dash = self.online.as_ref().and_then(|o| o.client.as_ref());
        let dash = dash.is_some_and(|c| {
            let kit = &c.sheet.kit;
            let moves = kit.actives.iter().flatten();
            moves
                .filter_map(|slot| kit.abilities.get(*slot as usize))
                .any(crate::keys::dodges)
        });
        // The control style's switch on the Controls page: where a character of the hub's
        // is played, and why not now (MATRIX.md 25: bound by the rite, in a fight, an
        // answer waited for).
        let restyle = self.restyle();
        match &mut self.screens.menu {
            Some(_) if self.screens.bag.is_some() => {}
            Some(menu) => {
                let hub = self
                    .session
                    .hub
                    .as_ref()
                    .zip(self.session.account.as_ref())
                    .map(|(hub, account)| (hub as &dyn HubApi, account.session));
                // A page's tab is closed and made fullscreen by the browser.
                let offers = Offers {
                    character: playing && hub.is_some() && self.session.character.is_some(),
                    people: playing,
                    gm: cfg!(not(target_arch = "wasm32"))
                        && playing
                        && self.online.as_ref().is_some_and(|o| o.gm),
                    travel: playing && hub.is_some(),
                    leave: returns && self.online.is_some(),
                    title: self.screens.walk.is_some(),
                    fullscreen: cfg!(not(target_arch = "wasm32")),
                    #[cfg(target_arch = "wasm32")]
                    page_fullscreen: Some(crate::web::fullscreen_on()),
                    #[cfg(not(target_arch = "wasm32"))]
                    page_fullscreen: None,
                    quit: cfg!(not(target_arch = "wasm32")),
                    style,
                    platform,
                    dash,
                    restyle,
                };
                let place = crate::menu::Place {
                    here: self.online.as_ref().map_or("", |o| o.zone_id.as_str()),
                    character: self.session.character,
                    stages: self
                        .online
                        .as_ref()
                        .and_then(|o| o.pack.as_ref())
                        .map_or(&[], |pack| pack.stages.as_slice()),
                };
                actions.menu = menu.frame(ui, hub, offers, place, &mut self.settings);
            }
            None => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Dungeon's stairs name the place the traveller goes home to (CLIENT.md 4.2):
    /// the valley for one whose journey began there, the Town for one of the Town, and
    /// today's words for one the client does not know the home of.
    #[test]
    fn the_stairs_name_the_place_the_traveller_goes_home_to() {
        let does = |home| App::way_prompt(Some("town"), home).does;
        assert_eq!(does(Some("monastery_valley")), "Back to Monastery Valley");
        assert_eq!(does(Some("town")), "Back to the Town");
        assert_eq!(does(None), "Back to the Town");
        assert_eq!(does(None), w(W::UseDoorTown));
        // The other ways are as they were, whatever the home.
        let other = |to| App::way_prompt(to, Some("monastery_valley")).does;
        assert_eq!(other(Some("dungeon")), w(W::UseDoorDungeon));
        assert_eq!(other(Some("arena")), w(W::UseDoorArena));
        assert_eq!(other(None), w(W::UseSignpost));
    }

    /// TB-326: with two who speak in reach, the one the body faces is spoken to, though the
    /// other is first in the list; of two within the cone the more faced; facing neither,
    /// the nearest. (A2's case: the bow recruit 1.5 m ahead, the sword recruit 4.6 m off.)
    #[test]
    fn the_one_faced_is_spoken_to() {
        let me = Vec3::ZERO;
        let bow = (Vec3::new(48.0, 0.0, 0.0), "bow");
        let sword = (Vec3::new(-100.0, 110.0, 0.0), "sword");
        let pick =
            |yaw: f32, near: &[(Vec3, &'static str)]| one_faced(me, yaw, near.iter().copied());
        assert_eq!(
            pick(0.0, &[sword, bow]),
            Some("bow"),
            "faced, and second in the list"
        );
        assert_eq!(
            pick(132.0, &[bow, sword]),
            Some("sword"),
            "turned to the other"
        );
        // Both in the cone: the more faced, though farther.
        let near = (Vec3::new(40.0, 30.0, 0.0), "near");
        let ahead = (Vec3::new(140.0, 5.0, 0.0), "ahead");
        assert_eq!(pick(0.0, &[near, ahead]), Some("ahead"));
        // Facing neither: the nearest.
        assert_eq!(pick(270.0, &[sword, bow]), Some("bow"));
        assert_eq!(pick(0.0, &[]), None);
    }
}
