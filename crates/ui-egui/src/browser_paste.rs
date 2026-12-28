// //// Neoffice — added file (no upstream equivalent): Paste of a menu where the clipboard answers later, in a browser.

//! Paste of a menu (Edit ▸ Paste, a page's menu, a text field's) asks the platform for the clipboard
//! ([`egui::ViewportCommand::RequestPaste`]) and is given it as a paste event. eframe answers that on the desktop alone: its
//! web runner drops the request, so a menu's Paste did nothing in a browser and said nothing, and the Paste left waiting then
//! took the next Ctrl+V from wherever it was typed. A page may read the clipboard outside a paste of the browser's own, but only
//! by asking (`navigator.clipboard`), and the answer comes later, once the person allowed it if the browser asks them.
//!
//! So a host that has such a clipboard hands over how to ask it ([`PdfCraftApp::read_clipboard_through`]). The request is taken
//! out of the frame's output and the browser asked in that same frame, while it is the person's gesture. What it read enters a
//! later frame's input as the paste event the desktop gives for the same clipboard: its text, else its picture, else an empty
//! paste. From there on nothing differs from the desktop: the framework hands it to the text field or to the page the Paste was
//! chosen on, at the point of its menu.
//!
//! - The browser didn't let the page read: a notice says which keys paste, which a browser always allows.
//! - Another document came to the front meanwhile: nothing is pasted into it.
//! - Either way an empty paste goes in, for the Paste that waits in the framework to end there.
//! - The person pasted with the keys before the browser answered: that is the paste, and the answer is dropped.
//!
//! The keys had a gap of their own, which that notice would send people into: of a paste event eframe reads the text alone, so
//! Ctrl+V with a picture said that there was none on the clipboard. The host hands that picture over too
//! ([`BrowserClipboard::picture_pasted`]).
//!
//! File ▸ Create ▸ PDF from Clipboard reads the clipboard at once on the desktop. A browser is asked for it the same way as for a
//! Paste, and the document is made when it answers, whatever document came to the front meanwhile.
//!
//! To be taken out when eframe's web runner answers `RequestPaste` and reads pictures.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use craft::ui::runtime::commands::{FireSource, Fired};
use egui::{ColorImage, Context, Event, FullOutput, RawInput, ViewportCommand};
use pdfcraft_engine::DocId;

use crate::PdfCraftApp;
use crate::create_ui::{Clip, MAX_IMAGE_BYTES, MAX_IMAGE_SIDE};

/// Said when the browser did not let the page read the clipboard (the words of the other Craft editors' browser builds).
const REFUSED: &str = "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.";
/// Said when that leaves a new document without its contents.
const NOT_CREATED: &str = "No PDF was created: the browser did not let the editor read the clipboard.";

/// The system clipboard as the browser read it.
#[derive(Clone, Default)]
pub struct ClipboardRead {
    /// Its plain text, when it held some.
    pub text: Option<String>,
    /// Its picture, when it held one ([`picture`]).
    pub image: Option<ColorImage>,
    /// The browser did not read it: the person said no, or the browser or the page around the editor does not allow it.
    pub refused: bool,
}

/// How a host has its browser read the clipboard: called in the frame of the click, it answers when it can.
pub type AskClipboardFn = Box<dyn Fn(Answer) + Send + Sync>;

/// Where the host puts what the browser read, for the Paste that asked.
pub struct Answer {
    clipboard: BrowserClipboard,
    paste: u64,
    ctx: Context,
}

impl Answer {
    /// Hands `read` to the Paste that asked and wakes the app. A Paste chosen after it has taken its place: dropped then.
    pub fn give(self, read: ClipboardRead) {
        if let Some(waiting) = self.clipboard.state().waiting.as_mut().filter(|w| w.paste == self.paste) {
            waiting.read = Some(read);
        }
        self.ctx.request_repaint();
    }
}

/// What the clipboard is read for.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Purpose {
    /// A menu's Paste.
    Paste,
    /// The picture of a paste event (Ctrl+V).
    Keys,
    /// A new document (Create ▸ PDF from Clipboard).
    Document,
}

/// A clipboard the browser is still reading.
struct Waiting {
    paste: u64,
    /// The document in front when it was asked.
    document: Option<DocId>,
    purpose: Purpose,
    read: Option<ClipboardRead>,
}

#[derive(Default)]
struct State {
    /// The document in front, as the app said at the start of the frame.
    document: Option<DocId>,
    last: u64,
    waiting: Option<Waiting>,
}

/// The browser's clipboard, shared by the app, by what sees its requests and by the host's listeners.
#[derive(Clone, Default)]
pub struct BrowserClipboard(Arc<Mutex<State>>);

impl BrowserClipboard {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A clipboard whose content is to come; the one before it, if it still waits, is forgotten.
    fn expect(&self, ctx: &Context, purpose: Purpose) -> Answer {
        let mut state = self.state();
        state.last = state.last.wrapping_add(1);
        let paste = state.last;
        state.waiting = Some(Waiting { paste, document: state.document, purpose, read: None });
        Answer { clipboard: self.clone(), paste, ctx: ctx.clone() }
    }

    /// The host calls this in the browser's paste event when it carries a picture and no text, and answers once it has read it.
    pub fn picture_pasted(&self, ctx: &Context) -> Answer {
        self.expect(ctx, Purpose::Keys)
    }

    /// The paste that was read, once.
    fn arrived(&self) -> Option<Waiting> {
        self.state().waiting.take_if(|w| w.read.is_some())
    }
}

/// The app's side of the browser's clipboard; without one (the desktop) it does nothing.
#[derive(Default)]
pub(crate) struct BrowserPaste {
    clipboard: Option<BrowserClipboard>,
    /// How the browser is asked.
    ask: Option<Arc<AskClipboardFn>>,
    /// The empty paste this frame was given ends a Paste that was already answered for.
    ended: bool,
}

/// Has the browser read its clipboard for the Paste of a menu, which eframe's web runner leaves unanswered.
struct AnswerRequests {
    clipboard: BrowserClipboard,
    ask: Arc<AskClipboardFn>,
}

impl egui::Plugin for AnswerRequests {
    fn debug_name(&self) -> &'static str {
        "neoffice_browser_paste"
    }

    fn output_hook(&mut self, ctx: &Context, output: &mut FullOutput) {
        let mut asked = false;
        for viewport in output.viewport_output.values_mut() {
            viewport.commands.retain(|command| {
                let paste = matches!(command, ViewportCommand::RequestPaste);
                asked |= paste;
                !paste
            });
        }
        if asked {
            (self.ask)(self.clipboard.expect(ctx, Purpose::Paste));
        }
    }
}

/// The picture `bytes` hold (a clipboard's `image/png`), for a paste. One that can't be read, or is larger than the app pastes,
/// comes out without a pixel, which the app says like the desktop's.
pub fn picture(bytes: &[u8]) -> ColorImage {
    use craft_image_codecs::{DecodeOptions, Limits, decode_with};
    let read = || {
        let (side, most) = (u32::try_from(MAX_IMAGE_SIDE).ok()?, u64::try_from(MAX_IMAGE_BYTES).ok()?);
        let limits = Limits::new(side, side, most / 4, most);
        let image = decode_with(bytes, &DecodeOptions { limits, ..DecodeOptions::default() }).ok()?;
        let size = [usize::try_from(image.width()).ok()?, usize::try_from(image.height()).ok()?];
        let rgba = image.to_rgba8();
        (rgba.len() == size[0].checked_mul(size[1])?.checked_mul(4)?).then(|| ColorImage::from_rgba_unmultiplied(size, &rgba))
    };
    read().unwrap_or_else(|| ColorImage::new([0, 0], Vec::new()))
}

impl PdfCraftApp {
    /// Have a menu's Paste read the clipboard through `ask`, in a browser. The clipboard given back takes what the host's own
    /// paste events carry.
    pub fn read_clipboard_through(&mut self, ctx: &Context, ask: AskClipboardFn) -> BrowserClipboard {
        let (clipboard, ask) = (BrowserClipboard::default(), Arc::new(ask));
        self.browser_paste.clipboard = Some(clipboard.clone());
        self.browser_paste.ask = Some(ask.clone());
        ctx.add_plugin(AnswerRequests { clipboard: clipboard.clone(), ask });
        clipboard
    }

    /// Has the browser read its clipboard for a new document, in the frame of the click; `false` on the desktop, which reads its own.
    pub(crate) fn ask_the_browser_for_a_document(&self, ctx: &Context) -> bool {
        let BrowserPaste { clipboard: Some(clipboard), ask: Some(ask), .. } = &self.browser_paste else { return false };
        ask(clipboard.expect(ctx, Purpose::Document));
        true
    }

    /// Before this frame's commands run: the document they and the frame's requests are for.
    pub(crate) fn note_the_document_in_front(&self) {
        if let Some(clipboard) = &self.browser_paste.clipboard {
            clipboard.state().document = self.active_ids().map(|(_, id)| id);
        }
    }

    /// Puts what the browser read into this frame's input, as the paste event the desktop gives.
    pub(crate) fn take_browser_paste(&mut self, raw: &mut RawInput) {
        self.browser_paste.ended = false;
        let Some(clipboard) = &self.browser_paste.clipboard else { return };
        if raw.events.iter().any(|event| matches!(event, Event::Paste(_) | Event::PasteImage(_))) {
            // The person pasted with the keys while the browser was still at it (it may be asking them): that is the paste.
            clipboard.state().waiting.take_if(|w| w.purpose == Purpose::Paste);
        }
        let Some(waiting) = clipboard.arrived() else { return };
        let Some(read) = waiting.read else { return };
        if waiting.purpose == Purpose::Document {
            self.create_from_browser(read);
            return;
        }
        let elsewhere = waiting.document != self.active_ids().map(|(_, id)| id);
        if waiting.purpose == Purpose::Keys && (elsewhere || !self.pastes_on_the_page()) {
            return;
        }
        if read.refused || elsewhere {
            if !elsewhere {
                self.notify_tr(REFUSED);
            }
            self.browser_paste.ended = true;
            raw.events.push(Event::Paste(String::new()));
            return;
        }
        raw.events.push(match (read.text.filter(|text| !text.is_empty()), read.image) {
            (Some(text), _) => Event::Paste(text.replace("\r\n", "\n")),
            (None, Some(image)) => Event::PasteImage(Arc::new(image)),
            (None, None) => Event::Paste(String::new()),
        });
    }

    /// The new document of what the browser read, taken as the desktop takes its clipboard: the text, else the picture.
    fn create_from_browser(&mut self, read: ClipboardRead) {
        if read.refused {
            self.notify_tr(NOT_CREATED);
            return;
        }
        let text = read.text.filter(|text| !text.trim().is_empty()).map(|text| Clip::Text(text.replace("\r\n", "\n")));
        self.create_from_what_was_read(text.or_else(|| {
            read.image.map(|image| Clip::Image {
                width: image.size[0],
                height: image.size[1],
                rgba: image.pixels.iter().flat_map(egui::Color32::to_srgba_unmultiplied).collect(),
            })
        }));
    }

    /// Whether the Paste `fired` is already answered for, and has nothing to do or to say: the empty paste that ends one the
    /// browser refused, or the keys whose picture the host is still reading.
    pub(crate) fn is_answered_paste(&self, fired: &Fired) -> bool {
        match &fired.pasted {
            Some(pasted) => self.browser_paste.ended && pasted.image.is_none() && pasted.text.as_deref().is_none_or(str::is_empty),
            None => {
                fired.source == FireSource::Key
                    && self.browser_paste.clipboard.as_ref().is_some_and(|c| c.state().waiting.as_ref().is_some_and(|w| w.purpose == Purpose::Keys))
            }
        }
    }

    /// Whether Paste is the page's: in Organize it is the copied pages', in Prepare a form the copied fields'.
    fn pastes_on_the_page(&self) -> bool {
        !self.is_preparing() && self.active.and_then(|i| self.views.get(i)).is_some_and(|v| !v.organize)
    }
}
