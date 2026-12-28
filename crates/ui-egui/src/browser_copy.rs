// //// Neoffice — added file (no upstream equivalent): a picture copied to the clipboard in a browser, which takes it later.

//! Copying a picture (Copy Image, Ctrl+C with a picture selected, Take a Snapshot) in a browser. The app's browser clipboard
//! ([`crate::AppServices::system`]) sends out text alone: a picture was refused before the browser was even asked, and the notice
//! said that "none of the formats can be put on the clipboard".
//!
//! A page may put a picture there itself (`navigator.clipboard.write`), as PNG and while it is the person's gesture. So a host
//! that has such a clipboard hands over how to do it ([`PdfCraftApp::write_pictures_through`]), and is given the PNG in the frame
//! of the click or of the key. The browser answers later: a copy is said to be done at once, as on the desktop, and a browser that
//! would not take it is said when it answers ([`Put::refused`]).
//!
//! Cut takes the picture off the page at once, as on the desktop: when the browser then refuses it, that is said, and Undo puts the
//! picture back.
//!
//! A page puts no file on the clipboard. Where the desktop copies a picture as the file it is stored as (Ctrl+C, Copy Image in
//! Original Format), a browser gets the picture itself, and the page's menu has the one row that says so.
//!
//! To be taken out when the app's own browser clipboard takes pictures.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use craft::platform::clipboard::{Clipboard, ClipboardError, EventClipboard, Flavor, RGBA8, TEXT};
use egui::Context;

use crate::PdfCraftApp;

/// Said when the browser did not take the picture.
const REFUSED: &str = "The image was not copied: the browser did not let the editor write to the clipboard.";

/// How a host puts a picture (a PNG file's bytes) on its browser's clipboard: called in the frame of the click or of the key.
pub type PutPictureFn = Box<dyn FnMut(Vec<u8>, Put) + Send>;

/// Where the host says that the browser did not take a picture; dropped when it did.
pub struct Put {
    refused: Arc<AtomicBool>,
    ctx: Context,
}

impl Put {
    /// The browser did not put the picture on the clipboard: the app says so on its next frame.
    pub fn refused(self) {
        self.refused.store(true, Ordering::Relaxed);
        self.ctx.request_repaint();
    }
}

/// The app's side of a browser's clipboard for pictures; without one (the desktop) it does nothing.
#[derive(Default)]
pub(crate) struct BrowserCopy {
    refused: Option<Arc<AtomicBool>>,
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
        let refused = Arc::new(AtomicBool::new(false));
        self.browser_copy.refused = Some(refused.clone());
        let (pass, out, wake) = (ctx.clone(), ctx.clone(), ctx.clone());
        let clipboard = EventClipboard::new(
            move || pass.cumulative_pass_nr(),
            move |flavors: &[Flavor]| {
                let (index, flavor) = flavors.iter().enumerate().find(|(_, f)| f.mime == TEXT || f.mime == RGBA8).ok_or(ClipboardError::NoFormat)?;
                if flavor.mime == TEXT {
                    out.copy_text(String::from_utf8_lossy(&flavor.data).into_owned());
                } else {
                    put(png(flavor)?, Put { refused: refused.clone(), ctx: out.clone() });
                }
                Ok(index)
            },
        );
        self.clipboard = Clipboard::new(clipboard.with_wake(move || wake.request_repaint()));
    }

    /// Whether the app copies to a browser's clipboard, which takes a picture and no file.
    pub(crate) fn copies_in_a_browser(&self) -> bool {
        self.browser_copy.refused.is_some()
    }

    /// Says that the browser did not take the last picture, once it has answered.
    pub(crate) fn take_refused_copy(&mut self) {
        if self.browser_copy.refused.as_ref().is_some_and(|refused| refused.swap(false, Ordering::Relaxed)) {
            self.notify_tr(REFUSED);
        }
    }
}
