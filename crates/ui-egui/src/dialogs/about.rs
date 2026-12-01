//! Help ▸ About: the framework's hosted About dialog over the app's info and the baked credits.

use craft::behavior::IconId;
use craft::ui::patterns::form_dialogs::{AboutImage, AboutInfo, AboutLink, AboutTab, HostedAbout};

use crate::PdfCraftApp;

/// The ArtCraft mark, unmodified (AGENTS.md §1.2); the framework draws it through its SVG picture.
const MARK: &[u8] = include_bytes!("../../../../docs/brand/artcraft-mark.svg");
/// The ArtCraft wordmark for a light theme.
const LOGO: &[u8] = include_bytes!("../../../../docs/brand/artcraft-logo.svg");
/// The ArtCraft wordmark for a dark theme, which the light one would not read on.
const LOGO_WHITE: &[u8] = include_bytes!("../../../../docs/brand/artcraft-logo-white.svg");

/// What the About tab shows: PdfCraft's name, blurb and version, the ArtCraft brand, and the community links.
// //// Neoffice — our product's name (`brand::name`, NEOFFICE_PRODUCT_NAME in our builds), and no community link when a hosting
// page hides upstream's community (`community: false`, `hide_community`): the hosting page has its own help.
fn info(community: bool) -> AboutInfo {
    let info = AboutInfo::new(
        // //// Neoffice — our product's name (see above).
        crate::brand::name(),
        tl!("A clean-room, open-source PDF application written in Rust. MIT OR Apache-2.0."),
        pdfcraft_engine::build_info::version(),
    )
    .mark(AboutImage::svg("ArtCraft", MARK))
    .part_of(AboutImage::svg("ArtCraft", LOGO).dark(LOGO_WHITE))
    .built_with("Rendering: hayro (bootstrap) · UI: egui · Icons: Lucide (ISC) · Fonts: Inter, JetBrains Mono, Dancing Script (OFL)");
    // //// Neoffice — see `community` above.
    let links = if community { pdfcraft_engine::links::LINKS } else { &[] };
    info.links(links.iter().enumerate().map(|(i, l)| {
        let label = if i == 0 { tl!("Join our Discord") } else { tl!(l.label) };
        AboutLink::new(label.to_string(), l.url).icon(IconId::new(l.icon))
    }))
}

impl PdfCraftApp {
    /// Opens the About window on `tab` (Help ▸ About, `help.about`).
    pub(crate) fn open_about(&mut self, tab: AboutTab) {
        // //// Neoffice — see `info`.
        crate::dialogs::host::open(self, HostedAbout::new(info(!self.hide_community), crate::credits_data::credits()).tab(tab));
    }

    /// Opens the link the user activated in the About window, the way the `help.*` link commands do.
    pub(crate) fn about_pass(&mut self, _ctx: &egui::Context) {
        let Some(url) = self.dialogs.get_mut::<HostedAbout>().and_then(HostedAbout::take_link) else {
            return;
        };
        // //// Neoffice — nothing of upstream's opens from a hosting page that hides its community (the credits' links included).
        if self.hide_community {
            return;
        }
        self.open_url(&url);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn about_community_links_keep_their_icons_and_destinations() {
        // //// Neoffice — `info` takes whether the community links show (`hide_community`).
        let info = super::info(true);
        assert_eq!(info.links.len(), pdfcraft_engine::links::LINKS.len());
        for (shown, expected) in info.links.iter().zip(pdfcraft_engine::links::LINKS) {
            assert_eq!(shown.url, expected.url);
            assert_eq!(shown.icon, Some(craft::behavior::IconId::new(expected.icon)));
        }
    }

    // //// Neoffice — added test: a hosting page that hides upstream's community gets no community link in About.
    #[test]
    fn about_shows_no_community_link_for_a_hosting_page() {
        assert!(super::info(false).links.is_empty());
    }
}
