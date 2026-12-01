// //// Neoffice — added file (no upstream equivalent): the account button of the tab strip.

//! The account button at the right end of the tab strip (the window's top row), the one WordCraft
//! draws at the end of its title bar: a round badge in the accent colour with the initials of the
//! person, and their name as the hover text. The name is the one comments are signed with
//! (`CommentPrefs::author`), which a hosting page (NeoDesk, the Drive of the Suite) sets from
//! `?author=`. The button shows only when a name is known: not while the name is blank or the
//! default PdfCraft gives a user nobody named (the login name, "Guest" on the web).

use std::sync::LazyLock;

use egui::{Align2, Color32, FontId, Sense, Ui, vec2};

/// The name PdfCraft starts with when nobody named the user.
static PLACEHOLDER: LazyLock<String> = LazyLock::new(|| crate::comments::CommentPrefs::default().author);

/// The person's name when one is known: not blank, and not PdfCraft's default.
pub fn known_name(name: &str) -> Option<&str> {
    let name = name.trim();
    (!name.is_empty() && name != PLACEHOLDER.as_str()).then_some(name)
}

/// Up to two initials: the first letters of the name's words, as WordCraft takes them.
pub fn initials(name: &str) -> String {
    name.split_whitespace().filter_map(|w| w.chars().next()).take(2).collect()
}

/// A theme colour as egui paints it.
pub(crate) fn color(c: craft::theme::Rgba) -> Color32 {
    let [r, g, b, a] = c.0;
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

/// The colour of the initials on the accent: of the theme's text for the accent (`text.on_accent`), white, the theme's own
/// text (`text.normal`), its background and black, the one that reads best there (the accent reads at 3.3:1 under white).
pub(crate) fn ink(tokens: &craft::theme::Tokens) -> Color32 {
    let accent = color(tokens.color.accent.solid);
    [color(tokens.color.text.on_accent), Color32::WHITE, color(tokens.color.text.normal), color(tokens.color.surface.background), Color32::BLACK]
        .into_iter()
        .max_by(|a, b| contrast(*a, accent).total_cmp(&contrast(*b, accent)))
        .unwrap_or(Color32::WHITE)
}

/// WCAG contrast ratio of two opaque colours.
pub(crate) fn contrast(a: Color32, b: Color32) -> f32 {
    fn luminance(c: Color32) -> f32 {
        let lin = |v: u8| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(c.r()) + 0.7152 * lin(c.g()) + 0.0722 * lin(c.b())
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Paints the button, a square of the theme's control height, with the name as its hover text. Nothing is drawn when no
/// name is known. Like WordCraft's, the button has no accessible label of its own: the name is drawn by `on_hover_ui`, not
/// `on_hover_text`, which egui 0.37 also takes for the widget's name (a label an editor's own tests, looking for the
/// comment author on the page, would find).
pub fn button(ui: &mut Ui, name: &str) {
    let Some(name) = known_name(name) else { return };
    let tokens = std::sync::Arc::clone(&craft::ui::runtime::env::Env::of(ui).tokens);
    let size = tokens.size.control.md;
    let (r, resp) = ui.allocate_exact_size(vec2(size, size), Sense::click());
    ui.painter().circle_filled(r.center(), size / 2.0 - 1.0, color(tokens.color.accent.solid));
    ui.painter().text(r.center(), Align2::CENTER_CENTER, initials(name), FontId::proportional((size * 0.4).round()), ink(&tokens));
    resp.on_hover_ui(|ui| {
        ui.set_max_width(ui.spacing().tooltip_width);
        ui.label(name);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_initials_read_on_the_accent_in_both_appearances() {
        let theme = &craft::theme::builtins()[0];
        for mode in [craft::theme::Mode::Light, craft::theme::Mode::Dark] {
            let appearance = craft::theme::Appearance {
                mode,
                contrast: craft::theme::Contrast::Standard,
                size: craft::theme::Size::Compact,
                text_size: craft::theme::TextSize::Small,
                reduced_motion: false,
            };
            let tokens = craft::theme::resolve(theme, appearance, None).tokens;
            let accent = color(tokens.color.accent.solid);
            let r = contrast(ink(&tokens), accent);
            assert!(r >= 4.5, "{mode:?}: initials on the accent at {r:.2}:1");
            assert!(r >= contrast(Color32::WHITE, accent), "{mode:?}: white would read better than {r:.2}:1");
        }
    }

    #[test]
    fn a_name_is_known_unless_blank_or_the_default() {
        assert_eq!(known_name("  Jane Doe "), Some("Jane Doe"));
        assert_eq!(known_name(""), None);
        assert_eq!(known_name("   "), None);
        assert_eq!(known_name(&crate::comments::CommentPrefs::default().author), None, "the default names nobody");
    }

    #[test]
    fn initials_are_the_first_letters_of_the_first_two_words() {
        assert_eq!(initials("Jane Doe"), "JD");
        assert_eq!(initials("Jane Mary Doe"), "JM");
        assert_eq!(initials("Jane"), "J");
        assert_eq!(initials("Élodie Ünal"), "ÉÜ");
        assert_eq!(initials("Jean-Luc Picard"), "JP");
        assert_eq!(initials(""), "");
    }
}
