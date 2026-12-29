// //// Neoffice — added file (no upstream equivalent): a picture copied in a browser (`browser_copy.rs`), a PDF made there from the
// clipboard (`create_from_clipboard`), and the menu of a text field in the person's language.
//! Here the test is the browser: what the app puts on the clipboard comes as PNG files in a list, the app's questions about the
//! clipboard in another, and each test answers when it likes: a copy is said to be done when the browser took it, not before. The clipboard behind the app is the web build's (`EventClipboard`).

use std::sync::{Arc, Mutex};

use egui::accesskit::Role;
use egui::{Color32, ColorImage, Event, Key, PointerButton, Pos2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use image::{Rgba, RgbaImage};
use pdfcraft_engine::Session;
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::browser_copy::Put;
use pdfcraft_ui_egui::browser_paste::{Answer, ClipboardRead};

use crate::control::new_app;
use crate::editing::{Copies, clipboard_app, encrypted};
use crate::support::{self, AppHarness as _};

const NOT_COPIED: &str = "The image was not copied: the browser did not let the editor write to the clipboard.";
const NOT_CREATED: &str = "No PDF was created: the browser did not let the editor read the clipboard.";
const COPIED: &str = "The image has been copied (40 × 30 pixels)";
const NOTHING: &str = "The clipboard has no image or text";
const NOT_SELECTED: &str = "Select text, a picture or a comment to copy";
const PROTECTED: &str = "The document's security settings don't allow copying text and images";

/// The PNG files the app gave the browser for its clipboard, and where the browser answers for each.
type Pictures = Arc<Mutex<Vec<(Vec<u8>, Put)>>>;

struct Browser {
    h: Harness<'static, PdfCraftApp>,
    pictures: Pictures,
    questions: Arc<Mutex<Vec<Answer>>>,
}

/// A 40 × 30 picture, see-through at one corner.
fn picture() -> RgbaImage {
    let mut pixels = RgbaImage::from_pixel(40, 30, Rgba([10, 200, 30, 255]));
    pixels.put_pixel(0, 0, Rgba([200, 100, 50, 128]));
    pixels
}

/// An app in a browser, over a PDF of [`picture`].
fn browser() -> Browser {
    browser_with(|ctx| clipboard_app(ctx, &Copies::default()))
}

/// [`browser`] over the app `new` makes.
fn browser_with(new: impl Fn(&egui::Context) -> PdfCraftApp + 'static) -> Browser {
    browser_over(pdf(), new)
}

/// A PDF of [`picture`].
fn pdf() -> Vec<u8> {
    let mut png = std::io::Cursor::new(Vec::new());
    picture().write_to(&mut png, image::ImageFormat::Png).unwrap();
    Session::new().create_from_images(&[("p.png".into(), png.into_inner())]).unwrap().to_vec()
}

/// [`browser_with`] over the document `pdf`.
fn browser_over(pdf: Vec<u8>, new: impl Fn(&egui::Context) -> PdfCraftApp + 'static) -> Browser {
    let (pictures, questions) = (Pictures::default(), Arc::<Mutex<Vec<Answer>>>::default());
    let (put, asked) = (pictures.clone(), questions.clone());
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 1500.0)).build_eframe(move |cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = new(&cc.egui_ctx);
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "pic.pdf", None, pdf.clone()).expect("opens");
        let (put, asked) = (put.clone(), asked.clone());
        app.write_pictures_through(&cc.egui_ctx, Box::new(move |png, answer| put.lock().unwrap().push((png, answer))));
        app.read_clipboard_through(&cc.egui_ctx, Box::new(move |answer| asked.lock().unwrap().push(answer)));
        app
    });
    h.run_steps(4);
    Browser { h, pictures, questions }
}

impl Browser {
    /// The middle of the page, which the picture fills.
    fn on_the_picture(&self) -> Pos2 {
        self.h.state().views[0].page_screen_rect(0).expect("on screen").center()
    }

    fn click(&mut self, pos: Pos2, button: PointerButton) {
        self.h.hover_at(pos);
        self.h.run_steps(1);
        for pressed in [true, false] {
            self.h.event(Event::PointerButton { pos, button, pressed, modifiers: Default::default() });
        }
        self.h.run_steps(2);
    }

    /// The one picture given to the browser, and where it answers.
    fn copied(&mut self) -> (RgbaImage, Put) {
        let mut pictures = std::mem::take(&mut *self.pictures.lock().unwrap());
        assert_eq!(pictures.len(), 1, "one picture for one copy; the app says {:?}", support::shown_notice(&self.h));
        let (png, put) = pictures.remove(0);
        (image::load_from_memory_with_format(&png, image::ImageFormat::Png).expect("a PNG file").into_rgba8(), put)
    }

    /// The browser answers the question that waits: there is one, and one alone.
    fn answers(&mut self, read: ClipboardRead) {
        let mut questions = std::mem::take(&mut *self.questions.lock().unwrap());
        assert_eq!(questions.len(), 1, "the browser is asked once; the app says {:?}", support::shown_notice(&self.h));
        questions.remove(0).give(read);
        self.h.run_steps(4);
    }

    /// Copy Image from the menu of the picture.
    fn copy_image(&mut self) {
        self.click(self.on_the_picture(), PointerButton::Secondary);
        self.h.get_by_label("Copy Image").click();
        self.h.run_steps(3);
    }

    fn says(&self) -> Option<String> {
        support::shown_notice(&self.h)
    }

    fn documents(&self) -> usize {
        self.h.state().views.len()
    }
}

#[test]
fn copy_image_gives_the_browser_the_picture_s_own_pixels() {
    let mut b = browser();
    b.copy_image();
    let (copied, put) = b.copied();
    assert_eq!(copied, picture(), "at its own size, the see-through corner as it is in the picture");
    assert_eq!(b.says(), None, "the browser has not answered");
    put.taken();
    b.h.run_steps(3);
    assert_eq!(b.says().as_deref(), Some(COPIED));
}

#[test]
fn a_browser_that_does_not_take_the_picture_is_said_and_that_alone() {
    let mut b = browser();
    b.copy_image();
    assert_eq!(b.says(), None, "a copy the browser may refuse is not said to be done");
    b.copied().1.refused();
    b.h.run_steps(3);
    assert_eq!(b.says().as_deref(), Some(NOT_COPIED));
}

/// The clipboard holds the last picture: what is said is what became of that one.
#[test]
fn the_answer_for_an_earlier_picture_is_not_the_last_one_s() {
    let mut b = browser();
    b.copy_image();
    let first = b.copied().1;
    b.copy_image();
    let last = b.copied().1;
    first.refused();
    b.h.run_steps(3);
    assert_eq!(b.says(), None);
    last.taken();
    b.h.run_steps(3);
    assert_eq!(b.says().as_deref(), Some(COPIED));
}

#[test]
fn the_copy_keys_give_the_browser_the_selected_picture() {
    let mut b = browser();
    b.click(b.on_the_picture(), PointerButton::Primary);
    assert!(b.h.state().views[0].session.picked_image.is_some(), "the click selects the picture");
    b.h.event(Event::Copy);
    b.h.run_steps(3);
    let (copied, put) = b.copied();
    assert_eq!(copied, picture());
    put.taken();
    b.h.run_steps(3);
    assert_eq!(b.says().as_deref(), Some(COPIED));
}

/// The keys with nothing selected: in Edit a PDF and in the page as it opens, what is missing is said. A document that withholds
/// copying keeps its own reason.
#[test]
fn the_copy_keys_with_nothing_selected_blame_the_security_of_a_protected_document_alone() {
    let withheld = encrypted(pdf(), pdfcraft_cos::Algorithm::Aes256, "", "owner", -1 ^ 0b1_0000);
    for (pdf, quick, said) in [(pdf(), "edit-text", NOT_SELECTED), (pdf(), "select", NOT_SELECTED), (withheld, "select", PROTECTED)] {
        let mut b = browser_over(pdf, |ctx| clipboard_app(ctx, &Copies::default()));
        b.h.set_option("quick", quick).unwrap();
        b.h.run_steps(3);
        b.h.event(Event::Copy);
        b.h.run_steps(3);
        assert_eq!(b.says().as_deref(), Some(said), "with the {quick} tool");
        assert!(b.pictures.lock().unwrap().is_empty());
    }
}

#[test]
fn a_picture_cut_from_the_page_goes_to_the_browser() {
    let mut b = browser();
    b.h.set_option("quick", "edit-text").unwrap();
    b.h.run_steps(3);
    b.click(b.on_the_picture(), PointerButton::Secondary);
    b.h.get_by_label("Cut Image").click();
    b.h.run_steps(3);
    assert_eq!(b.copied().0, picture());
    let app = b.h.state();
    assert!(app.session.get(app.views[0].id).unwrap().page_images(0).is_empty(), "then taken off the page");
}

#[test]
fn the_page_s_menu_offers_no_copy_as_a_file_in_a_browser() {
    let mut b = browser();
    b.click(b.on_the_picture(), PointerButton::Secondary);
    assert!(b.h.query_by_label("Copy Image").is_some());
    assert!(b.h.query_by_label("Copy Image in Original Format").is_none(), "a page puts no file on the clipboard");
}

#[test]
fn a_snapshot_goes_to_the_browser() {
    let mut b = browser();
    b.h.set_option("quick", "snapshot").unwrap();
    b.h.run_steps(2);
    let page = b.h.state().views[0].page_screen_rect(0).expect("on screen");
    let (from, to) = (page.lerp_inside(egui::vec2(0.25, 0.25)), page.lerp_inside(egui::vec2(0.75, 0.75)));
    b.h.hover_at(from);
    b.h.run_steps(1);
    b.h.drag_at(from);
    b.h.run_steps(1);
    b.h.hover_at(to);
    b.h.run_steps(1);
    b.h.drop_at(to);
    b.h.run_steps(3);
    let (copied, put) = b.copied();
    let size = b.h.state().last_snapshot.as_ref().map(|(w, h, _)| (*w, *h));
    assert_eq!(Some(copied.dimensions()), size);
    assert_eq!(b.says(), None, "the browser has not answered");
    put.taken();
    b.h.run_steps(3);
    assert_eq!(b.says(), size.map(|(w, h)| format!("The selected area has been copied ({w} × {h} pixels)")));
}

#[test]
fn text_is_still_copied_through_egui() {
    let mut b = browser();
    b.h.state_mut().set_option(&egui::Context::default(), "language", "en").unwrap();
    assert!(b.h.execute("edit.find"));
    b.h.run_steps(3);
    b.h.get_by_role_and_label(Role::TextInput, "Find text").click();
    b.h.run_steps(2);
    b.h.event(Event::Text("words".into()));
    b.h.run_steps(2);
    b.h.key_press_modifiers(egui::Modifiers::COMMAND, Key::A);
    b.h.run_steps(1);
    b.h.event(Event::Copy);
    b.h.step();
    let copied = b.h.output().platform_output.commands.iter().any(|c| matches!(c, egui::OutputCommand::CopyText(text) if text == "words"));
    assert!(copied, "{:?}", b.h.output().platform_output.commands);
    assert!(b.pictures.lock().unwrap().is_empty());
}

#[test]
fn a_pdf_is_made_from_the_picture_the_browser_reads() {
    let mut b = browser();
    assert!(b.h.execute("create.clipboard"));
    b.h.run_steps(3);
    assert_eq!(b.documents(), 1, "nothing before the browser answers");
    b.answers(ClipboardRead { image: Some(ColorImage::filled([48, 24], Color32::BLUE)), ..Default::default() });
    assert_eq!(b.documents(), 2, "the app says {:?}", support::shown_notice(&b.h));
    let app = b.h.state();
    let doc = app.session.get(app.views[1].id).unwrap();
    let (width, height, pixels) = doc.page_image_rgba(0, 0).expect("the picture is on the page");
    assert_eq!((width, height, pixels[..4].to_vec()), (48, 24, vec![0, 0, 255, 255]));
    assert_eq!(app.active, Some(1), "the new document is in front");
}

#[test]
fn a_pdf_is_made_from_the_text_the_browser_reads() {
    let mut b = browser();
    assert!(b.h.execute("create.clipboard"));
    b.h.run_steps(3);
    b.answers(ClipboardRead { text: Some("Two words".into()), ..Default::default() });
    assert_eq!(b.documents(), 2, "the app says {:?}", support::shown_notice(&b.h));
    let app = b.h.state();
    let doc = app.session.get(app.views[1].id).unwrap();
    assert_eq!((doc.name.as_str(), doc.info.pages.len(), doc.page_images(0).len()), ("Clipboard.pdf", 1, 0));
}

#[test]
fn a_browser_that_reads_nothing_or_refuses_makes_no_pdf_and_the_reason_is_said() {
    let unreadable = "Couldn't create a PDF: the clipboard image is empty, malformed or exceeds size limits";
    for (read, said) in [
        (ClipboardRead::default(), NOTHING),
        (ClipboardRead { text: Some(" \n".into()), ..Default::default() }, NOTHING),
        (ClipboardRead { refused: true, ..Default::default() }, NOT_CREATED),
        (ClipboardRead { image: Some(ColorImage::new([0, 0], Vec::new())), ..Default::default() }, unreadable),
    ] {
        let mut b = browser();
        assert!(b.h.execute("create.clipboard"));
        b.h.run_steps(3);
        b.answers(read);
        assert_eq!(b.documents(), 1);
        assert_eq!(support::shown_notice(&b.h).as_deref(), Some(said));
        // It was no Paste: nothing is left waiting for the keys.
        assert_eq!(b.h.state().session.get(b.h.state().views[0].id).unwrap().added().len(), 0);
    }
}

/// The menu of a text field is the framework's, whose words are commands: they follow the language like every other label, on a host
/// that gives the framework the interface's catalogs, as the app's own does.
#[test]
fn the_menu_of_a_text_field_speaks_the_person_s_language() {
    if support::skip_without_catalogs("the_menu_of_a_text_field_speaks_the_person_s_language") {
        return;
    }
    let mut b = browser_with(|_| new_app());
    b.h.state_mut().set_option(&egui::Context::default(), "language", "fr").unwrap();
    assert!(b.h.execute("edit.find"));
    b.h.run_steps(3);
    let field = b.h.get_by(|n| n.role() == Role::TextInput && n.is_focused()).rect().center();
    b.click(field, PointerButton::Secondary);
    let rows: Vec<String> = b.h.query_all_by(|n| n.role() == Role::MenuItem).filter_map(|n| n.accesskit_node().label()).collect();
    for word in ["Annuler", "Rétablir", "Couper", "Copier", "Coller", "Supprimer", "Tout sélectionner"] {
        assert!(rows.iter().any(|row| row == word), "{word} in {rows:?}");
    }
    for word in ["Undo", "Redo", "Cut", "Copy", "Paste", "Delete", "Select All"] {
        assert!(!rows.iter().any(|row| row == word), "{word} in {rows:?}");
    }
}
