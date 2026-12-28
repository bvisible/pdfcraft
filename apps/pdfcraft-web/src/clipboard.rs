// //// Neoffice — added file (no upstream equivalent): the browser's clipboard for a menu's Paste and for a pasted picture, which
// eframe's web runner leaves out (`pdfcraft_ui_egui::browser_paste` says why, and when this goes).

//! Reads the browser's clipboard: for a menu's Paste through `navigator.clipboard`, and the picture of a paste event (Ctrl+V).

use eframe::wasm_bindgen::prelude::Closure;
use eframe::wasm_bindgen::{JsCast, JsValue};
use pdfcraft_ui_egui::PdfCraftApp;
use pdfcraft_ui_egui::browser_paste::{Answer, ClipboardRead, picture};
use wasm_bindgen_futures::JsFuture;

/// Most bytes of a clipboard's picture file taken into memory.
const MAX_PICTURE_BYTES: f64 = 64.0 * 1024.0 * 1024.0;

/// Gives `app` the browser's clipboard. The page's paste events are heard as long as the page lives.
pub(crate) fn connect(app: &mut PdfCraftApp, ctx: &egui::Context) {
    let clipboard = app.read_clipboard_through(ctx, Box::new(ask));
    let ctx = ctx.clone();
    let on_paste = Closure::<dyn FnMut(web_sys::ClipboardEvent)>::new(move |event: web_sys::ClipboardEvent| {
        let Some(data) = event.clipboard_data() else { return };
        // eframe pastes the text itself, as the desktop does before a picture.
        if !data.get_data("text").unwrap_or_default().is_empty() {
            return;
        }
        let Some(files) = data.files() else { return };
        let Some(file) = (0..files.length()).filter_map(|i| files.get(i)).find(|file| file.type_().starts_with("image/")) else { return };
        let answer = clipboard.picture_pasted(&ctx);
        wasm_bindgen_futures::spawn_local(async move {
            let image = Some(picture(&bytes(&file).await.unwrap_or_default()));
            answer.give(ClipboardRead { image, ..Default::default() });
        });
    });
    // While the event goes down to eframe's own listener, which stops it when it takes it.
    let heard = web_sys::window().map(|w| w.add_event_listener_with_callback_and_bool("paste", on_paste.as_ref().unchecked_ref(), true));
    match heard {
        Some(Ok(())) => on_paste.forget(),
        other => eframe::web_sys::console::warn_1(&format!("PdfCraft: a pasted picture will not be read: {other:?}").into()),
    }
}

/// Asks the browser for its clipboard, in the frame of the click, while it is the person's gesture: some browsers let a page read
/// it only then, others ask the person first.
fn ask(answer: Answer) {
    let clipboard = web_sys::window().map(|w| w.navigator().clipboard()).filter(|c| !c.is_undefined() && !c.is_null());
    let has = |clipboard: &web_sys::Clipboard, method: &str| js_sys::Reflect::get(clipboard, &method.into()).is_ok_and(|f| f.is_function());
    let (all, text) = match &clipboard {
        Some(clipboard) if has(clipboard, "read") => (Some(clipboard.read()), None),
        // A browser without `read` gives the text alone.
        Some(clipboard) if has(clipboard, "readText") => (None, Some(clipboard.read_text())),
        // A page served without a secure context has no clipboard at all.
        _ => (None, None),
    };
    wasm_bindgen_futures::spawn_local(async move {
        let read = match (all, text) {
            (Some(all), _) => match JsFuture::from(all).await {
                Ok(items) => Ok(flavours(&items).await),
                Err(e) => Err(e),
            },
            (None, Some(text)) => JsFuture::from(text).await.map(|text| ClipboardRead { text: text.as_string(), ..Default::default() }),
            (None, None) => Err(JsValue::from_str("this page has no clipboard to read")),
        };
        answer.give(read.unwrap_or_else(|e| {
            eframe::web_sys::console::warn_1(&format!("PdfCraft: the browser did not read the clipboard: {e:?}").into());
            ClipboardRead { refused: true, ..Default::default() }
        }));
    });
}

/// The first plain text among the clipboard's items and, when there is none, the first picture: a page reads pictures as PNG.
async fn flavours(items: &JsValue) -> ClipboardRead {
    let items: Vec<web_sys::ClipboardItem> = js_sys::Array::from(items).iter().filter_map(|item| item.dyn_into().ok()).collect();
    for item in &items {
        if let Some(blob) = flavour(item, "text/plain").await
            && let Some(text) = JsFuture::from(blob.text()).await.ok().and_then(|text| text.as_string()).filter(|text| !text.is_empty())
        {
            return ClipboardRead { text: Some(text), ..Default::default() };
        }
    }
    for item in &items {
        if let Some(blob) = flavour(item, "image/png").await {
            return ClipboardRead { image: Some(picture(&bytes(&blob).await.unwrap_or_default())), ..Default::default() };
        }
    }
    ClipboardRead::default()
}

/// One flavour of a clipboard item, when it has it.
async fn flavour(item: &web_sys::ClipboardItem, mime: &str) -> Option<web_sys::Blob> {
    if !item.types().iter().any(|t| t.as_string().as_deref() == Some(mime)) {
        return None;
    }
    JsFuture::from(item.get_type(mime)).await.ok()?.dyn_into().ok()
}

/// The bytes of a picture's file, none when it is too large to take.
async fn bytes(file: &web_sys::Blob) -> Option<Vec<u8>> {
    if file.size() > MAX_PICTURE_BYTES {
        return None;
    }
    let buffer = JsFuture::from(file.array_buffer()).await.ok()?;
    Some(js_sys::Uint8Array::new(&buffer).to_vec())
}
