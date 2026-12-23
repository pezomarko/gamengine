use super::*;

/// What the screen for no hub says: the settings file a hub is named in, and what is
/// wrong with the one that was named, if one was.
#[derive(Clone, Debug)]
pub struct Title {
    pub settings: String,
    pub why: Option<String>,
}

/// The screen of a client that a person started and that has no hub to talk to
/// (CLIENT.md 2): it says why, where one is named, and offers the offline walk.
/// `Some(true)`: walk; `Some(false)`: quit.
pub fn title<C: Canvas>(ui: &mut Ui<'_, C>, title: &Title) -> Option<bool> {
    // The kit's gallery, a page to look at (CLIENT.md 3): never in a browser.
    #[cfg(not(target_arch = "wasm32"))]
    if let Some(page) = std::env::var_os("GM_UI_GALLERY") {
        crate::ui::gallery(ui, if page == "2" { 2 } else { 1 });
        return None;
    }
    let s = ui.scale;
    let line = ui.line();
    let why = title
        .why
        .as_deref()
        .unwrap_or("No hub is named, so there is nobody to play with yet.");
    let how = format!(
        "A hub is named in {} (hub = \"address:port\", hub_cert = \"its certificate file\"), or with --hub.",
        title.settings
    );
    // As tall as what it has to say: the paths are as long as they are.
    let width = 280.0 * s;
    let fit = ui.fit(width - 16.0 * s).max(1);
    let (top, rows) = (
        ui::wrap(why, fit).len() as f32,
        ui::wrap(&how, fit).len() as f32,
    );
    let gap = 6.0 * s;
    let inner = (top * line + gap) + (rows * line + gap) + ui.button_height();
    let panel = Rect::centred(ui.size(), width, ui.panel_height(inner, true));
    let inner = ui.panel(panel, "gamengine");
    let mut col = Column::new(inner, gap);
    ui.paragraph(col.take(top * line), ui::TEXT, why);
    ui.paragraph(col.take(rows * line), ui::FAINT, &how);
    let row = ui.buttons(
        col.take(ui.button_height()),
        &["Walk around offline", "Quit"],
    );
    if ui.button(
        id!("title.walk_around_offline"),
        row[0],
        "Walk around offline",
    ) {
        return Some(true);
    }
    if ui.button(id!("title.quit"), row[1], "Quit") {
        return Some(false);
    }
    None
}
