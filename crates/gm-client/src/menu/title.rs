use super::*;

/// What the screen for no hub knows: the settings file a hub is named in, and what is
/// wrong with the one that was named, if one was.
#[derive(Clone, Debug)]
pub struct Title {
    pub settings: String,
    pub why: Option<String>,
}

/// The offline walk a person went on from the first page, and what its way back shows:
/// natively the screen it was begun from; in a browser the page has its own.
pub struct Walk(pub Option<Title>);

/// The screen of a client that a person started and that has no hub to talk to
/// (CLIENT.md 2): it says so in a player's words and offers the offline walk. Where a
/// hub is named and what was wrong with the one that was is for whoever set the game up:
/// it goes to the log, once. `Some(true)`: walk; `Some(false)`: quit.
pub fn title<C: Canvas>(ui: &mut Ui<'_, C>, title: &Title) -> Option<bool> {
    // The kit's gallery, a page to look at (CLIENT.md 3): never in a browser.
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(page) = std::env::var_os("GM_UI_GALLERY") {
        crate::ui::gallery(ui, if page == "2" { 2 } else { 1 });
        return None;
    }
    static TOLD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if !TOLD.swap(true, std::sync::atomic::Ordering::Relaxed) {
        log::warn!(
            "no hub: {}; one is named in {} (hub = \"address:port\", hub_cert = \"its certificate file\") or with --hub",
            title.why.as_deref().unwrap_or("none is named"),
            title.settings
        );
    }
    let s = ui.fit_window(324.0, 352.0);
    let wide = 300.0 * s;
    let words = w(W::UiLoginErrorOfflineOnly);
    let lines = ui::wrap_measured(words, wide, |t| ui.measure(Style::Text, t));
    let line = ui.line_of(Style::Text);
    let tall = lines.len() as f32 * line + 8.0 * s + ui.button_height();
    let frame = Rect::centred(ui.size(), wide + 24.0 * s, tall + 52.0 * s);
    let mut tab = 0;
    let title = (Style::Title, w(W::UiOfflineTitle));
    let win = ui.window(&id!("title"), frame, title, &[], &mut tab);
    let mut col = Column::new(win.inner, 0.0);
    for text in &lines {
        let at = col.take(line);
        ui.text(Style::Text, Ink::Bone, at.x, at.y, text);
    }
    col.take(8.0 * s);
    let buttons = Row::new(col.take(ui.button_height()), 6.0 * s).weights(&[2.0, 1.0]);
    ui.focus_default(&id!("title.walk_around_offline"));
    if ui.button(
        id!("title.walk_around_offline"),
        buttons[0],
        w(W::UiLoginOffline),
    ) {
        return Some(true);
    }
    // The window's own button and Escape leave as Quit does.
    if ui.button(id!("title.quit"), buttons[1], w(W::UiMenuQuit)) || win.closed {
        return Some(false);
    }
    None
}
