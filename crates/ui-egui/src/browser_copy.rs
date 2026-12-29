// //// Neoffice — added file (no upstream equivalent): a picture copied to the clipboard in a browser, which takes it later.

//! Copying a picture (Copy Image, Ctrl+C with a picture selected, Take a Snapshot) in a browser. The app's browser clipboard
//! ([`crate::AppServices::system`]) sends out text alone: a picture was refused before the browser was even asked, and the notice
//! said that "none of the formats can be put on the clipboard".
//!
//! A page may put a picture there itself (`navigator.clipboard.write`), as PNG and while it is the person's gesture. So a host
//! that has such a clipboard hands over how to do it ([`PdfCraftApp::write_pictures_through`]), and is given the PNG in the frame
//! of the click or of the key. The browser answers later, and only then is the copy said to be done ([`Put::taken`]) or not
//! ([`Put::refused`]): never the one and then the other.
//!
//! Cut takes the picture off the page at once, as on the desktop: when the browser then refuses it, that is said, and Undo puts the
//! picture back.
//!
//! A page puts no file on the clipboard. Where the desktop copies a picture as the file it is stored as (Ctrl+C, Copy Image in
//! Original Format), a browser gets the picture itself, and the page's menu has the one row that says so.
//!
//! To be taken out when the app's own browser clipboard takes pictures.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use craft::platform::clipboard::{Clipboard, ClipboardError, EventClipboard, Flavor, RGBA8, TEXT};
use egui::Context;

use crate::PdfCraftApp;

/// Said when the browser did not take the picture.
const REFUSED: &str = "The image was not copied: the browser did not let the editor write to the clipboard.";

/// How a host puts a picture (a PNG file's bytes) on its browser's clipboard: called in the frame of the click or of the key.
pub type PutPictureFn = Box<dyn FnMut(Vec<u8>, Put) + Send>;

/// Where the host says what became of a picture, once the browser has answered.
pub struct Put {
    pictures: Pictures,
    picture: u64,
    ctx: Context,
}

impl Put {
    /// The browser put the picture on the clipboard: the app says so on its next frame.
    pub fn taken(self) {
        self.answer(true);
    }

    /// The browser did not put the picture on the clipboard: the app says so on its next frame.
    pub fn refused(self) {
        self.answer(false);
    }

    /// A picture copied after this one has taken its place: nothing is said of this one then.
    fn answer(self, taken: bool) {
        let mut state = self.pictures.state();
        if state.last == self.picture {
            state.taken = Some(taken);
        }
        drop(state);
        self.ctx.request_repaint();
    }
}

/// The last picture given to the browser, and what became of it.
#[derive(Default)]
struct State {
    last: u64,
    /// Said once the browser has taken it.
    copied: Option<String>,
    /// The browser's answer, until the app has said it.
    taken: Option<bool>,
}

/// The pictures given to the browser, shared by the app and by the host's answers.
#[derive(Clone, Default)]
struct Pictures(Arc<Mutex<State>>);

impl Pictures {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// A picture whose answer is to come; the one before it, if it still waits, is forgotten.
    fn expect(&self, ctx: &Context) -> Put {
        let mut state = self.state();
        *state = State { last: state.last.wrapping_add(1), ..State::default() };
        Put { pictures: self.clone(), picture: state.last, ctx: ctx.clone() }
    }
}

/// The app's side of a browser's clipboard for pictures; without one (the desktop) it does nothing.
#[derive(Default)]
pub(crate) struct BrowserCopy {
    pictures: Option<Pictures>,
}

/// The picture of an [`RGBA8`] flavour as a PNG file, for a browser. The clipboard's own limits apply, not those of a pasted
/// picture: a page scanned at 600 dpi can be copied. Packed for speed, since the person waits for it.
fn png(flavor: &Flavor) -> Result<Vec<u8>, ClipboardError> {
    use craft_image_codecs::{ChannelLayout, EncodeOptions, Format, Image, PngCompression, encode};
    let image = flavor.rgba8_image().ok_or(ClipboardError::BadImage)?;
    let options = EncodeOptions { png_compression: PngCompression::Fast, ..EncodeOptions::default() };
    Image::from_u8(image.width, image.height, ChannelLayout::Rgba, image.rgba)
        .and_then(|image| encode(&image, Format::Png, &options))
        .map_err(|e| ClipboardError::Other(e.to_string()))
}

impl PdfCraftApp {
    /// Have the pictures the app copies put on the clipboard through `put`, in a browser. Text goes out as before, through egui.
    pub fn write_pictures_through(&mut self, ctx: &Context, mut put: PutPictureFn) {
        let pictures = Pictures::default();
        self.browser_copy.pictures = Some(pictures.clone());
        let (pass, out, wake) = (ctx.clone(), ctx.clone(), ctx.clone());
        let clipboard = EventClipboard::new(
            move || pass.cumulative_pass_nr(),
            move |flavors: &[Flavor]| {
                let (index, flavor) = flavors.iter().enumerate().find(|(_, f)| f.mime == TEXT || f.mime == RGBA8).ok_or(ClipboardError::NoFormat)?;
                if flavor.mime == TEXT {
                    out.copy_text(String::from_utf8_lossy(&flavor.data).into_owned());
                } else {
                    put(png(flavor)?, pictures.expect(&out));
                }
                Ok(index)
            },
        );
        self.clipboard = Clipboard::new(clipboard.with_wake(move || wake.request_repaint()));
    }

    /// Whether the app copies to a browser's clipboard, which takes a picture and no file.
    pub(crate) fn copies_in_a_browser(&self) -> bool {
        self.browser_copy.pictures.is_some()
    }

    /// Says that a picture has been copied: at once on the desktop, whose clipboard has it by then, and in a browser once that one
    /// has taken it.
    pub(crate) fn notify_picture_copied(&mut self, template: &str, args: &[(&str, &str)]) {
        match &self.browser_copy.pictures {
            Some(pictures) => pictures.state().copied = Some(crate::i18n::fmt(tl!(template), args)),
            None => self.notify_fmt(template, args),
        }
    }

    /// Says what became of the last picture, once the browser has answered. A snapshot taken through automation has no words of
    /// its own: only a refusal is said then.
    pub(crate) fn take_copy_answer(&mut self) {
        let Some(pictures) = &self.browser_copy.pictures else { return };
        let (taken, copied) = {
            let mut state = pictures.state();
            let Some(taken) = state.taken.take() else { return };
            (taken, state.copied.take())
        };
        if !taken {
            self.notify_tr(REFUSED);
        } else if let Some(copied) = copied {
            self.notify(copied);
        }
    }
}
