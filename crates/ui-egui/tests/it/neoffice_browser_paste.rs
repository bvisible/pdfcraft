// //// Neoffice — added file (no upstream equivalent): a menu's Paste in a browser (`browser_paste.rs`).
//! A browser reads its clipboard only when asked, and answers later. Here the test is the browser: the app's questions wait in a
//! list, and each test answers when it likes. The clipboard behind the app is the web build's (`EventClipboard`), so nothing but
//! the answer can bring anything in.

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;
use egui::{Color32, ColorImage, Event, Key, Modifiers, PointerButton};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_engine::AddedContent;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::browser_paste::{Answer, BrowserClipboard, ClipboardRead, picture};

use crate::editing::{Copies, clipboard_app};
use crate::support::{self, AppHarness as _};

const REFUSED: &str = "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.";
const NO_PICTURE: &str = "No image on clipboard to paste";
const COMMENT: &str = r##"<?xml version="1.0" encoding="UTF-8"?><xfdf xmlns="http://ns.adobe.com/xfdf/" xml:space="preserve"><annots><text page="0" rect="100,100,120,120" name="n1" title="Reviewer" date="D:20261228120000Z" color="#FFD100"><contents>copied elsewhere</contents></text></annots></xfdf>"##;

struct Browser {
    h: Harness<'static, PdfCraftApp>,
    questions: Arc<Mutex<Vec<Answer>>>,
    clipboard: BrowserClipboard,
}

/// An app in a browser over the documents of `pages` pages each, the first in front.
fn browser(pages: &[usize]) -> Browser {
    let questions: Arc<Mutex<Vec<Answer>>> = Arc::default();
    let shared: Arc<Mutex<Option<BrowserClipboard>>> = Arc::default();
    let (asked, made, documents) = (questions.clone(), shared.clone(), pages.to_vec());
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = clipboard_app(&cc.egui_ctx, &Copies::default());
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        for (i, pages) in documents.iter().enumerate() {
            app.open_bytes(&egui::Context::default(), &format!("doc{i}.pdf"), None, support::fixtures::pdf_pages(*pages)).expect("opens");
        }
        app.active = Some(0);
        let asked = asked.clone();
        let clipboard = app.read_clipboard_through(&cc.egui_ctx, Box::new(move |answer| asked.lock().unwrap().push(answer)));
        *made.lock().unwrap() = Some(clipboard);
        app
    });
    h.run_steps(4);
    let clipboard = shared.lock().unwrap().clone().unwrap();
    Browser { h, questions, clipboard }
}

impl Browser {
    /// Edit ▸ Paste of the menu bar.
    fn paste_from_the_menu_bar(&mut self) {
        support::open_menu(&mut self.h, "Edit");
        support::menu_row(&self.h, "Paste").click();
        self.h.run_steps(3);
    }

    /// Paste of the page's menu, opened at `at` of the first page's user space.
    fn paste_from_the_page_s_menu(&mut self, at: [f64; 2]) {
        let app = self.h.state();
        let info = &app.session.get(app.views[0].id).unwrap().info.pages[0];
        let v = info.user_to_view(at[0] as f32, at[1] as f32);
        let pos = app.views[0].page_xform(0).unwrap().norm_to_screen(v[0] / info.width, v[1] / info.height);
        self.h.hover_at(pos);
        self.h.run_steps(1);
        for pressed in [true, false] {
            self.h.event(Event::PointerButton { pos, button: PointerButton::Secondary, pressed, modifiers: Modifiers::NONE });
        }
        self.h.run_steps(2);
        self.h.get_by_role_and_label(Role::MenuItem, "Paste").click();
        self.h.run_steps(3);
    }

    /// Opens the Find bar and puts the keyboard in its field.
    fn find(&mut self) {
        assert!(self.h.execute("edit.find"));
        self.h.run_steps(3);
        self.h.get_by_role_and_label(Role::TextInput, "Find text").click();
        self.h.run_steps(2);
    }

    fn found(&self) -> String {
        self.h.get_by_role_and_label(Role::TextInput, "Find text").value().unwrap_or_default()
    }

    /// The browser answers the question that waits: there is one, and one alone.
    fn answers(&mut self, read: ClipboardRead) {
        let mut questions = std::mem::take(&mut *self.questions.lock().unwrap());
        assert_eq!(questions.len(), 1, "a Paste asks the browser once");
        questions.remove(0).give(read);
        self.h.run_steps(4);
    }

    /// The pictures added to document `i`.
    fn pictures(&self, i: usize) -> usize {
        let app = self.h.state();
        app.session.get(app.views[i].id).unwrap().added().iter().filter(|a| matches!(a.content, AddedContent::Image(_))).count()
    }
}

fn text(text: &str) -> ClipboardRead {
    ClipboardRead { text: Some(text.into()), ..Default::default() }
}

fn blue() -> ClipboardRead {
    ClipboardRead { image: Some(ColorImage::filled([40, 20], Color32::BLUE)), ..Default::default() }
}

fn refused() -> ClipboardRead {
    ClipboardRead { refused: true, ..Default::default() }
}

#[test]
fn a_picture_lands_where_the_page_s_menu_was_opened_once_the_browser_answers() {
    let mut b = browser(&[1]);
    b.paste_from_the_page_s_menu([120.0, 110.0]);
    b.h.run_steps(5);
    assert_eq!(b.pictures(0), 0, "nothing before the browser answers");
    b.answers(blue());
    assert_eq!(b.pictures(0), 1);
    let app = b.h.state();
    let picture = &app.session.get(app.views[0].id).unwrap().page_images(0)[0];
    let center = [(picture.rect[0] + picture.rect[2]) * 0.5, (picture.rect[1] + picture.rect[3]) * 0.5];
    assert!((center[0] - 120.0).abs() < 0.001 && (center[1] - 110.0).abs() < 0.001, "the picture is centred on {center:?}");
    b.h.run_steps(5);
    assert_eq!(b.pictures(0), 1, "pasted once");
}

#[test]
fn edit_paste_takes_the_comments_copied_in_another_program() {
    let mut b = browser(&[1]);
    b.paste_from_the_menu_bar();
    b.answers(text(COMMENT));
    assert_eq!(b.h.state().views[0].session.comments.paste.as_ref().map(|p| p.count), Some(1), "the comment hangs on the pointer");
}

#[test]
fn a_text_field_s_menu_pastes_into_the_field() {
    let mut b = browser(&[1]);
    b.find();
    b.h.get_by_role_and_label(Role::TextInput, "Find text").click_button(PointerButton::Secondary);
    b.h.run_steps(2);
    b.h.get_by_role_and_label(Role::MenuItem, "Paste").click();
    b.h.run_steps(3);
    b.answers(text("copied\r\nelsewhere"));
    assert!(b.found().starts_with("copied") && b.found().ends_with("elsewhere"), "{:?}", b.found());
    assert!(!b.found().contains('\r'), "{:?}", b.found());
}

#[test]
fn a_browser_that_refuses_is_said_and_the_keys_paste_where_they_are_typed() {
    let mut b = browser(&[1]);
    b.paste_from_the_page_s_menu([120.0, 110.0]);
    b.answers(refused());
    assert_eq!(support::shown_notice(&b.h).as_deref(), Some(REFUSED));
    // The Paste ended there: it takes nothing from the next one, which is the Find field's.
    b.find();
    b.h.event(Event::Paste("page".into()));
    b.h.run_steps(3);
    assert_eq!(b.found(), "page");
}

#[test]
fn a_clipboard_with_nothing_to_paste_is_said_like_the_desktop_s() {
    let mut b = browser(&[1]);
    b.paste_from_the_menu_bar();
    b.answers(ClipboardRead::default());
    assert_eq!(support::shown_notice(&b.h).as_deref(), Some(NO_PICTURE));
}

#[test]
fn a_document_that_came_to_the_front_meanwhile_gets_nothing() {
    let mut b = browser(&[1, 1]);
    b.paste_from_the_menu_bar();
    b.h.state_mut().active = Some(1);
    b.h.run_steps(3);
    b.answers(blue());
    assert_eq!((b.pictures(0), b.pictures(1)), (0, 0));
    // And the Paste is over: the keys paste in the document in front.
    b.h.event(Event::PasteImage(Arc::new(ColorImage::filled([40, 20], Color32::RED))));
    b.h.run_steps(4);
    assert_eq!((b.pictures(0), b.pictures(1)), (0, 1));
}

#[test]
fn the_latest_of_two_pastes_is_the_one_answered() {
    let mut b = browser(&[1]);
    b.paste_from_the_menu_bar();
    b.paste_from_the_menu_bar();
    let mut questions = std::mem::take(&mut *b.questions.lock().unwrap());
    assert_eq!(questions.len(), 2);
    let (first, second) = (questions.remove(0), questions.remove(0));
    first.give(blue());
    b.h.run_steps(4);
    assert_eq!(b.pictures(0), 0, "the first one's place was taken");
    second.give(blue());
    b.h.run_steps(4);
    assert_eq!(b.pictures(0), 1);
}

#[test]
fn the_keys_answer_a_paste_the_browser_has_not_read_yet() {
    let mut b = browser(&[1]);
    b.paste_from_the_menu_bar();
    // The browser is still asking the person, who pastes with the keys instead: that is the paste, and the only one.
    b.h.event(Event::PasteImage(Arc::new(ColorImage::filled([40, 20], Color32::RED))));
    b.h.run_steps(4);
    assert_eq!(b.pictures(0), 1);
    b.answers(blue());
    assert_eq!(b.pictures(0), 1, "not pasted a second time");
}

/// Ctrl+V with a picture: the key comes first, eframe gives nothing with it, and the host answers with the picture.
fn ctrl_v_with_a_picture(b: &mut Browser) {
    let ctx = b.h.ctx.clone();
    let answer = b.clipboard.picture_pasted(&ctx);
    b.h.key_press_modifiers(Modifiers::COMMAND, Key::V);
    b.h.run_steps(3);
    answer.give(blue());
    b.h.run_steps(4);
}

#[test]
fn the_keys_paste_a_picture_and_do_not_say_that_there_is_none() {
    let mut b = browser(&[1]);
    ctrl_v_with_a_picture(&mut b);
    assert_eq!(b.pictures(0), 1);
    assert_ne!(support::shown_notice(&b.h).as_deref(), Some(NO_PICTURE));
    assert!(b.questions.lock().unwrap().is_empty(), "the keys never ask the browser, which could ask the person");
}

#[test]
fn the_keys_paste_the_copied_page_once_in_organize_whatever_picture_is_on_the_clipboard() {
    let mut b = browser(&[3]);
    b.h.state_mut().set_option(&egui::Context::default(), "organize", "on").unwrap();
    b.h.run_steps(3);
    b.h.get_by_label("Page 2").click();
    b.h.run_steps(2);
    b.h.event(Event::Copy);
    b.h.run_steps(3);
    assert!(b.h.state().page_clipboard.is_some(), "the page is copied");
    ctrl_v_with_a_picture(&mut b);
    let app = b.h.state();
    assert_eq!(app.session.get(app.views[0].id).unwrap().info.pages.len(), 4);
}

#[test]
fn a_clipboard_s_picture_is_read_and_one_that_cannot_be_has_no_pixel() {
    let mut png = Vec::new();
    image::RgbaImage::from_pixel(3, 2, image::Rgba([10, 20, 30, 255]))
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .unwrap();
    let read = picture(&png);
    assert_eq!((read.size, read.pixels[5]), ([3, 2], Color32::from_rgb(10, 20, 30)));
    assert_eq!(picture(b"not a picture").size, [0, 0]);
    // The app says so, as it does on the desktop.
    let mut b = browser(&[1]);
    b.paste_from_the_menu_bar();
    b.answers(ClipboardRead { image: Some(picture(b"not a picture")), ..Default::default() });
    assert_eq!(support::shown_notice(&b.h).as_deref(), Some("the clipboard image is empty, malformed or exceeds size limits"));
}
