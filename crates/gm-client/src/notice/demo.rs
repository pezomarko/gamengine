//! Every lane filled the way the mockups fill them (05, 06, 07), from the words table: the
//! page the lanes are judged on, as `GM_UI_GALLERY` is the kit's. The desktop client's
//! alone.

use gm_words::{W, find, say, w};

use super::{Banner, Notices, Prompt, Tone};
use crate::keys::Action;

impl Notices {
    /// With `GM_NOTICE_DEMO` set, fill every lane once the body is in the world: a
    /// capture of the real client then shows them all (BUILDING.md, "A stage per slot").
    pub(crate) fn demo_once(&mut self) {
        if !std::mem::replace(&mut self.demo_asked, true)
            && std::env::var_os("GM_NOTICE_DEMO").is_some()
        {
            self.demo();
        }
    }

    /// A prompt at the smith, a lesson with a key in it, three toasts (a gain, a heal from
    /// another, a refusal with its reason) and the banner of an unlock.
    pub(crate) fn demo(&mut self) {
        self.prompt(Some(Prompt {
            action: Action::Use,
            name: w(W::PersonSmithName).to_string(),
            does: w(W::PersonSmithPrompt).to_string(),
            why_not: None,
        }));
        self.teach(Some(("parry", w(W::TeachParryText).to_string())));
        self.toast("bought", Tone::Good, w(W::UiStallBought));
        let mender = find("companion", "mender", "name").unwrap_or_default();
        self.toast_from("heal.mender", Tone::Good, "+12", mender);
        let short = [("coin", "3 gold".into()), ("have", "20 silver".into())];
        self.toast("coin", Tone::Bad, say(W::SaidNoCoinText, &short));
        let sweep = |field| find("ability", "staff_sweep", field).unwrap_or_default();
        let next = find("stage", "gate", "do").unwrap_or_default();
        self.banner(
            "unlock.yard",
            Banner {
                over: w(W::CellSecondaryName).to_string(),
                name: sweep("name").to_string(),
                line: sweep("line").to_string(),
                icon: Some((
                    Some("ability/staff_sweep".to_string()),
                    "second".to_string(),
                )),
                cap: Some((Action::Second, w(W::UiControlsSecond).to_string())),
                done: find("stage", "yard", "done")
                    .unwrap_or_default()
                    .to_string(),
                next: say(W::StagebannerNext, &[("do", next.into())]),
                ..Banner::default()
            },
        );
    }
}
