//! Window composition: the shell's title bar, mode bar, view rail, dock and page area.

use craft::behavior::IconId;
use craft::keymap::CommandRef;
use craft::menu::ThemeChoice;
use craft::theme::ModeChoice;
use craft::ui::buttons::{Button, IconButton};
use craft::ui::contract::{Bind, Outcome as _, Props as _, Show as _, ShowContainer as _};
use craft::ui::menu::{Menu, MenuItem};
use craft::ui::popover::DropVeil;
use craft::ui::runtime::env::WindowKey;
use craft::ui::shell::{AppShell, Slot, TitleBar};

use crate::panes::Place;
use crate::{PdfCraftApp, side_panels};

pub(crate) mod doc_tabs;
mod mode_bar;
pub(crate) mod view_rail;

pub(crate) const HOME_ICON: &str = "home";

/// Compose the window: title bar, mode bar, view rail and the dock, whose document panel holds the
/// pages.
///
/// The shell carries out every screen-mode change; the mode it ends the pass with goes back to the
/// app, which does the presentation work in one place.
pub(crate) fn shell(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    // Production's dialogs end with their buttons: no close x in the title row.
    craft::ui::dialog::set_close_button(ui.ctx(), false);
    // //// Neoffice — see `narrow`; the tools opened on a phone are closed again when the window gets there the next time.
    let narrow = crate::host_guard::is_narrow(app, ui.ctx());
    if narrow != app.narrow {
        app.narrow = narrow;
        app.tools_on_narrow = false;
    }
    let hidden = app.hidden_interface();
    let modes_visible = !hidden.mode_bar(app.native_menu.is_some());
    let window_ui = !hidden.window_ui;
    let fallback_rail = window_ui && side_panels::rail_anchor(app).is_none();
    // //// Neoffice — see the `nora` slot below.
    let nora_visible = app.nora_pane && window_ui;
    let out = AppShell::new(WindowKey::main())
        .toast_alignment(egui::Align2::CENTER_BOTTOM)
        .screen_mode(Bind::given(app.screen_mode))
        // A presentation shows the page and nothing else, so no reveal brings the bars back.
        .allow_reveal(false)
        // macOS with a right-to-left system language puts the traffic lights at the right: the title bar mirrors
        // with them, Home beside the lights and the tabs reading from the right (production 4448ee940).
        .title_follows_lights(true)
        .title_bar(|ui, _, app: &mut PdfCraftApp| title_bar(app, ui))
        .top(Slot::new("modes").visible(modes_visible), |ui, _, app: &mut PdfCraftApp| mode_bar::show(app, ui))
        .start(
            Slot::new("view-rail-start").visible(fallback_rail && app.rail_side == craft::behavior::DockSide::Start),
            |ui, _, app: &mut PdfCraftApp| view_rail::show(app, ui),
        )
        // //// Neoffice — the Nora assistant pane, outermost at the reading end (an end slot added before the view rail's, so
        // outside it), when `ui.nora` (Preferences ▸ Assistant) or a host that offers Nora shows it; not over a full-screen page.
        .end(Slot::new("nora").size(craft::ui::shell::SlotSize::Content).visible(nora_visible && !narrow), |ui, _, app: &mut PdfCraftApp| {
            crate::nora_pane::pane(app, ui)
        })
        // //// Neoffice — on a phone the pane sits under the page, which keeps the window's whole width.
        .bottom(Slot::new("nora-under").size(craft::ui::shell::SlotSize::Content).visible(nora_visible && narrow), |ui, _, app: &mut PdfCraftApp| {
            crate::nora_pane::pane_under(app, ui)
        })
        .end(Slot::new("view-rail").visible(fallback_rail && app.rail_side == craft::behavior::DockSide::End), |ui, _, app: &mut PdfCraftApp| {
            view_rail::show(app, ui)
        })
        .body(|ui, _, app: &mut PdfCraftApp| window_body(app, ui))
        .show(ui, app);
    // PLAN: assumed `set_screen_mode(&mut self, ScreenMode)` (pdf-shell-w8)
    app.set_screen_mode(out.screen_mode);
}

/// The dock, under the veil that shows files held over the window. Files dropped on the window open as
/// documents; the Combine files tab takes its own through its veil.
fn window_body(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let mut dropped = None;
    let organize = app.active_ids().is_some_and(|(index, id)| {
        app.session.get(id).is_some_and(|doc| doc.allows_assembly()) && app.views.get(index).is_some_and(|view| view.organize)
    });
    // //// Neoffice — a hosting page's editor opens no dropped file (`host_owns_documents`): no veil inviting a drop to open, only
    // the page grid's, which inserts pages into the page's document.
    if app.host_owns_documents && !organize {
        side_panels::dock(app, ui);
        return;
    }
    let veil = DropVeil::new(tl!("Drop to open the files"));
    let veil = if organize { veil.positional() } else { veil };
    let _ = veil.show_with_files(ui, |ui, files| {
        if let Some(files) = files {
            dropped = Some(files.files.clone());
        }
        side_panels::dock(app, ui);
    });
    if let Some(files) = dropped
        && !app.combine_showing()
    {
        // While the page grid shows, it takes files dropped anywhere in the window: one let go off the grid goes
        // in after the last page, as there is no gap under the pointer to say where.
        let grid = app.active_ids().filter(|(_, id)| app.session.get(*id).is_some_and(|doc| doc.allows_assembly())).map(|(index, _)| index);
        match grid.and_then(|index| app.views.get_mut(index)).filter(|view| view.organize) {
            Some(view) => view.dropped_files = Some((usize::MAX, files)),
            None => {
                let ctx = ui.ctx().clone();
                app.open_dropped(&ctx, files);
            }
        }
    }
}

/// The title bar: Home, the document tabs and Open, then the community, shortcuts, theme and
/// Preferences buttons. The window's caption buttons are the bar's own.
fn title_bar(app: &mut PdfCraftApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    let (theme_icon, theme_label) = match app.theme_preference {
        ModeChoice::System => ("monitor", tl!("Use system setting")),
        ModeChoice::Light => ("sun", tl!("Light gray")),
        ModeChoice::Dark => ("moon", tl!("Dark gray")),
    };
    // The button names the choice it shows; a click steps to the next one.
    let theme_label = format!("{}: {theme_label}", tl!("Display theme"));
    // //// Neoffice — what the trailing buttons need of the app, read before the bar borrows it: a hosting page hides
    // upstream's community (`hide_community`: no Discord button), Nora's button where the page offers her (nora_pane.rs),
    // and the account button (account.rs) at the end, when a name is known.
    let community = !app.hide_community;
    let nora_offered = app.nora_http.is_some().then_some(app.nora_pane);
    let author = app.comment_prefs.author.clone();
    let mut nora_toggled = false;
    let out = TitleBar::new()
        .trailing(|ui, _| {
            // //// Neoffice — see `community` above.
            if community {
                Button::command("help.discord")
                    .label("Discord")
                    .icon(IconId::new("messages-square"))
                    .tooltip(tl!("Join the ArtCraft Discord"))
                    .show(ui);
            }
            // //// Neoffice — Nora's button (see `nora_offered` above).
            if let Some(open) = nora_offered {
                nora_toggled = crate::nora_pane::launcher(ui, open);
            }
            // //// Neoffice — named in the person's language (`i18n::registry_label`): a command's own label is the registry's English.
            IconButton::command(IconId::new("circle-help"), "help.shortcuts").label(crate::i18n::registry_label("help.shortcuts")).show(ui);
            let theme_button = IconButton::command(IconId::new(theme_icon), ThemeChoice::NextMode.command()).label(theme_label.clone()).show(ui);
            let opener = theme_button.response().clone();
            Menu::context(tl!("Appearance"), &opener).show(ui, |ui, _| {
                let appearance = CommandRef::with_params("app.preferences", serde_json::json!({ "tab": "appearance" }));
                MenuItem::command(appearance).label(tl!("Appearance settings…")).show(ui);
            });
            // //// Neoffice — see `help.shortcuts` above.
            IconButton::command(IconId::new("settings"), "app.preferences").label(crate::i18n::registry_label("app.preferences")).show(ui);
            // //// Neoffice — the account button WordCraft has at the end of its title bar (account.rs).
            crate::account::button(ui, &author);
        })
        .show(ui, |ui, _| {
            let home = app.active.is_none() && !app.combine_showing();
            if IconButton::new(IconId::new(HOME_ICON)).label(tl!("Home")).selected(home).show(ui).clicked() {
                app.active = None;
                app.combine_tab.focused = false;
            }
            doc_tabs::strip(app, ui, Place::Main);
        })
        .output;
    if out.close_requested {
        app.request_quit(&ctx);
    }
    // //// Neoffice — Nora's button was clicked (see `nora_offered` above).
    if nora_toggled {
        crate::nora_pane::toggle(app);
    }
}

/// What the rail shows under the page box: the page count, or, when the current page's label is
/// not its physical number (front matter numbered i, ii, …), its position as "3/180" (#2834).
fn page_position(current: usize, count: usize, label: &str) -> String {
    let number = current.saturating_add(1).to_string();
    if label.is_empty() || label == number || current >= count { count.to_string() } else { format!("{number}/{count}") }
}

#[cfg(test)]
mod page_position_tests {
    use super::page_position;

    #[test]
    fn position_shows_only_when_the_label_is_not_the_page_number() {
        assert_eq!(page_position(0, 180, "i"), "1/180");
        assert_eq!(page_position(2, 180, "1"), "3/180");
        assert_eq!(page_position(2, 180, "3"), "180");
        assert_eq!(page_position(2, 180, ""), "180");
        assert_eq!(page_position(0, 0, "i"), "0");
        assert_eq!(page_position(usize::MAX, 3, "x"), "3");
    }
}
