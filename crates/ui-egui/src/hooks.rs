/// Told every frame whether any tab has unsaved work, or an OCR review is not yet accepted or
/// rejected, so a host page can warn before leaving.
pub type HostDirtyFn = Box<dyn FnMut(bool)>;

// //// Neoffice — the embedding page takes the saves (`PdfCraftApp::host_save`): upstream 0.22 dropped its own hook for the
// browser's file service (`BrowserFiles::page_saves`), which hands a save of a document opened from bytes to the browser's
// save picker; ours goes to the page, which answers `pdfcraft:saved` (`host_saves`).
/// Delivers a save to the embedding page: `(file name, bytes, save as)`. `Err` when it could not be handed over.
pub type HostSaveFn = Box<dyn Fn(&str, &[u8], bool) -> Result<(), String>>;

// //// Neoffice — the embedding page hears that the file it sent did not open (`PdfCraftApp::host_open_failed`).
/// Told `(file name, reason)` when a file the embedding page sent could not be opened.
pub type HostOpenFailedFn = Box<dyn Fn(&str, &str)>;

// //// Neoffice — the connection of the Nora assistant pane (`nora_pane`). Nora (the agent) lives on the Neoffice server,
// so the pane needs the session and the credentials of whoever hosts the editor: the host makes the HTTP call and delivers
// the answer through `NoraInbox`. Without a connection the pane says that Nora isn't available and offers no text box.
/// Makes one call for the Nora pane: a `POST` of a JSON body to a path of the Neoffice instance. The host adds the origin
/// and the credentials of its session, and puts the answer in the [`NoraInbox`].
pub type NoraHttpFn = Box<dyn Fn(craft_nora::HttpRequest)>;
/// The answers to the Nora pane's calls, delivered asynchronously by the host.
pub type NoraInbox = std::sync::Arc<std::sync::Mutex<Vec<craft_nora::HttpResponse>>>;
