// //// Neoffice — added file (no upstream equivalent): the Nora assistant pane, built on craft-nora and craft-nora-ui.

//! The Nora pane: Neoffice's assistant, a chat at the right of the window. It is the pane NeoWrite (WordCraft) has, so
//! that the same Nora works in every editor.
//!
//! Nora (the agent, her memory and her tools) lives on the Neoffice server. This pane is her chat window: it keeps a
//! [`NoraSession`] (the conversation, from `craft-nora`) and draws it with [`NoraPanel`] (from `craft-nora-ui`). It is
//! off until Preferences ▸ Assistant or the `ui.nora` command turns it on; a host that offers Nora (the browser build in
//! Neoffice's Drive, Neodesk) opens it.
//!
//! The pane never opens a connection itself. The host makes the HTTP calls with its own session and credentials
//! ([`PdfCraftApp::nora_http`]) and delivers the answers ([`PdfCraftApp::nora_inbox`]). Without a connection the pane
//! says that Nora isn't available and offers no text box.
//!
//! The panel is the Neoffice design system's and draws everything of the pane (its canvas, its head with Nora's sphere and
//! name, the new-conversation and close buttons, what Nora is doing in words, the microphone): the editor passes it words,
//! never colours. The microphone is on offer only where the host carries a dictation to the server
//! ([`PdfCraftApp::nora_dictation`]), and Nora's queue is read on while the window is hidden ([`pump_hidden`]).
//!
//! What Nora asks for in the document (the `doc_*` actions) is played in the document of the active tab:
//! - **Observe**: the text of its pages, the visible ones first, then the others in order, cut at a length that fits
//!   her; the page count, the current page and the selected text.
//! - **Execute** and **Batch**: PdfCraft's commands, played by the headless tools of `pdfcraft-automation`, the surface
//!   the MCP server and `pdfcraft-cli run` use: a tool by its name (`page_rotate`, `comment_add`), or a registry command
//!   by its id (`page.rotate`), played by the one tool that automates it. Never the person's: not the interface, their
//!   undo history, their clipboard, other documents and files, printing, signing, links or scripts ([`REFUSED`]), and
//!   no parameter that names a file of the computer or a password, at any depth and in any case.
//! - **SelectText**: the n-th occurrence of the text, pages in order, selected as the person would select it.
//! - **TypeText**: into the form field being filled, else into a text box comment on the current page, in free space
//!   (never over its text, comments or fields), else at the top of the page.
//! - **RenderPage**: a page as a picture (`render_preview`).
//! - **Save**: the app's own Save (for a document without a file, its Save As: the hosting page, a dialog or a download).
//! - **Undo** (the pane's button): takes back Nora's last change whole, and only while the document is as she left it.
//!
//! A request that fails leaves the document as it was, its undo and redo history and its unsaved flag included. Nora's
//! actions wait while the person types in the document, drags or resizes something, or has a dialog open.

use std::sync::{Arc, LazyLock};
use std::time::Duration;

use craft_nora::{
    AppKind, CommandCall, CommandPolicy, Decision, DocActionKind, DocumentCall, DocumentInfo, HttpRequest, HttpResponse, Input, NoraError,
    NoraSession, Output, PageContext, Selection, SessionConfig,
};
use craft_nora_ui::{
    ActivityWords, CorrectionWords, LauncherWords, NoraLabels, NoraPanel, PaneMemory, PaneWords, PanelAction, ResumeWords, VoiceWords, drive,
};
use egui::{Stroke, Ui};
use pdfcraft_automation::{Automation, Content, ToolDef};
use pdfcraft_engine::{DocId, Document, Edit, FieldValue, FormFieldKind, field_flags};
use pdfcraft_render::{PageRenderer, PageText, RenderConfig, RenderRequest, RequestKind};
use serde_json::{Map, Value, json};

use crate::PdfCraftApp;
use crate::i18n::{self, fmt};

/// The most characters of the selection told to Nora with a message; she reads the document herself when she needs more.
const MAX_SELECTION_CHARS: usize = 2_000;

/// The most characters of the document told to Nora when she reads it, the selection's taken off. Her engine cuts a tool's
/// answer at 8,000 characters, from its end, where the instructions for this editor are (`how_to`, some 3,000): with more
/// text than this she never read them, nor learned that the text was cut (24.12.2026). She reads on with `text_extract`.
const MAX_OBSERVED_CHARS: usize = 4_000;

/// The most pages one reading extracts: the rest of a long document is hers to read with `text_extract`.
const MAX_OBSERVED_PAGES: usize = 50;

/// The most pages a search for a text to select goes through.
const MAX_SEARCHED_PAGES: usize = 500;

/// The most commands of one batch: well under the 100 steps the engine's undo history keeps, so that the pane's Undo
/// can always take a batch back whole.
const MAX_BATCH: usize = 50;

/// How deep parameters are looked into (the JSON they come from is never deeper than 128).
const MAX_DEPTH: usize = 64;

/// Parameter names that reach a file of the computer, at any depth and in any case: a command given one is refused.
/// (`dir`, a direction elsewhere, is no name of PdfCraft's tools; `file_page` is a page number.)
const FILE_KEYS: &[&str] =
    &["paths", "file", "files", "filename", "file_name", "folder", "folders", "directory", "directories", "out", "out_dir", "output"];

/// Parameter names that name a file when their value holds text: `content_update`'s `image` is the file of a new picture,
/// `image_edit`'s the number of a picture on the page; `doc_open`'s `path` is a file, the bookmark tools' the numbers
/// that lead to a bookmark.
const FILE_KEYS_IF_TEXT: &[&str] = &["image", "path"];

/// Values of a parameter of a tool that make the call the person's: Fill & Sign's typed signature and initials (theirs
/// to add, as `sign.` below), where its text, marks and dates are Nora's to place.
const REFUSED_VALUES: &[(&str, &str, &[&str])] = &[("fill_sign_add", "type", &["signature", "initials"])];

/// The tools that give the text of a document's pages, refused in one whose security forbids copying its text (as
/// Observe gives none of it, and SelectText and RenderPage are refused): its lines, its paragraphs and objects, what OCR
/// or the accessibility tags read in it, what a redaction covers, and a search's matches and their places, which would
/// spell it out; and an image of a page, which shows it (as RenderPage is refused): a rendering, a preview, a page
/// without one of its signatures; and what other tools take from the text: the addresses written in it, the headings
/// made bookmarks, the labels made field names, the tags' alternate and actual text.
const COPYING_TOOLS: &[&str] = &[
    "page_render",
    "render_preview",
    "comment_image_preview",
    "links_from_urls",
    "bookmark_from_structure",
    "form_detect_fields",
    "accessibility_tags",
    "text_find",
    "text_lines",
    "text_extract",
    "text_paragraphs",
    "object_list",
    "ocr_recognize",
    "accessibility_autotag_preview",
    "doc_audit_redactions",
];

/// What Nora may not play, besides the default policy's files (`file.`) and the application (`app.`): registry ids or
/// their prefixes (`view.`), and the names (or prefixes) of the tools that would play them (`view_reading_colors`). A
/// registry command that a tool plays is checked under both names.
const REFUSED: &[&str] = &[
    // The interface, which is the person's: views, zoom, page display, full screen, the theme, panels, this pane, the
    // help links, and the settings that change how documents show (hidden comments, reading colours, the date format).
    "ui.",
    "view.",
    "help.",
    "comment.list",
    "comment.hide_all",
    "comments_hide",
    "a11y.reading_options",
    "view_",
    "fill_sign_date_format",
    // The person's own undo history: the pane's Undo would then take back their work as Nora's.
    "edit.undo",
    "edit.redo",
    "edit_undo",
    "edit_redo",
    // Their clipboard.
    "edit.snapshot",
    "page.copy",
    "page.cut",
    "page.paste",
    // Other documents and windows, and the computer's files: opening, creating, combining, splitting, extracting,
    // comparing, closing, saving (Nora's Save is an action of its own, always asked), exporting and printing.
    "create.",
    "page.combine",
    "page.extract",
    "page.split",
    "doc.compare",
    "print.",
    "export.",
    "optimize.reduce",
    "comment.import",
    "comment.export",
    "form.import_data",
    "form.export_data",
    "form.merge_data",
    "ocr.recognize_batch",
    "measure.export",
    "a11y.report",
    "doc_open",
    "doc_list",
    "doc_close",
    "doc_save",
    "doc_create",
    "doc_combine",
    "doc_split",
    "doc_compare",
    "doc_export_",
    "doc_import_data",
    "doc_reduce",
    "doc_print",
    "printer",
    "page_extract",
    "page_insert_file",
    "page_replace",
    "comments_summarize",
    "accessibility_report",
    "accessibility_review_",
    "measure_export",
    "image_save",
    "form_merge_data",
    "ocr_recognize_files",
    "text_font_files",
    "text_font_import",
    // Links, scripts, and stored automation that runs other commands.
    "link_open",
    "js_",
    "tools.",
    "form_set_script",
    "form_set_actions",
    "actions.",
    "action_",
    "command_run",
    "command_batch",
    // Signing: the person's digital IDs, their signature and initials, the certificates they trust.
    "sign.",
    "sign_id_create",
    "sign_windows_ids",
    "sign_keychain_ids",
    "sign_document",
    "sign_trust",
];

// //// Neoffice — what Nora may play only once the person clicks Allow in this pane (craft-nora's `Decision::Confirm`:
// //// the panel shows « Nora wants to: Apply redactions » with Allow and Refuse, and nothing runs before the click).
// //// Applying the redactions removes what is under the marks for good once the document is saved; the server asks the
// //// person in the conversation too, and this click is the yes that nothing written in the conversation can give.
const CONFIRMED: &[&str] = &["redact_apply", "redact.apply"];

/// The tools whose place in the lists above was decided when this pane was written: PdfCraft 0.7.1's table, 161 tools.
/// A tool an upstream merge brings is refused, whatever its name, until someone has looked at what it does and moved it
/// here (or to [`REFUSED`]): a new tool may open files, run a script or reach the person's own things in a way the lists
/// above don't name. PdfCraft 0.13.0 brought 14 (see `the_tools_nobody_reviewed_are_refused`).
const REVIEWED: &[&str] = &[
    "doc_open",
    "doc_list",
    "doc_info",
    "doc_close",
    "doc_save",
    "doc_set_info",
    "page_render",
    "object_list",
    "object_move",
    "text_extract",
    "text_find",
    "page_rotate",
    "page_enhance_camera",
    "page_delete",
    "page_move",
    "page_insert_blank",
    "page_insert_file",
    "page_extract",
    "doc_combine",
    "doc_create_multiple",
    "doc_split",
    "bookmark_list",
    "bookmark_add",
    "bookmark_rename",
    "bookmark_delete",
    "bookmark_move",
    "bookmark_set_page",
    "bookmark_from_structure",
    "page_number",
    "form_fields",
    "form_fill",
    "form_reset",
    "form_add_field",
    "stamp_custom",
    "form_set_image",
    "form_set_props",
    "form_tab_order",
    "doc_export_data",
    "doc_import_data",
    "form_delete_field",
    "redact_mark",
    "redact_apply",
    "redact_clear",
    "doc_hidden_info",
    "doc_remove_hidden",
    "doc_audit_redactions",
    "printers",
    "printer_options",
    "doc_print",
    "content_list",
    "page_add_text",
    "page_add_image",
    "content_update",
    "content_delete",
    "link_list",
    "link_open",
    "link_add",
    "link_edit",
    "link_delete",
    "links_from_urls",
    "links_remove",
    "measure_distance",
    "measure_perimeter",
    "measure_area",
    "measure_info",
    "measure_list",
    "measure_scale",
    "measure_snap",
    "measure_export",
    "comment_list",
    "comment_add",
    "comment_reply",
    "comment_set_status",
    "sign_list",
    "sign_id_create",
    "sign_windows_ids",
    "sign_keychain_ids",
    "sign_document",
    "sign_trust",
    "comment_mark",
    "comment_lock",
    "comments_hide",
    "view_reading_colors",
    "comments_summarize",
    "comment_edit",
    "comment_image_preview",
    "comment_delete",
    "doc_protect",
    "doc_unprotect",
    "page_replace",
    "page_duplicate",
    "page_set_box",
    "doc_header_footer",
    "doc_watermark",
    "doc_background",
    "doc_remove_marks",
    "doc_export_images",
    "accessibility_autotag_preview",
    "accessibility_check",
    "accessibility_report",
    "accessibility_review_record",
    "accessibility_review_save",
    "accessibility_review_load",
    "accessibility_review_html",
    "accessibility_fix",
    "accessibility_figures",
    "accessibility_set_alt",
    "accessibility_tags",
    "accessibility_set_tag_property",
    "accessibility_move_tag",
    "form_merge_data",
    "js_run",
    "js_document_scripts",
    "js_set_document_script",
    "form_set_script",
    "doc_export_office",
    "pdfa_verify",
    "print_readiness",
    "pdfa_convert",
    "action_list",
    "action_run",
    "doc_compare",
    "doc_compare_report",
    "doc_compare_mark",
    "form_detect_fields",
    "form_actions",
    "form_set_actions",
    "js_enabled",
    "ocr_recognize",
    "ocr_recognize_files",
    "ocr_status",
    "doc_export_all_images",
    "doc_export_text",
    "fill_sign_add",
    "fill_sign_date_format",
    "doc_create",
    "doc_reduce",
    "doc_initial_view",
    "doc_audit_space",
    "text_lines",
    "image_hit",
    "page_images",
    "image_edit",
    "image_save",
    "text_font_files",
    "text_font_import",
    "text_fonts",
    "text_paragraphs",
    "text_edit_layout",
    "text_edit",
    "doc_revisions",
    "doc_open_revision",
    "doc_optimize",
    "doc_flatten",
    "edit_undo",
    "edit_redo",
    "command_list",
    "command_run",
    "command_batch",
    "doc_inspect",
    "render_preview",
];

/// The tool table of `pdfcraft-automation`.
static TOOLS: LazyLock<Vec<ToolDef>> = LazyLock::new(pdfcraft_automation::tools);

/// What Nora may play in a document: see [`REFUSED`].
static POLICY: LazyLock<CommandPolicy> = LazyLock::new(policy);

fn policy() -> CommandPolicy {
    let policy = REFUSED.iter().fold(CommandPolicy::default(), |policy, prefix| policy.deny_prefix(*prefix));
    // //// Neoffice — the commands of CONFIRMED wait for the person's click (a refusal still wins over it).
    CONFIRMED.iter().fold(policy, |policy, command| policy.confirm_prefix(*command))
}

/// The size of the text in a text box of Nora's, in points.
const TEXT_SIZE: f32 = 12.0;

/// The room kept free along the edges of a page for Nora's text box, in points (half an inch).
const MARGIN: f32 = 36.0;

/// The room kept between Nora's text box and what is on the page, and the step of the search for free space, in points.
const GAP: f32 = 6.0;

/// The most places the search for free space tries along each side of a page (a huge page takes longer steps), and the
/// most rectangles it checks them against (past them, the box goes to its corner): a page can't hold the window.
const MAX_TRIES: usize = 200;
const MAX_TAKEN: usize = 4_000;

/// What the pane keeps between frames: the conversation, the panel that draws it, what Nora changed, the actions that
/// wait for the person, and the tools her commands are played with.
pub(crate) struct NoraState {
    session: NoraSession,
    panel: NoraPanel,
    /// The changes of Nora's that the pane's Undo can take back, the newest last.
    changes: Vec<Change>,
    /// Nora's actions that wait for the person (see [`person_busy`]), in the order she asked for them.
    waiting: Vec<DocumentCall>,
    /// The tools Nora's commands are played with: the window's session is swapped into it for each call, and it is made
    /// anew after each action.
    automation: Automation,
    /// The window's context, as the last frame that pumped the pane had it: upstream 0.22's views and commands take it
    /// (a document's views are told of a change, a command runs, a save is made), and Nora's actions are played below the
    /// frame that has it.
    ctx: Option<egui::Context>,
}

/// One change Nora made: in which document, how many undo steps it took, and the document's generation (the engine's
/// counter of changes to its working file) before it and as she left it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Change {
    doc: DocId,
    steps: usize,
    before: u64,
    after: u64,
    /// Nothing but redaction marks, which are taken back when they are given up ([`give_up_marks`]).
    marks: bool,
}

impl Default for NoraState {
    fn default() -> Self {
        let context = PageContext::editor(AppKind::Pdf, DocumentInfo::named(""));
        let config = SessionConfig { policy: POLICY.clone(), ..SessionConfig::default() };
        // The panel draws its own head and close button (the pane's frame is empty: `pane`).
        let mut panel = NoraPanel::new().with_error_words(error_words);
        panel.closable = true;
        NoraState {
            session: NoraSession::new(config, context),
            panel,
            changes: Vec::new(),
            waiting: Vec::new(),
            automation: Automation::new(),
            ctx: None,
        }
    }
}

/// The name the pane's state is remembered under in the browser (craft-nora-ui `PaneMemory`).
const MEMORY: &str = "pdfcraft";

/// Opens the pane where the page offers Nora, unless the person closed it on an earlier visit (remembered in the browser,
/// open when nothing is).
pub fn open_as_remembered(app: &mut PdfCraftApp) {
    app.nora_pane = PaneMemory::new(MEMORY).open();
}

/// Nora's button in the top bar, at the right with its icons, whatever tool is in view, where the page offers Nora
/// (craft-nora-ui `launcher::button`, NeoMail's « Ask Nora »): a click opens or closes the pane on the same conversation,
/// and the person's choice is remembered in the browser. Lit while the pane is open.
pub(crate) fn launcher(ui: &mut Ui, open: bool) -> bool {
    let words = LauncherWords { label: tl!("Ask Nora").to_string(), tip: tl!("Nora, the Neoffice assistant").to_string() };
    let response = craft_nora_ui::launcher::button(ui, &words, open);
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, open, &words.label));
    response.clicked()
}

/// Nora's button was clicked: the pane opens or closes, and the browser remembers it.
///
/// A side panel already open gives its place to the pane as it opens: with both, the page was left at 12 % in a 1440-point
/// window (as for a panel that would open by itself beside Nora, `run_edit_command`). It is still one click away.
pub(crate) fn toggle(app: &mut PdfCraftApp) {
    let open = !app.nora_pane;
    app.nora_pane = open;
    if open {
        app.set_right(None);
    }
    PaneMemory::new(MEMORY).remember(open);
}

/// The pane is closed: a dictation under way is given up, its microphone closed and its words, on their way or not, dropped
/// (craft-nora-ui `NoraPanel::cancel_dictation`, craft-nora `Input::CancelDictation`). Called on each frame the pane is
/// closed, whatever closed it and whatever the window shows ([`pump_hidden`]); without a dictation it does nothing.
fn let_go(app: &mut PdfCraftApp) {
    app.nora.panel.cancel_dictation();
    if app.nora.session.dictating() || app.nora.session.dictation().is_some() {
        app.nora.session.handle(Input::CancelDictation);
    }
}

/// Nora's pump while the window is hidden: with the window behind another (or the tab in the background) the browser draws
/// no frame and eframe runs only `logic`, so the pane's own pump (`conversation`) never runs and Nora's actions wait in the
/// queue, the server asking again every fifteen seconds. Called from `PdfCraftApp::logic`, it reads her queue, plays her
/// actions and sends the answers while nothing is drawn; where a frame is drawn (`pane`) nothing changes.
///
/// Nobody is at the window, so the pointer and the text boxes (state left over from the last frame drawn) hold nothing
/// back; what the person left under way in the document, or a dialog or the palette left open, still does.
pub(crate) fn pump_hidden(app: &mut PdfCraftApp, ctx: &egui::Context) {
    // As this runs on every frame, drawn or not, it is also where a closed pane gives its dictation up ([`let_go`]): the pane
    // is closed by its close button, Nora's button, Preferences or the page, and the window may show Full Screen or the OCR
    // Verify screen (neither draws the pane) when it is.
    if !app.nora_pane {
        let_go(app);
    }
    // A closed pane is not pumped where it is drawn either (`pane`): the conversation waits for the person to open it again.
    if !app.nora_pane || app.nora_http.is_none() || !app.nora.session.is_busy() || ctx.input(|input| input.viewport().visible()) != Some(false) {
        return;
    }
    app.nora.ctx = Some(ctx.clone());
    let busy = app.modal_open() || app.palette_open || working_in_document(app);
    let mut outputs = drive(ctx, &mut app.nora.session);
    outputs.extend(incoming(app, busy));
    perform(app, outputs, ctx, busy);
    if !app.nora.waiting.is_empty() {
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

/// The pane at the reading end of the window, in the shell's `nora` slot (chrome.rs). The panel draws all of it (its canvas,
/// its head with Nora's sphere and name, the new-conversation and close buttons, the conversation), so the pane has no fill
/// and no margin, only the line that parts it from the document, which is also the grip that resizes it (280 to 560
/// points, 340 at first); the close button is the panel's, taken here after it is drawn.
pub(crate) fn pane(app: &mut PdfCraftApp, ui: &mut Ui) {
    let tokens = std::sync::Arc::clone(&craft::ui::runtime::env::Env::of(ui).tokens);
    let id = egui::Id::unique("nora_pane");
    let mut width = ui.ctx().data(|d| d.get_temp::<f32>(id.with("width"))).unwrap_or(PANE_WIDTH).clamp(PANE_MIN, PANE_MAX);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(width, ui.available_height()), egui::Sense::hover());
    // The edge towards the document: the left one when the pane is on the right of the window (left-to-right reading).
    let inner_left = rect.center().x > ui.ctx().content_rect().center().x;
    let edge = if inner_left { rect.left() } else { rect.right() };
    let grip = egui::Rect::from_x_y_ranges(edge - 3.0..=edge + 3.0, rect.y_range());
    let drag = ui.interact(grip, id.with("grip"), egui::Sense::drag()).on_hover_cursor(egui::CursorIcon::ResizeHorizontal);
    if drag.dragged() {
        let dx = drag.drag_delta().x;
        width = (width + if inner_left { -dx } else { dx }).clamp(PANE_MIN, PANE_MAX);
        ui.ctx().data_mut(|d| d.insert_temp(id.with("width"), width));
    }
    let line = crate::account::color(tokens.color.line.divider);
    ui.painter().vline(edge, rect.y_range(), Stroke::new(1.0, line));
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("nora_pane_inside"));
    show(app, &mut inside, &tokens);
    close_if_asked(app);
}

/// The pane under the page, in a phone's window (`PdfCraftApp::narrow`): as wide as the window, and half as tall.
pub(crate) fn pane_under(app: &mut PdfCraftApp, ui: &mut Ui) {
    let tokens = std::sync::Arc::clone(&craft::ui::runtime::env::Env::of(ui).tokens);
    let height = (ui.ctx().content_rect().height() * 0.5).min(ui.available_height());
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), height), egui::Sense::hover());
    ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, crate::account::color(tokens.color.line.divider)));
    let mut inside = ui.new_child(egui::UiBuilder::new().max_rect(rect).id_salt("nora_pane_inside"));
    show(app, &mut inside, &tokens);
    close_if_asked(app);
}

/// The pane's own close button.
fn close_if_asked(app: &mut PdfCraftApp) {
    if app.nora.panel.take_close_request() {
        app.nora_pane = false;
        PaneMemory::new(MEMORY).remember(false);
    }
}

/// The pane's width at first, and the narrowest and widest the grip makes it.
const PANE_WIDTH: f32 = 340.0;
const PANE_MIN: f32 = 280.0;
const PANE_MAX: f32 = 560.0;

/// Draws the pane's contents: the editor's note on why Nora's actions wait, when they do, under the panel, which fills
/// the rest of the pane.
fn show(app: &mut PdfCraftApp, ui: &mut Ui, tokens: &craft::theme::Tokens) {
    if !app.nora.waiting.is_empty() {
        // The panel's canvas is the Neoffice design system's, so this strip is the editor's own, parted from it by a line.
        let fill = crate::account::color(tokens.color.surface.panel);
        let muted = crate::account::color(tokens.color.text.muted);
        egui::Panel::bottom("nora_pane_waiting").frame(egui::Frame::NONE.fill(fill).inner_margin(egui::Margin::symmetric(12, 8))).show(ui, |ui| {
            ui.add(
                egui::Label::new(egui::RichText::new(tl!("Nora is waiting for you to finish what you are doing in the document.")).color(muted))
                    .wrap(),
            );
        });
    }
    // The panel's own `Ui`, inside the strip's room: the id of its text box (below) is worked out from it.
    egui::CentralPanel::no_frame().show(ui, |ui| conversation(app, ui));
}

/// Draws the conversation (inside the pane) and moves it along.
fn conversation(app: &mut PdfCraftApp, ui: &mut Ui) {
    let ctx = ui.ctx().clone();
    app.nora.ctx = Some(ctx.clone());
    // The panel's text box (craft-nora-ui gives it this id): typing there is talking to Nora, not typing in the document.
    let nora_input = ui.scope_id().with("nora").with("input");
    let busy = person_busy(app, &ctx, nora_input);
    // The frame's tick first, then the answers and the actions that waited: after a gap without frames (a tab in the
    // background) the session knows it before it reads an answer that waited in the page, whose action it then refuses
    // rather than plays late (as NeoGrille's pane does).
    let mut outputs = drive(&ctx, &mut app.nora.session);
    outputs.extend(incoming(app, busy));
    app.nora.panel.labels = labels();
    app.nora.panel.pane_words = pane_words(on_a_drive_file(app), app.narrow);
    app.nora.panel.activity_words = activity_words();
    app.nora.panel.voice_words = voice_words();
    app.nora.panel.resume_words = resume_words();
    app.nora.panel.correction_words = correction_words();
    // The microphone only where the host carries the recording to the server, and in the interface's language.
    app.nora.panel.dictation = app.nora_dictation;
    // //// Neoffice — links only where the embedding page opens them.
    app.nora.panel.open_links = app.nora_open.is_some();
    app.nora.session.set_language(i18n::current().code().split('-').next().unwrap_or("fr"));
    app.nora.panel.offline = app.nora_http.is_none().then(|| tl!("Nora isn't available in this version yet").to_string());
    // A card's answer is not carried here (`kept`): the card says so, in place of buttons that would do nothing.
    app.nora.panel.cards_unanswered = Some(tl!("Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.").to_string());
    let mut stopped = false;
    for action in app.nora.panel.show(ui, &app.nora.session) {
        if !kept(&action) {
            continue;
        }
        match &action {
            // What waits for the person to finish, or was released this frame, is the stopped turn's too.
            PanelAction::Stop => stopped = true,
            // Where the person is, as of the message: told to Nora with it, never read on every frame.
            PanelAction::Send(_) => {
                let context = context_of(app);
                outputs.extend(app.nora.session.handle(Input::SetContext(context)));
            }
            // A new conversation can't undo the old one's changes, and what the old one asked for no longer runs.
            PanelAction::NewConversation => {
                app.nora.changes.clear();
                app.nora.waiting.clear();
            }
            _ => {}
        }
        outputs.extend(app.nora.session.handle(action.into_input()));
    }
    if stopped {
        outputs = refuse_held(app, outputs);
    }
    perform(app, outputs, &ctx, busy);
    if !app.nora.waiting.is_empty() {
        // Checks again soon whether the person is done.
        ctx.request_repaint_after(Duration::from_millis(250));
    }
}

/// After Stop, Nora's actions this pane still holds (waiting for the person to finish, or released this frame) are
/// answered as stopped and never played: the session ends the turn, but those are already the pane's.
fn refuse_held(app: &mut PdfCraftApp, outputs: Vec<Output>) -> Vec<Output> {
    let mut rest = Vec::new();
    let mut held: Vec<DocumentCall> = std::mem::take(&mut app.nora.waiting);
    for output in outputs {
        match output {
            Output::Document(call) => held.push(call),
            other => rest.push(other),
        }
    }
    for call in held {
        rest.extend(app.nora.session.handle(Input::DocumentResult { id: call.id, result: Err(tl!("Stopped.").to_string()) }));
    }
    rest
}

/// What the conversation has for this frame: the actions that waited for the person, once they are done, then what
/// the host's answers ask for.
fn incoming(app: &mut PdfCraftApp, busy: bool) -> Vec<Output> {
    let mut outputs: Vec<Output> = if busy { Vec::new() } else { std::mem::take(&mut app.nora.waiting).into_iter().map(Output::Document).collect() };
    outputs.extend(deliver_answers(app));
    outputs
}

/// The answers the host delivered since the last frame, fed to the conversation.
fn deliver_answers(app: &mut PdfCraftApp) -> Vec<Output> {
    let Some(inbox) = app.nora_inbox.clone() else { return Vec::new() };
    let answers = std::mem::take(&mut *inbox.lock().unwrap_or_else(|e| e.into_inner()));
    answers.into_iter().flat_map(|answer| app.nora.session.handle(Input::Http(answer))).collect()
}

/// Whether the person is in the middle of something Nora's actions must not cut into: a button held (a drag, a
/// resize, a click), a dialog, a prompt or the command palette over the window, the keyboard in a text box that isn't
/// Nora's own, or typing, drawing or choosing in the document.
fn person_busy(app: &PdfCraftApp, ctx: &egui::Context, nora_input: egui::Id) -> bool {
    if ctx.dragged_id().is_some() || ctx.input(|i| i.pointer.any_down()) {
        return true;
    }
    if app.modal_open() || app.palette_open {
        return true;
    }
    if ctx.memory(|m| m.focused()).is_some_and(|id| id != nora_input && egui::TextEdit::load_state(ctx, id).is_some()) {
        return true;
    }
    // Since upstream 0.22 a form field's editor and the other text components are the framework's: a text field has the
    // keys (`menus::text_editing`), and it is not the pane's.
    if crate::menus::text_editing(ctx) && ctx.memory(|m| m.focused()) != Some(nora_input) {
        return true;
    }
    working_in_document(app)
}

/// What the person has under way in the active document: an edit queued this frame, a choice list open, a new comment
/// with text not posted, a shape being drawn or moved, a text box being added or edited, a Fill & Sign text. (A form
/// field's text editor counts while it has the keyboard; one that doesn't is the field Nora types into. A comment's note
/// being typed, or a bookmark being renamed, have the keyboard: `person_busy` sees them by the focus, since upstream 0.22
/// keeps their drafts in craft-libs's review widgets.)
fn working_in_document(app: &PdfCraftApp) -> bool {
    let Some(view) = app.active.and_then(|i| app.views.get(i)) else { return false };
    let doc = app.session.get(view.id);
    let choosing = view
        .session
        .forms
        .focus
        .as_ref()
        .is_some_and(|focus| doc.and_then(|d| d.form.iter().find(|f| f.name == focus.name)).is_some_and(|f| f.kind != FormFieldKind::Text));
    // What the person typed in a text field's open editor and has not committed (upstream 0.22's editor gives no egui text
    // state to read the keyboard from): Nora waits; a field whose editor is open untouched is the one she types into.
    let typing = view.session.forms.focus.as_ref().is_some_and(|focus| {
        doc.and_then(|d| d.form.iter().find(|f| f.name == focus.name))
            .is_some_and(|f| f.kind == FormFieldKind::Text && f.value.first().map_or("", String::as_str) != focus.text)
    });
    view.session.pending_edit.is_some()
        || choosing
        || typing
        || view.session.comments.composer.as_ref().is_some_and(|c| !c.text.trim().is_empty())
        || view.session.comments.tool.in_flight().is_some()
        || !view.session.comments.tool.drawing().is_empty()
        || view.session.content.draft.is_some()
        || view.session.line_editor.is_some()
        || view.session.fill_text.is_some()
}

/// Does what the conversation asks: a call goes to the host, a document action is played (or waits for the person), a
/// change repaints. The results and the missing-connection answers come back as inputs and may ask for more, so this
/// goes round a few times at most.
fn perform(app: &mut PdfCraftApp, outputs: Vec<Output>, ctx: &egui::Context, busy: bool) {
    let mut queue = outputs;
    for _ in 0..8 {
        if queue.is_empty() {
            return;
        }
        let mut next = Vec::new();
        for output in std::mem::take(&mut queue) {
            match output {
                Output::Http(request) => next.extend(send(app, request)),
                // Behind the ones that already wait, too, so that they keep their order.
                Output::Document(call) if busy || !app.nora.waiting.is_empty() || waits_for_models(app, &call.kind) => {
                    app.nora.waiting.push(call);
                }
                Output::Document(call) => {
                    let result = run_document(app, &call.kind);
                    next.extend(app.nora.session.handle(Input::DocumentResult { id: call.id, result }));
                    ctx.request_repaint();
                }
                Output::Changed => ctx.request_repaint(),
                // A page of the instance to open, on the person's click: the embedding page opens it.
                Output::Open(path) => {
                    if let Some(open) = &app.nora_open {
                        open(&path);
                    }
                }
            }
        }
        queue = next;
    }
}

/// Whether an action recognizes text (OCR), alone or as a step of a batch.
#[cfg(any(test, target_arch = "wasm32"))]
fn recognizes_text(kind: &DocActionKind) -> bool {
    let reads = |command: &str| tool_for(command).is_ok_and(|tool| matches!(tool.name, "ocr_recognize" | "ocr_words"));
    match kind {
        DocActionKind::Execute { command, .. } => reads(command),
        DocActionKind::Batch { commands } => commands.iter().any(|step| reads(&step.command)),
        _ => false,
    }
}

/// The browser downloads the text recognition models the first time they are needed (Recognize Text does it): an action
/// of Nora's that reads a scan starts the download and waits for it with the others. After a failed one it runs, and says
/// that the models are missing.
#[cfg(target_arch = "wasm32")]
fn waits_for_models(app: &PdfCraftApp, kind: &DocActionKind) -> bool {
    use crate::ocr_web::{State, start, state};
    if !recognizes_text(kind) || pdfcraft_engine::ocr::engine_unavailable_reason(pdfcraft_engine::ocr::EngineChoice::Ocrs).is_none() {
        return false;
    }
    if state() == State::NotStarted {
        start(app.wake.clone());
    }
    state() == State::Loading
}

/// The desktop's models are files installed with the app: there is nothing to wait for.
#[cfg(not(target_arch = "wasm32"))]
fn waits_for_models(_app: &PdfCraftApp, _kind: &DocActionKind) -> bool {
    false
}

/// The active document and its generation: the state Nora's changes are compared with.
fn revision_of(app: &PdfCraftApp) -> Option<(DocId, u64)> {
    let (_, id) = app.active_ids()?;
    Some((id, app.session.get(id)?.edit_generation()))
}

/// Plays one action of Nora's in the active document.
///
/// One that can change the document is played against a checkpoint: if it fails, the document goes back to it, undo
/// and redo history and unsaved flag included; if it changed something, the change is remembered with the undo steps it
/// took, for the pane's Undo. One that changed nothing says so (`"changed": false`). An action that leaves the document
/// as Nora's last change left it (a reading, a save, a request put back) keeps that change undoable.
fn run_document(app: &mut PdfCraftApp, kind: &DocActionKind) -> Result<Value, String> {
    if *kind == DocActionKind::Undo {
        return undo(app);
    }
    let at_last = revision_of(app).is_some_and(|(id, generation)| app.nora.changes.last().is_some_and(|c| c.doc == id && c.after == generation));
    let changes = app.nora.changes.len();
    let result = if kind.modifies() { change(app, kind) } else { apply(app, kind) };
    // The tools' caches (renderers, page texts) hold the documents' bytes: they last one action, so that a document
    // the person closes is not kept in memory by them.
    app.nora.automation = Automation::new();
    if at_last
        && app.nora.changes.len() == changes
        && let Some((id, generation)) = revision_of(app)
        && let Some(last) = app.nora.changes.last_mut().filter(|c| c.doc == id)
    {
        last.after = generation;
    }
    result.map(state_in_facts)
}

/// An action that can change the active document (Execute, Batch, TypeText), played against a checkpoint.
fn change(app: &mut PdfCraftApp, kind: &DocActionKind) -> Result<Value, String> {
    let (_, id) = app.active_ids().ok_or_else(no_document)?;
    if runs(kind, "redact_clear")
        && let Some(given_up) = give_up_marks(app, id)
    {
        return Ok(given_up);
    }
    let checkpoint = app.session.checkpoint(id).ok_or_else(no_document)?;
    let generation = |app: &PdfCraftApp| app.session.get(id).map_or(0, Document::edit_generation);
    let before = generation(app);
    let result = apply(app, kind);
    let after = generation(app);
    match result {
        Ok(mut value) => {
            let steps = usize::try_from(after.saturating_sub(before)).unwrap_or(usize::MAX);
            if steps == 0 {
                unchanged(&mut value);
            } else {
                app.nora.changes.push(Change { doc: id, steps, before, after, marks: runs(kind, "redact_mark") });
                refresh(app, id);
            }
            Ok(value)
        }
        Err(error) => {
            if after != before {
                if let Err(e) = app.session.restore(checkpoint) {
                    log::error!("the document could not be put back after Nora's failed request: {e}");
                }
                refresh(app, id);
            }
            Err(error)
        }
    }
}

/// Whether `kind` runs the tool `name`, and nothing else.
fn runs(kind: &DocActionKind, name: &str) -> bool {
    matches!(kind, DocActionKind::Execute { command, .. } if tool_for(command).is_ok_and(|tool| tool.name == name))
}

/// Clearing the redaction marks Nora has just put (the person refused to have them applied) takes her marks back instead of
/// being one more change: the document is as it was before her, saved if it was, and there is nothing of hers to undo any
/// more. `undone` tells the session how many of her changes went (craft-nora `Session::can_undo`). `None`, and the document
/// as it is, when other marks would stay or something else came between: the command then runs as any other.
fn give_up_marks(app: &mut PdfCraftApp, id: DocId) -> Option<Value> {
    let removed = app.session.get(id)?.redaction_marks();
    let checkpoint = app.session.checkpoint(id)?;
    let changes = app.nora.changes.clone();
    let mut undone = 0_usize;
    while app.nora.changes.last().is_some_and(|c| c.marks && c.doc == id) && undo(app).is_ok() {
        undone += 1;
    }
    if undone == 0 {
        app.nora.changes = changes;
        return None;
    }
    // (An undo that fails forgets all her changes: then nothing is taken back here.)
    let kept = app.nora.changes.len() + undone == changes.len();
    if kept && app.session.get(id).is_some_and(|doc| doc.redaction_marks() == 0) {
        return Some(json!({ "removed": removed, "remaining": 0, "changed": false, "undone": undone }));
    }
    if let Err(e) = app.session.restore(checkpoint) {
        log::error!("the document could not be put back with its redaction marks: {e}");
    }
    refresh(app, id);
    app.nora.changes = changes;
    if let Some((doc, generation)) = revision_of(app)
        && let Some(last) = app.nora.changes.last_mut().filter(|c| c.doc == doc)
    {
        last.after = generation;
    }
    None
}

/// Marks a result as one that changed nothing: Nora's Undo then has nothing of it to take back.
fn unchanged(value: &mut Value) {
    match value {
        Value::Object(map) => {
            map.insert("changed".into(), Value::Bool(false));
        }
        other => *other = json!({ "result": other.take(), "changed": false }),
    }
}

/// The window's context for what the pane plays below the frame (`NoraState::ctx`); a fresh one before any frame.
fn ctx_of(app: &PdfCraftApp) -> egui::Context {
    app.nora.ctx.clone().unwrap_or_default()
}

/// Whatever is drawn from document `id` is drawn again.
fn refresh(app: &mut PdfCraftApp, id: DocId) {
    let ctx = ctx_of(app);
    if let (Some(doc), Some(view)) = (app.session.get(id), app.views.iter_mut().find(|v| v.id == id)) {
        view.document_changed(&ctx, &doc.info);
    }
}

fn apply(app: &mut PdfCraftApp, kind: &DocActionKind) -> Result<Value, String> {
    match kind {
        DocActionKind::Observe => observe(app),
        DocActionKind::Execute { command, params } => execute(app, command, params),
        DocActionKind::Batch { commands } => batch(app, commands),
        DocActionKind::SelectText { text, occurrence } => select_text(app, text, *occurrence),
        DocActionKind::TypeText { text, paragraphs } => type_text(app, text, *paragraphs),
        DocActionKind::RenderPage { page, scale } => render_page(app, *page, *scale),
        DocActionKind::Save => save(app),
        DocActionKind::Undo => undo(app),
        // Printing, and handing the document's PDF or file over for an e-mail draft (craft-nora's actions since
        // 4945194): NeoPDF does not do them for Nora yet, its new Nora functions wait (24.10.2026). Refused, never run.
        DocActionKind::Print | DocActionKind::ExportPdf | DocActionKind::ExportFile => {
            Err(fmt(tl!("`{command}` is refused: Nora may not run it."), &[("command", not_yet(kind))]))
        }
    }
}

/// The name of an action of Nora's that NeoPDF does not play yet, as she sends it.
fn not_yet(kind: &DocActionKind) -> &'static str {
    match kind {
        DocActionKind::Print => "print",
        DocActionKind::ExportPdf => "export_pdf",
        _ => "export_file",
    }
}

fn no_document() -> String {
    tl!("There is no document open for Nora to work in.").to_string()
}

/// The tool a command of Nora's names: a tool by its own name (`page_rotate`, as the MCP server lists them), or the one
/// tool that automates a registry command (`page.rotate`). Refused when either name is the person's ([`REFUSED`]), and
/// when the tool is none of those looked at ([`REVIEWED`]).
fn tool_for(command: &str) -> Result<&'static ToolDef, String> {
    let refused = |name: &str| POLICY.check(name) == Decision::Deny;
    let refusal = || fmt(tl!("`{command}` is refused: Nora may not run it."), &[("command", command)]);
    if refused(command) {
        return Err(refusal());
    }
    let tool = match TOOLS.iter().find(|t| t.name == command) {
        Some(tool) => tool,
        None if pdfcraft_engine::commands::command(command).is_some() => {
            let played: Vec<&'static ToolDef> = TOOLS.iter().filter(|t| t.command == Some(command)).collect();
            match played.as_slice() {
                [tool] => *tool,
                [] => {
                    return Err(fmt(
                        tl!("`{command}` can't be run by Nora in NeoPDF: it works only through the interface."),
                        &[("command", command)],
                    ));
                }
                several => {
                    let names: Vec<&str> = several.iter().map(|t| t.name).collect();
                    return Err(fmt(
                        tl!("`{command}` is played by several tools ({tools}): name the one to run."),
                        &[("command", command), ("tools", &names.join(", "))],
                    ));
                }
            }
        }
        None => return Err(fmt(tl!("`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run."), &[("command", command)])),
    };
    // A tool nobody has looked at yet is refused too (see REVIEWED).
    if refused(tool.name) || !REVIEWED.contains(&tool.name) {
        return Err(refusal());
    }
    Ok(tool)
}

/// One command of Nora's: its tool, run in the active document, unless a parameter would reach a file of the computer
/// or names a password.
fn execute(app: &mut PdfCraftApp, command: &str, params: &Value) -> Result<Value, String> {
    let tool = tool_for(command)?;
    if too_deep(params, 0) {
        return Err(fmt(tl!("`{command}` is refused: its parameters are nested too deeply."), &[("command", command)]));
    }
    if let Some(key) = file_key(params) {
        return Err(fmt(tl!("`{command}` is refused: `{key}` would reach a file of the computer."), &[("command", command), ("key", &key)]));
    }
    if let Some(key) = password_key(params) {
        return Err(fmt(tl!("`{command}` is refused: `{key}` is a password, which only you enter."), &[("command", command), ("key", &key)]));
    }
    if refused_value(tool.name, params).is_some() {
        return Err(fmt(tl!("`{command}` is refused: your signature and initials are yours to add."), &[("command", command)]));
    }
    if COPYING_TOOLS.contains(&tool.name) && forbids_copying(app) {
        return Err(no_copying(command));
    }
    let args = arguments(app, tool, command, params)?;
    call(app, tool.name, &args).map(output)
}

/// Whether `params` are nested deeper than any command's.
fn too_deep(params: &Value, depth: usize) -> bool {
    if depth > MAX_DEPTH {
        return true;
    }
    match params {
        Value::Object(map) => map.values().any(|v| too_deep(v, depth + 1)),
        Value::Array(list) => list.iter().any(|v| too_deep(v, depth + 1)),
        _ => false,
    }
}

/// The first parameter, at any depth, whose name `matches` (lowercased) with its value.
fn find_key(params: &Value, matches: &dyn Fn(&str, &Value) -> bool) -> Option<String> {
    match params {
        Value::Object(map) => {
            map.iter().find_map(|(key, value)| if matches(&key.to_ascii_lowercase(), value) { Some(key.clone()) } else { find_key(value, matches) })
        }
        Value::Array(list) => list.iter().find_map(|value| find_key(value, matches)),
        _ => None,
    }
}

/// The first parameter name, at any depth and in any case, that would reach a file of the computer.
fn file_key(params: &Value) -> Option<String> {
    find_key(params, &|key, value| FILE_KEYS.contains(&key) || (FILE_KEYS_IF_TEXT.contains(&key) && holds_text(value, 0)))
}

/// Whether `value` is text or holds some, at any depth.
fn holds_text(value: &Value, depth: usize) -> bool {
    match value {
        Value::String(_) => true,
        _ if depth > MAX_DEPTH => true,
        Value::Array(list) => list.iter().any(|v| holds_text(v, depth + 1)),
        Value::Object(map) => map.values().any(|v| holds_text(v, depth + 1)),
        _ => false,
    }
}

/// Whether the active document's security forbids copying its text (and pictures of it): Nora gets none of it.
fn forbids_copying(app: &PdfCraftApp) -> bool {
    app.active_ids().and_then(|(_, id)| app.session.get(id)).is_some_and(|doc| !doc.allows_copying())
}

fn no_copying(command: &str) -> String {
    fmt(tl!("`{command}` is refused: this document's security forbids copying its text."), &[("command", command)])
}

/// The parameter of `tool` whose value makes the call the person's ([`REFUSED_VALUES`]).
fn refused_value(tool: &str, params: &Value) -> Option<&'static str> {
    REFUSED_VALUES.iter().find_map(|(name, key, values)| {
        let value = params.get(*key).and_then(Value::as_str).map(|v| v.trim().to_ascii_lowercase());
        (*name == tool && value.is_some_and(|v| values.contains(&v.as_str()))).then_some(*key)
    })
}

/// The first parameter name, at any depth and in any case, that names a password (`password`, `open_password`,
/// `userPassword`…).
fn password_key(params: &Value) -> Option<String> {
    find_key(params, &|key, _| key.contains("password") || key.contains("passphrase"))
}

/// The arguments of `tool` for Nora's `params`: an object, whose `doc` (when the tool takes one) is the active document.
fn arguments(app: &PdfCraftApp, tool: &ToolDef, command: &str, params: &Value) -> Result<Value, String> {
    let mut args = match params {
        Value::Null => Map::new(),
        Value::Object(map) => map.clone(),
        _ => return Err(fmt(tl!("The parameters of `{command}` must be an object."), &[("command", command)])),
    };
    if tool.input_schema.get("properties").and_then(|p| p.get("doc")).is_some() {
        let (_, id) = app.active_ids().ok_or_else(no_document)?;
        if args.get("doc").is_some_and(|doc| !doc.is_null() && doc.as_u64() != Some(id.0)) {
            return Err(tl!("Nora works in the document open in this window: `doc` names another one.").to_string());
        }
        args.insert("doc".into(), json!(id.0));
    }
    Ok(Value::Object(args))
}

/// Runs a tool in the window's documents: the window's session is swapped into the tools for the call and back out after
/// it, whatever happens. A tool that panics is reported, and the documents are kept.
fn call(app: &mut PdfCraftApp, name: &str, args: &Value) -> Result<Vec<Content>, String> {
    std::mem::swap(app.nora.automation.session_mut(), &mut app.session);
    let automation = &mut app.nora.automation;
    let result = pdfcraft_engine::guard(|| automation.call(name, args));
    std::mem::swap(app.nora.automation.session_mut(), &mut app.session);
    match result {
        Ok(Ok(contents)) => Ok(contents),
        Ok(Err(error)) => Err(error.to_string()),
        Err(panic) => {
            Err(fmt(tl!("`{command}` failed unexpectedly ({error}); the document was not changed."), &[("command", name), ("error", &panic)]))
        }
    }
}

/// What a tool answered, as Nora reads it: its JSON (without the paths of the person's files), and a picture as a
/// base64 PNG.
fn output(contents: Vec<Content>) -> Value {
    use base64::Engine as _;
    let mut values: Vec<Value> = contents
        .into_iter()
        .map(|content| match content {
            Content::Json(value) => without_paths(value, 0),
            Content::Png { data, width, height } => {
                json!({ "png": base64::engine::general_purpose::STANDARD.encode(data), "width": width, "height": height })
            }
        })
        .collect();
    if values.len() == 1
        && let Some(value) = values.pop()
    {
        return value;
    }
    json!({ "contents": values })
}

/// `value` without the paths of files (`"path": "/Users/…/contract.pdf"`): the person's folders are none of the server's
/// business. A bookmark's path, a list of numbers, stays.
fn without_paths(value: Value, depth: usize) -> Value {
    match value {
        Value::Object(map) if depth < MAX_DEPTH => Value::Object(
            map.into_iter().filter(|(key, value)| !(key == "path" && value.is_string())).map(|(k, v)| (k, without_paths(v, depth + 1))).collect(),
        ),
        Value::Array(list) if depth < MAX_DEPTH => Value::Array(list.into_iter().map(|v| without_paths(v, depth + 1)).collect()),
        other => other,
    }
}

/// The texts of a document's state (after a command, `automation::json::summary`): its file's name and the steps to undo and
/// redo.
const STATE_WORDS: &[&str] = &["name", "undo", "redo"];

/// `answer` in facts alone when it holds nothing but a document's state (or a batch of such answers): no file name, and
/// whether there is a step to undo or redo instead of its name. Those names are the editor's own words, written as orders in
/// English (« Remove redaction marks »): the server's guard, which looks for orders hidden in a document, took one for such
/// an order beside some file names, and Nora told the person their PDF held instructions. Nothing of the document is left in
/// such an answer, so nothing can hide in it. An answer that holds any other text goes as it is: measured with the guard's
/// model (26.12.2026), without these words it let through orders it refuses with them.
fn state_in_facts(mut answer: Value) -> Value {
    fn facts(value: &Value) -> bool {
        match value {
            Value::String(_) | Value::Object(_) => false,
            Value::Array(list) => list.iter().all(facts),
            _ => true,
        }
    }
    let bare = |value: &Value| {
        value.as_object().is_some_and(|map| {
            STATE_WORDS.iter().all(|key| map.contains_key(*key)) && map.iter().all(|(key, value)| STATE_WORDS.contains(&key.as_str()) || facts(value))
        })
    };
    let strip = |value: &mut Value| {
        if let Some(map) = value.as_object_mut() {
            map.remove("name");
            for step in ["undo", "redo"] {
                if let Some(said) = map.get_mut(step) {
                    *said = Value::Bool(said.is_string());
                }
            }
        }
    };
    if bare(&answer) {
        strip(&mut answer);
    } else if let Some(entries) = answer.get_mut("results").and_then(Value::as_array_mut)
        && entries.iter().all(|entry| entry.get("result").is_some_and(bare))
    {
        entries.iter_mut().filter_map(|entry| entry.get_mut("result")).for_each(strip);
    }
    answer
}

/// Several commands in order. The first that fails ends the batch with an error, and the document goes back to how it
/// was before the batch (see [`change`]).
fn batch(app: &mut PdfCraftApp, commands: &[CommandCall]) -> Result<Value, String> {
    if commands.len() > MAX_BATCH {
        return Err(fmt(tl!("Commands in one batch: {count} at most."), &[("count", &MAX_BATCH.to_string())]));
    }
    let mut results = Vec::new();
    for call in commands {
        match execute(app, &call.command, &call.params) {
            Ok(value) => results.push(json!({ "command": call.command, "ok": true, "result": value })),
            Err(error) => return Err(fmt(tl!("`{command}` failed: {error}"), &[("command", &call.command), ("error", &error)])),
        }
    }
    Ok(json!({ "results": results }))
}

/// A text extractor for the pages of `doc`, made when a page's text isn't at hand already.
struct Pages<'a> {
    doc: &'a Document,
    view: &'a crate::DocView,
    renderer: Option<PageRenderer>,
}

impl<'a> Pages<'a> {
    fn new(doc: &'a Document, view: &'a crate::DocView) -> Self {
        Pages { doc, view, renderer: None }
    }

    /// The text of `page` (0-based): the one the view has, else read from the document as the view reads it.
    fn text(&mut self, page: usize) -> Option<Arc<PageText>> {
        if let Some(text) = self.view.session.texts.get(&page) {
            return Some(Arc::clone(text));
        }
        let doc = self.doc;
        let renderer = self.renderer.get_or_insert_with(|| {
            // The layers shown and hidden as the view shows them (the engine's own conversion), so that the glyphs are the
            // view's and a selection lands where it is drawn.
            let layers = doc.info.layers.iter().map(|l| (l.id.0 as i32, l.id.1 as i32, l.visible)).collect();
            let config = RenderConfig {
                password: doc.password.as_deref().map(Arc::from),
                layers: Arc::new(layers),
                hide_comments: doc.comments_hidden(),
                ..RenderConfig::default()
            };
            PageRenderer::new(doc.display.clone(), config)
        });
        let out = renderer.render(RenderRequest { page, kind: RequestKind::Text, tile: None, scale: 1.0, tag: 0, preview: false });
        if out.error.is_some() {
            return None;
        }
        out.text
    }
}

/// The order Nora reads `count` pages in: the visible ones (0-based), then the others in order. With none visible, the
/// current one first.
fn reading_order(count: usize, visible: &[usize], current: usize) -> Vec<usize> {
    let mut first: Vec<usize> = visible.iter().copied().filter(|p| *p < count).collect();
    first.sort_unstable();
    first.dedup();
    if first.is_empty() && current < count {
        first.push(current);
    }
    let rest = (0..count).filter(|p| !first.contains(p));
    first.iter().copied().chain(rest).collect()
}

/// The text Nora reads: each page under a line that names it (`Page 2 (current, visible):`), pages a blank line apart,
/// cut at `max_chars` characters and `max_pages` pages. Also how many pages were read, and whether anything was left out.
fn assemble(
    pages: impl Iterator<Item = (usize, String)>,
    count: usize,
    current: usize,
    visible: &[usize],
    max_chars: usize,
    max_pages: usize,
) -> (String, usize, bool) {
    let mut text = String::new();
    let mut chars = 0;
    let mut read = 0;
    let mut cut = false;
    for (page, page_text) in pages {
        if read >= max_pages || chars >= max_chars {
            cut = true;
            break;
        }
        let marks: Vec<&str> =
            [(page == current, "current"), (visible.contains(&page), "visible")].into_iter().filter(|(on, _)| *on).map(|(_, m)| m).collect();
        let marks = if marks.is_empty() { String::new() } else { format!(" ({})", marks.join(", ")) };
        let block = format!("{}Page {}{marks}:\n{}", if read == 0 { "" } else { "\n\n" }, page + 1, page_text.trim_end());
        let room = max_chars - chars;
        let length = block.chars().count();
        if length > room {
            text.extend(block.chars().take(room));
            read += 1;
            cut = true;
            break;
        }
        text.push_str(&block);
        chars += length;
        read += 1;
    }
    (text, read, cut || read < count)
}

/// What Nora learns when she reads the document: its name, its page count, the current page and the visible ones, the
/// text of its pages (the visible ones first, cut at a length that fits her), and the selected text. A document whose
/// security forbids copying its text gives none of it.
fn observe(app: &mut PdfCraftApp) -> Result<Value, String> {
    let (i, id) = app.active_ids().ok_or_else(no_document)?;
    let (Some(doc), Some(view)) = (app.session.get(id), app.views.get(i)) else { return Err(no_document()) };
    let count = doc.info.pages.len();
    let current = view.current().min(count.saturating_sub(1));
    let visible: Vec<usize> = view.visible_page_rects().into_iter().map(|(page, _)| page).filter(|page| *page < count).collect();
    let order = reading_order(count, &visible, current);
    let allowed = doc.allows_copying();
    let selection: String =
        if allowed { view.selected_text().unwrap_or_default().chars().take(MAX_SELECTION_CHARS).collect() } else { String::new() };
    let room = MAX_OBSERVED_CHARS - selection.chars().count();
    let (text, read, truncated) = if allowed {
        let mut pages = Pages::new(doc, view);
        let texts = order.into_iter().map(|page| (page, pages.text(page).map(|t| t.plain_text()).unwrap_or_default()));
        assemble(texts, count, current, &visible, room, MAX_OBSERVED_PAGES)
    } else {
        (String::new(), 0, count > 0)
    };
    let mut visible: Vec<usize> = visible.into_iter().map(|page| page + 1).collect();
    visible.sort_unstable();
    visible.dedup();
    let mut seen = json!({
        "name": doc.name,
        "pages": count,
        "currentPage": if count == 0 { 0 } else { current + 1 },
        "visiblePages": visible,
        "pagesRead": read,
        "text": text,
        "textTruncated": truncated,
        "selection": { "text": selection },
        "editable": doc.read_only_reason.is_none(),
        "unsaved": doc.dirty,
    });
    if !allowed && let Some(map) = seen.as_object_mut() {
        map.insert("textRefused".into(), json!(crate::copy_refused()));
    }
    Ok(seen)
}

/// Selects the `occurrence`-th time `needle` appears in the document, pages in order, as written, the way the person
/// selects text on a page, and brings its page into view.
fn select_text(app: &mut PdfCraftApp, needle: &str, occurrence: u32) -> Result<Value, String> {
    let (i, id) = app.active_ids().ok_or_else(no_document)?;
    // Where and how often a text occurs would spell out a document that forbids copying it.
    if forbids_copying(app) {
        return Err(no_copying("doc_select_text"));
    }
    let wanted = usize::try_from(occurrence).unwrap_or(usize::MAX).max(1);
    let found = {
        let (Some(doc), Some(view)) = (app.session.get(id), app.views.get(i)) else { return Err(no_document()) };
        let count = doc.info.pages.len();
        let mut pages = Pages::new(doc, view);
        let mut seen = 0usize;
        let mut found = None;
        for page in 0..count.min(MAX_SEARCHED_PAGES) {
            let Some(text) = pages.text(page) else { continue };
            for range in text.find_opts(needle, true, false) {
                seen += 1;
                if seen == wanted && !range.is_empty() {
                    found = Some((page, range, text.clone()));
                    break;
                }
            }
            if found.is_some() {
                break;
            }
        }
        match found {
            Some(found) => found,
            None if seen > 0 => {
                return Err(fmt(
                    tl!("Occurrences of “{text}” in the document: {count} (not {occurrence})."),
                    &[("text", needle), ("count", &seen.to_string()), ("occurrence", &wanted.to_string())],
                ));
            }
            None if count > MAX_SEARCHED_PAGES => {
                return Err(fmt(
                    tl!("“{text}” is not in the first {pages} pages of the document."),
                    &[("text", needle), ("pages", &MAX_SEARCHED_PAGES.to_string())],
                ));
            }
            None => return Err(fmt(tl!("“{text}” is not in the document."), &[("text", needle)])),
        }
    };
    let (page, range, text) = found;
    let view = app.views.get_mut(i).ok_or_else(no_document)?;
    view.session.texts.entry(page).or_insert(text);
    view.select_text(page, range.start, range.end.saturating_sub(1));
    view.go_to_page(page);
    // What Nora asked for, not the page's text: a document that forbids copying its text gives none of it.
    Ok(json!({ "page": page + 1, "text": needle, "occurrence": wanted }))
}

/// Types Nora's text: into the form field being filled (its text editor open without the keyboard: the person is not
/// typing in it, or Nora would be waiting), else into a new text box comment on the current page, in the first free
/// place (never over the page's text, its comments or its fields), else at the top of the page. A single-line field
/// takes the lines on one line.
fn type_text(app: &mut PdfCraftApp, text: &str, _paragraphs: bool) -> Result<Value, String> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    if text.trim().is_empty() {
        return Err(tl!("There is no text to type.").to_string());
    }
    let (i, id) = app.active_ids().ok_or_else(no_document)?;
    if let Some(typed) = type_in_field(app, i, id, &text)? {
        return Ok(typed);
    }
    let (page, rect, free) = {
        let (Some(doc), Some(view)) = (app.session.get(id), app.views.get(i)) else { return Err(no_document()) };
        if doc.info.pages.is_empty() {
            return Err(no_document());
        }
        let page = view.current().min(doc.info.pages.len().saturating_sub(1));
        let page_text = Pages::new(doc, view).text(page);
        let (rect, free) = place_text_box(doc, page_text.as_deref(), page, &text);
        (page, rect, free)
    };
    let author = app.comment_prefs.author.clone();
    let args = json!({
        "doc": id.0,
        "page": page + 1,
        "type": "textbox",
        "rect": rect,
        "contents": text,
        "author": author,
        "font_size": TEXT_SIZE,
    });
    let added = call(app, "comment_add", &args).map(output)?;
    let mut typed = json!({ "page": page + 1, "textBox": true, "rect": rect, "freeSpace": free });
    // What the box stored as typed but draws with `?` (its font can't draw it): said, not silent.
    if let Some(warnings) = added.get("warnings") {
        typed["warnings"] = warnings.clone();
    }
    Ok(typed)
}

/// Fills the text field whose editor is open, when one is: `None` otherwise.
fn type_in_field(app: &mut PdfCraftApp, i: usize, id: DocId, text: &str) -> Result<Option<Value>, String> {
    let Some(focus) = app.views.get(i).and_then(|v| v.session.forms.focus.clone()) else { return Ok(None) };
    let Some(field) = app.session.get(id).and_then(|d| d.form.iter().find(|f| f.name == focus.name).cloned()) else { return Ok(None) };
    if field.kind != FormFieldKind::Text || field.read_only() {
        return Ok(None);
    }
    let value = if field.has(field_flags::MULTILINE) { text.to_string() } else { text.split('\n').collect::<Vec<_>>().join(" ") };
    if let Some(view) = app.views.get_mut(i) {
        view.session.forms.focus = None;
    }
    if let Err(e) = app.session.apply(id, Edit::SetFieldValue { name: field.name.clone(), value: FieldValue::Text(value) }) {
        if let Some(view) = app.views.get_mut(i) {
            view.session.forms.focus = Some(focus);
        }
        return Err(e.to_string());
    }
    let page = field.widgets.get(focus.widget).and_then(|w| w.page).map(|p| p + 1);
    let mut typed = json!({ "field": field.name, "page": page });
    // What the field stored as typed but draws with `?` (its font can't draw it): said, not silent.
    let notices: Vec<String> = app.session.get(id).map(|d| d.edit_notices.iter().map(ToString::to_string).collect()).unwrap_or_default();
    if !notices.is_empty() {
        typed["warnings"] = json!(notices);
    }
    Ok(Some(typed))
}

/// Where Nora's text box goes on `page` (0-based), in points from the top-left of the displayed page: the first place,
/// top to bottom and left to right inside the page's margins, that touches no text, comment or form field of the page;
/// else the top-left corner inside the margins, where it goes when nothing says where. Also whether the place is free.
fn place_text_box(doc: &Document, text: Option<&PageText>, page: usize, contents: &str) -> ([f32; 4], bool) {
    let Some(info) = doc.info.pages.get(page) else { return ([MARGIN, MARGIN, MARGIN + 120.0, MARGIN + 24.0], false) };
    let (width, height) = (info.width.max(1.0), info.height.max(1.0));
    let (w, h) = text_box_size(contents, (width - 2.0 * MARGIN).max(48.0));
    let view_rect = |r: [f32; 4]| {
        let ([x0, y0], [x1, y1]) = (info.user_to_view(r[0], r[1]), info.user_to_view(r[2], r[3]));
        [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)]
    };
    let mut taken: Vec<[f32; 4]> = text.map(line_boxes).unwrap_or_default();
    taken.extend(doc.info.annotations.iter().filter(|a| a.page == page).map(|a| view_rect(a.rect)));
    taken.extend(
        doc.form
            .iter()
            .flat_map(|f| f.widgets.iter())
            .filter(|w| w.page == Some(page) && !w.hidden)
            .map(|w| view_rect([w.rect[0] as f32, w.rect[1] as f32, w.rect[2] as f32, w.rect[3] as f32])),
    );
    let fallback = [MARGIN, MARGIN, (MARGIN + w).min(width), (MARGIN + h).min(height)];
    match free_place(&taken, width, height, w, h) {
        Some(rect) => (rect, true),
        None => (fallback, false),
    }
}

/// The box of each line of a page's text, in view space: past [`MAX_TAKEN`] lines, one more, which tells the search for
/// free space to give up (a page made of thousands of lines can't hold the window).
fn line_boxes(text: &PageText) -> Vec<[f32; 4]> {
    let mut boxes: Vec<[f32; 4]> = Vec::new();
    let mut index: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    for (glyph, line) in text.glyphs.iter().zip(text.line_of.iter()) {
        let r = glyph.rect;
        match index.get(line).copied() {
            Some(n) => {
                if let Some(b) = boxes.get_mut(n) {
                    *b = [b[0].min(r[0]), b[1].min(r[1]), b[2].max(r[2]), b[3].max(r[3])];
                }
            }
            None if boxes.len() > MAX_TAKEN => break,
            None => {
                index.insert(*line, boxes.len());
                boxes.push(r);
            }
        }
    }
    boxes
}

/// The size of a text box for `contents` in [`TEXT_SIZE`] points, at most `max_width` wide (longer lines wrap).
fn text_box_size(contents: &str, max_width: f32) -> (f32, f32) {
    let per_char = TEXT_SIZE * 0.55;
    let line_height = TEXT_SIZE * 1.35;
    let mut lines = 0.0f32;
    let mut widest = 0.0f32;
    for line in contents.split('\n') {
        let natural = line.chars().count() as f32 * per_char + 8.0;
        widest = widest.max(natural.min(max_width));
        lines += (natural / max_width).ceil().max(1.0);
    }
    (widest.clamp(96.0_f32.min(max_width), max_width), (lines * line_height + 8.0).max(line_height + 8.0))
}

/// The first `w`×`h` place, top to bottom and left to right inside the margins of a `width`×`height` page, that stays
/// [`GAP`] away from every rectangle of `taken`: tried at most [`GAP`] points apart, edges included, or at [`MAX_TRIES`]
/// steps along a side of a huge page.
fn free_place(taken: &[[f32; 4]], width: f32, height: f32, w: f32, h: f32) -> Option<[f32; 4]> {
    let (room_x, room_y) = (width - 2.0 * MARGIN - w, height - 2.0 * MARGIN - h);
    if taken.len() > MAX_TAKEN || !(room_x >= 0.0 && room_y >= 0.0 && room_x.is_finite() && room_y.is_finite()) {
        return None;
    }
    let fits = |r: [f32; 4]| taken.iter().all(|t| r[2] + GAP <= t[0] || t[2] + GAP <= r[0] || r[3] + GAP <= t[1] || t[3] + GAP <= r[1]);
    // How many steps along a side, and where the k-th of n falls (the last on the edge itself).
    let steps = |room: f32| ((room / GAP).ceil().min(MAX_TRIES as f32) as usize).max(1);
    let at = |room: f32, k: usize, n: usize| if k >= n { room } else { room * k as f32 / n as f32 };
    let (across, down) = (steps(room_x), steps(room_y));
    for row in 0..=down {
        let y = MARGIN + at(room_y, row, down);
        for column in 0..=across {
            let x = MARGIN + at(room_x, column, across);
            let r = [x, y, x + w, y + h];
            if fits(r) {
                return Some(r);
            }
        }
    }
    None
}

/// A page as a picture, to look at the result (`render_preview`, a base64 PNG; `scale` 1 is 1,024 pixels on its longer
/// side).
fn render_page(app: &mut PdfCraftApp, page: u32, scale: f64) -> Result<Value, String> {
    let (_, id) = app.active_ids().ok_or_else(no_document)?;
    // A picture of a page is its text too, as the editor's snapshots and exported pictures are.
    if forbids_copying(app) {
        return Err(no_copying("doc_render_page"));
    }
    let count = app.session.get(id).map_or(0, |d| d.info.pages.len());
    if page == 0 || usize::try_from(page).ok().is_none_or(|p| p > count) {
        return Err(fmt(tl!("There is no page {page}: the last page is {count}."), &[("page", &page.to_string()), ("count", &count.to_string())]));
    }
    let scale = if scale.is_finite() { scale.clamp(0.1, 4.0) } else { 1.0 };
    let max_side = (1024.0 * scale).round().clamp(64.0, 4096.0) as u32;
    let mut picture = call(app, "render_preview", &json!({ "doc": id.0, "page": page, "max_side": max_side })).map(output)?;
    if let Some(map) = picture.as_object_mut() {
        map.insert("page".into(), json!(page));
        map.insert("pages".into(), json!(count));
    }
    Ok(picture)
}

/// Saves the document with the app's own Save: to its file, or, for one without a file of its own, through its Save As
/// (the hosting page, a dialog, or a download). The person said yes first.
fn save(app: &mut PdfCraftApp) -> Result<Value, String> {
    let (_, id) = app.active_ids().ok_or_else(no_document)?;
    let name = app.session.get(id).map(|d| d.name.clone()).ok_or_else(no_document)?;
    // What the save says (a notice posted while it runs) is the reason a refused one gives.
    let shown = app.last_notice.take();
    let ctx = ctx_of(app);
    let written = app.save_active(&ctx, crate::SaveTarget::InPlace);
    let said = app.last_notice.clone();
    if app.last_notice.is_none() {
        app.last_notice = shown;
    }
    let unsaved = app.session.get(id).is_some_and(|d| d.dirty);
    if written || !unsaved {
        return Ok(json!({ "saved": true, "name": name }));
    }
    match said {
        Some(why) => Err(fmt(tl!("{name} was not saved: {why}"), &[("name", &name), ("why", &why)])),
        // The person is asked where to save it; the answer comes later, from them.
        None => Ok(json!({ "saved": false, "name": name, "asking": "the person chooses where to save it" })),
    }
}

/// Takes back the last change Nora made, whole, while the document is as she left it: had the person changed it since,
/// the same undo steps would take back their work.
fn undo(app: &mut PdfCraftApp) -> Result<Value, String> {
    let Some(change) = app.nora.changes.pop() else { return Err(tl!("Nora has nothing left to undo.").to_string()) };
    if revision_of(app) != Some((change.doc, change.after)) {
        // Nora's earlier changes lie under the person's too.
        app.nora.changes.clear();
        return Err(tl!("The document has changed since Nora's last change: use Undo in the editor instead.").to_string());
    }
    // The editor keeps so many undo steps: a change whose first steps fell out of them can't be taken back whole (nor
    // can the ones before it).
    if app.session.get(change.doc).map_or(0, Document::undo_depth) < change.steps {
        app.nora.changes.clear();
        return Err(tl!("Nora's change is too old to be taken back whole: use Undo in the editor instead.").to_string());
    }
    for done in 0..change.steps {
        if let Err(e) = app.session.undo(change.doc) {
            app.nora.changes.clear();
            refresh(app, change.doc);
            return Err(fmt(
                tl!("Undo failed at step {step} of {count}: {error}"),
                &[("step", &(done + 1).to_string()), ("count", &change.steps.to_string()), ("error", &e.to_string())],
            ));
        }
    }
    refresh(app, change.doc);
    // The change before it can be undone in turn when nothing came between the two.
    let now = revision_of(app);
    if let (Some(previous), Some((id, generation))) = (app.nora.changes.last_mut(), now)
        && previous.doc == id
        && previous.after == change.before
    {
        previous.after = generation;
    }
    Ok(json!({ "undone": change.steps }))
}

/// What the pane lets the panel ask of the conversation: not a card's answer. The panel of craft-libs draws the answer
/// buttons of a card that waits for the person (a letter's template to confirm, an appointment to add, a mailbox to
/// choose); NeoPDF's new Nora functions wait (24.10.2026), so here a card is only read. A link's click goes through
/// (25.12.2026): what Nora files from the open document is found by its link.
fn kept(action: &PanelAction) -> bool {
    !matches!(action, PanelAction::AnswerCard { .. } | PanelAction::ChooseOnCard { .. })
}

/// The calls of the conversation the pane hands to the host: the thread, a message, the replies, Nora's actions and what
/// they gave. Anything else (a card's answer) is answered here as refused, and never reaches the instance.
const CALLS: &[&str] = &[
    craft_nora::protocol::START_OR_RESUME_THREAD,
    craft_nora::protocol::POST_MESSAGE,
    craft_nora::protocol::GET_MESSAGES,
    craft_nora::protocol::GET_ACTIONS,
    craft_nora::protocol::RECEIVE_OBSERVATION,
];

/// Hands one call to the host. Without a connection the call fails at once, as an unavailable server; one that is no call
/// of the conversation ([`CALLS`]) as a refused one. The dictation's call (`STT_TRANSCRIBE`) goes only where the host said
/// it carries one (`nora_dictation`), the only place the pane offers its microphone.
fn send(app: &mut PdfCraftApp, request: HttpRequest) -> Vec<Output> {
    let dictation = app.nora_dictation && request.path == craft_nora::protocol::STT_TRANSCRIBE;
    if !dictation && !CALLS.contains(&request.path.as_str()) {
        return app.nora.session.handle(Input::Http(HttpResponse { id: request.id, status: 403, body: String::new() }));
    }
    match &app.nora_http {
        Some(http) => {
            http(request);
            Vec::new()
        }
        None => app.nora.session.handle(Input::Http(HttpResponse { id: request.id, status: 503, body: String::new() })),
    }
}

// //// Neoffice — the Drive's id of the open document: without it no gesture on the file (file it, scan it, send it) finds
// //// it on the server, which reads it again under the person's rights and never believes it as it comes.
/// The id the hosting page gave the open document: the page's last file, when the document is that file (its name), and
/// only an id that reads as one ([`DocumentInfo::file_id`]).
fn named_file(app: &PdfCraftApp, name: &str) -> Option<String> {
    let (sent, id, _) = app.nora_file.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()?;
    let sent = std::path::Path::new(&sent).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or(sent);
    if sent != name {
        return None;
    }
    DocumentInfo::file_id(&id?)
}

/// Whether the open document is a file of the Drive, by the page's word.
fn on_a_drive_file(app: &PdfCraftApp) -> bool {
    app.active_ids().and_then(|(_, id)| app.session.get(id)).is_some_and(|doc| named_file(app, &doc.name).is_some())
}

/// Where the person is: the editor, the document's name and page count, and the selected text (none from a document whose
/// security forbids copying its text).
fn context_of(app: &PdfCraftApp) -> PageContext {
    let open = app.active_ids().and_then(|(i, id)| Some((app.session.get(id)?, app.views.get(i)?)));
    let Some((doc, view)) = open else { return PageContext::editor(AppKind::Pdf, DocumentInfo::named("")) };
    let selection = view
        .selected_text()
        .filter(|text| !text.trim().is_empty() && doc.allows_copying())
        .map(|text| Selection { text: text.chars().take(MAX_SELECTION_CHARS).collect() });
    let pages = u32::try_from(doc.info.pages.len()).ok();
    PageContext::editor(AppKind::Pdf, DocumentInfo { name: doc.name.clone(), id: named_file(app, &doc.name), pages, selection })
}

/// The words of the pane in the interface language. The panel draws its own head (Nora's sphere and her name), so the title
/// is her name, which is the same in every language.
fn labels() -> NoraLabels {
    NoraLabels {
        title: "Nora".to_string(),
        new_conversation: tl!("New conversation").to_string(),
        undo: tl!("Undo").to_string(),
        undo_hint: tl!("Undo the last change Nora made to the document").to_string(),
        placeholder: tl!("Ask Nora…").to_string(),
        send: tl!("Send").to_string(),
        stop: tl!("Stop").to_string(),
        working: tl!("Nora is working…").to_string(),
        stopped: tl!("Stopped.").to_string(),
        empty: tl!("Ask Nora to read, summarize, fill in or annotate your document.").to_string(),
        confirm_heading: tl!("Nora wants to:").to_string(),
        allow: tl!("Allow").to_string(),
        refuse: tl!("Refuse").to_string(),
        // A card's Open: drawn only where the embedding page opens a page (`open_links`).
        open: tl!("Open").to_string(),
        describe,
    }
}

/// The close button, the greeting and the ready requests of an empty page, in the interface language.
fn pane_words(on_a_drive_file: bool, narrow: bool) -> PaneWords {
    let mut suggestions = vec![tl!("Summarise this PDF").to_string()];
    // Under the page of a phone four of them have the room, not six: there these two give way to the ones on the file.
    if !(on_a_drive_file && narrow) {
        suggestions.push(tl!("List the key dates and amounts").to_string());
        suggestions.push(tl!("What is this document about?").to_string());
    }
    // What Nora does with the file itself, found on the server by its id: without one these would fail.
    if on_a_drive_file {
        suggestions.push(tl!("Create the purchase invoice").to_string());
        suggestions.push(tl!("Make an expense claim").to_string());
        suggestions.push(tl!("File it with a customer or a project").to_string());
    }
    PaneWords {
        close: tl!("Close panel").to_string(),
        undo_change: tl!("Undo this change").to_string(),
        greeting: tl!("How can I help?").to_string(),
        suggestions,
    }
}

/// What the line under the conversation says of what Nora is doing, in the interface language. Nora does not edit the PDF
/// itself (saving it is the person's to allow), so what she does besides reading is said as looking through it.
fn activity_words() -> ActivityWords {
    ActivityWords {
        thinking: tl!("Nora is thinking…").to_string(),
        reading: tl!("Nora is reading the PDF…").to_string(),
        writing: tl!("Nora is looking through the PDF…").to_string(),
        handing: tl!("Nora is finishing up…").to_string(),
        seconds: tl!("s").to_string(),
    }
}

/// The microphone's words, in the interface language.
fn voice_words() -> VoiceWords {
    VoiceWords {
        dictate: tl!("Dictate").to_string(),
        stop: tl!("Stop and keep what you said").to_string(),
        cancel: tl!("Cancel").to_string(),
        transcribing: tl!("Writing down what you said…").to_string(),
        nothing_heard: tl!("I did not hear anything. Try again, a little closer to the microphone.").to_string(),
        denied: tl!("The microphone is blocked. Allow it for this page, then try again.").to_string(),
        no_microphone: tl!("No microphone found on this computer.").to_string(),
        failed: tl!("The dictation did not work. Try again, or type your request.").to_string(),
    }
}

/// What the pane says of a request a tab in the background kept from acting, and its button to ask again, in the
/// interface language.
fn resume_words() -> ResumeWords {
    ResumeWords { said: tl!("This tab was in the background: Nora could not act in the document.").to_string(), resume: tl!("Resume").to_string() }
}

/// What the pane says, in the interface language, of a reply of Nora's whose turn could not act in the document in time:
/// never shown as done.
fn correction_words() -> CorrectionWords {
    CorrectionWords {
        nothing_done: tl!("Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.").to_string(),
        partly_done: tl!("Not all of this was done: part of it could not run in the document in time.").to_string(),
    }
}

/// A failure of the connection to Nora in the interface language (the panel shows the editor's own sentences, an action
/// it refused, as they come). The server's own words, when it gave some, are shown as they are: the server writes them
/// for the person.
fn error_words(failure: &NoraError) -> String {
    match failure {
        NoraError::Timeout => tl!("Nora did not answer in time.").to_string(),
        NoraError::Unreachable(_) => tl!("Nora could not be reached. Check the connection and try again.").to_string(),
        NoraError::Http(401 | 403) => tl!("Your session has expired. Sign in again.").to_string(),
        NoraError::Http(status) => {
            fmt(tl!("The server could not answer (error {status}). Try again in a moment."), &[("status", &status.to_string())])
        }
        NoraError::Server { message, .. } => message.clone(),
        NoraError::Malformed(_) => tl!("Nora's answer could not be read.").to_string(),
    }
}

/// One sentence for an action waiting for the person's yes, in the interface language.
fn describe(kind: &DocActionKind) -> String {
    match kind {
        DocActionKind::Observe => tl!("Read the document").to_string(),
        // //// Neoffice — the redactions say what they do, in the words of PdfCraft's own Apply button, already translated.
        DocActionKind::Execute { command, .. } if CONFIRMED.contains(&command.as_str()) => tl!("Apply redactions").to_string(),
        DocActionKind::Batch { commands } if commands.iter().any(|call| CONFIRMED.contains(&call.command.as_str())) => {
            tl!("Apply redactions").to_string()
        }
        DocActionKind::Execute { command, .. } => fmt(tl!("Run {command}"), &[("command", command)]),
        DocActionKind::Batch { commands } => match commands.as_slice() {
            [only] => fmt(tl!("Run {command}"), &[("command", &only.command)]),
            _ => fmt(tl!("Run several commands ({count})"), &[("count", &commands.len().to_string())]),
        },
        DocActionKind::SelectText { text, .. } => fmt(tl!("Select “{text}”"), &[("text", &shorten(text))]),
        DocActionKind::TypeText { text, .. } => fmt(tl!("Type “{text}”"), &[("text", &shorten(text))]),
        DocActionKind::RenderPage { page, .. } => fmt(tl!("Look at page {page}"), &[("page", &page.to_string())]),
        DocActionKind::Save => tl!("Save the document").to_string(),
        DocActionKind::Undo => tl!("Undo the last change").to_string(),
        DocActionKind::Print | DocActionKind::ExportPdf | DocActionKind::ExportFile => fmt(tl!("Run {command}"), &[("command", not_yet(kind))]),
    }
}

/// The start of a text, for a sentence that quotes it.
fn shorten(text: &str) -> String {
    let mut short: String = text.chars().take(40).collect();
    if text.chars().count() > 40 {
        short.push('…');
    }
    short
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Mutex;

    use egui::accesskit::Role;
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable;

    use super::*;
    use crate::NoraInbox;

    type Outbox = Arc<Mutex<Vec<HttpRequest>>>;
    type Window = Harness<'static, PdfCraftApp>;

    /// A PDF of 300 × 400 point pages; page `i` shows the lines of `pages[i]` in Helvetica 12, 20 points apart from the top.
    pub(crate) fn pdf(pages: &[&[&str]]) -> Vec<u8> {
        let mut objs: Vec<String> = vec!["<< /Type /Catalog /Pages 2 0 R >>".into()];
        let kids: Vec<String> = (0..pages.len()).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
        objs.push(format!("<< /Type /Pages /Kids [{}] /Count {} /MediaBox [0 0 300 400] >>", kids.join(" "), pages.len()));
        objs.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".into());
        for (i, lines) in pages.iter().enumerate() {
            objs.push(format!("<< /Type /Page /Parent 2 0 R /Contents {} 0 R /Resources << /Font << /F1 3 0 R >> >> >>", 5 + 2 * i));
            let shown: Vec<String> = lines.iter().enumerate().map(|(n, l)| format!("{}({l}) Tj", if n == 0 { "" } else { "0 -20 Td " })).collect();
            let body = format!("BT /F1 12 Tf 30 360 Td {} ET", shown.join(" "));
            objs.push(format!("<< /Length {} >>\nstream\n{body}\nendstream", body.len()));
        }
        let mut out = b"%PDF-1.7\n".to_vec();
        let mut offsets = Vec::new();
        for (i, o) in objs.iter().enumerate() {
            offsets.push(out.len());
            out.extend_from_slice(format!("{} 0 obj\n{o}\nendobj\n", i + 1).as_bytes());
        }
        let xref = out.len();
        out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
        for o in offsets {
            out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
        }
        out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
        out
    }

    /// A window, in English, with `bytes` open as `doc.pdf`.
    fn open(bytes: Vec<u8>) -> PdfCraftApp {
        let mut app = PdfCraftApp::for_unit_tests();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "doc.pdf", None, bytes).unwrap();
        app
    }

    /// The document most tests work on: two pages, the first current.
    fn document() -> PdfCraftApp {
        open(pdf(&[&["Hello big world", "one two one"], &["Second page", "one more"]]))
    }

    // //// Neoffice — the Drive's id goes with the document it came with, and with no other.
    #[test]
    fn the_page_s_file_id_goes_with_the_document_it_names_and_no_other() {
        let app = document();
        assert_eq!(context_of(&app).document.id, None, "a page that named nothing");
        *app.nora_file.lock().unwrap() = Some(("doc.pdf".into(), Some("3fcaa7893c".into()), false));
        assert_eq!(context_of(&app).document.id, Some("3fcaa7893c".into()));
        *app.nora_file.lock().unwrap() = Some(("other.pdf".into(), Some("3fcaa7893c".into()), false));
        assert_eq!(context_of(&app).document.id, None, "another file's id");
        *app.nora_file.lock().unwrap() = Some(("doc.pdf".into(), Some("../x".into()), false));
        assert_eq!(context_of(&app).document.id, None, "not an id");
    }

    /// A host that records the calls and lets the test answer them; the pane is open.
    fn connect(app: &mut PdfCraftApp) -> (Outbox, NoraInbox) {
        let outbox: Outbox = Arc::default();
        let inbox: NoraInbox = Arc::default();
        let sent = outbox.clone();
        app.nora_http = Some(Box::new(move |request| sent.lock().unwrap().push(request)));
        app.nora_inbox = Some(inbox.clone());
        app.nora_pane = true;
        (outbox, inbox)
    }

    fn window(app: PdfCraftApp) -> Window {
        let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
            PdfCraftApp::install_runtime(&cc.egui_ctx);
            app
        });
        // Fonts install on frame 1 and apply on frame 2.
        h.run_steps(6);
        h
    }

    fn answer(inbox: &NoraInbox, request: &HttpRequest, message: Value) {
        let body = json!({ "message": message }).to_string();
        inbox.lock().unwrap().push(HttpResponse { id: request.id, status: 200, body });
    }

    fn take(outbox: &Outbox) -> Vec<HttpRequest> {
        std::mem::take(&mut *outbox.lock().unwrap())
    }

    /// Sends `message` from the pane, gives the conversation an id, and returns the reads that follow.
    fn start(h: &mut Window, outbox: &Outbox, inbox: &NoraInbox, message: &str) -> Vec<HttpRequest> {
        h.state_mut().nora.panel.set_draft(message);
        h.run_steps(2);
        h.get_by_label("Send").click();
        h.run_steps(4);
        let first = take(outbox);
        answer(inbox, &first[0], json!({ "thread_id": "t1" }));
        h.run_steps(6);
        take(outbox)
    }

    /// Hands Nora's `actions` to the pane's reading of its action queue, and returns what the pane said back.
    fn act(h: &mut Window, outbox: &Outbox, inbox: &NoraInbox, polls: &[HttpRequest], actions: Value) -> Vec<HttpRequest> {
        let read = polls.iter().find(|r| r.path.ends_with("get_browser_actions")).expect("the actions are read");
        answer(inbox, read, json!({ "actions": actions }));
        h.run_steps(4);
        take(outbox)
    }

    fn observation<'a>(told: &'a [HttpRequest], callback: &str) -> &'a Value {
        let call = told.iter().find(|r| r.path.ends_with("receive_observation") && r.body["callback_id"] == callback);
        &call.unwrap_or_else(|| panic!("Nora gets an answer for {callback}: {told:?}")).body["observation"]
    }

    fn run(app: &mut PdfCraftApp, kind: DocActionKind) -> Result<Value, String> {
        run_document(app, &kind)
    }

    fn exec(command: &str, params: Value) -> DocActionKind {
        DocActionKind::Execute { command: command.into(), params }
    }

    fn step(command: &str, params: Value) -> CommandCall {
        CommandCall { command: command.into(), params }
    }

    fn doc(app: &PdfCraftApp) -> &Document {
        app.session.get(app.views[0].id).unwrap()
    }

    fn rotation(app: &PdfCraftApp, page: usize) -> u16 {
        doc(app).info.pages[page].rotation
    }

    fn rotate(page: usize) -> DocActionKind {
        exec("page_rotate", json!({ "pages": [page], "degrees": 90 }))
    }

    /// The person's own edit, as the interface makes it.
    fn person_rotates(app: &mut PdfCraftApp, page: usize) {
        assert!(app.apply_edit(&egui::Context::default(), Edit::RotatePages { pages: vec![page], degrees: 90 }));
    }

    #[test]
    fn nora_is_a_command_and_a_preference_kept_between_runs() {
        let mut app = PdfCraftApp::for_unit_tests();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        assert!(!app.nora_pane, "off by default");
        let spec = pdfcraft_engine::commands::command("ui.nora").expect("registered");
        assert_eq!((spec.label, spec.menu), ("Nora assistant", None), "in the palette, not in upstream's menus");
        assert!(app.execute(&egui::Context::default(), "ui.nora"));
        assert!(app.nora_pane, "the command toggles it");
        assert!(app.execute(&egui::Context::default(), "ui.nora"));
        assert!(!app.nora_pane);
        app.set_option(&egui::Context::default(), "nora", "on").unwrap();
        assert!(app.nora_pane);
        assert!(app.set_option(&egui::Context::default(), "nora", "maybe").is_err());
        assert!(app.nora_pane, "a rejected value keeps the setting");
        let mut restored = PdfCraftApp::for_unit_tests();
        restored.apply_settings(&app.settings_snapshot());
        assert!(restored.nora_pane, "kept between runs");
        let mut older = PdfCraftApp::for_unit_tests();
        older.apply_settings(&crate::settings::PdfCraftSettings::default());
        assert!(!older.nora_pane, "settings saved before the pane existed leave it off");
        // The settings of our builds before upstream's typed settings (0.22) kept it under the same name.
        let (imported, _) = crate::settings::import_json(r#"{"nora_pane": true}"#);
        let mut migrated = PdfCraftApp::for_unit_tests();
        migrated.apply_settings(&imported);
        assert!(migrated.nora_pane, "an older build's setting is taken over");
        app.set_option(&egui::Context::default(), "nora", "off").unwrap();
        assert!(!app.nora_pane);
    }

    #[test]
    fn the_preferences_switch_shows_and_hides_the_pane() {
        let mut app = PdfCraftApp::for_unit_tests();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_preferences_at("assistant");
        let mut h = window(app);
        assert!(h.query_all_by_label("Assistant").count() > 0, "the section is there");
        h.get_by_label("Show the Nora assistant pane (experimental)").click_accesskit();
        h.run_steps(4);
        assert!(h.state().nora_pane, "the checkbox turns it on");
        h.get_by_label("Show the Nora assistant pane (experimental)").click_accesskit();
        h.run_steps(4);
        assert!(!h.state().nora_pane, "and off again");
    }

    /// Nothing is drawn while the pane is off; open, without a connection, it says why it can't be used instead of
    /// offering a text box.
    #[test]
    fn without_a_connection_the_pane_says_nora_isnt_available() {
        let mut h = window(document());
        assert!(h.query_by_label("Nora isn't available in this version yet").is_none(), "off by default");
        assert!(h.query_by_label("Nora").is_none());
        h.state_mut().execute(&egui::Context::default(), "ui.nora");
        h.run_steps(4);
        assert!(h.query_by_label("Nora").is_some(), "the pane's title");
        assert!(h.query_by_label("Nora isn't available in this version yet").is_some());
        assert!(h.query_by_label("Ask Nora to read, summarize, fill in or annotate your document.").is_some());
        assert!(h.query_by_role(Role::MultilineTextInput).is_none(), "no text box to lose a message in");
        // The close button of its title row, at the right of the window.
        let close = h.get_all_by_label("Close panel").max_by(|a, b| a.rect().center().x.total_cmp(&b.rect().center().x)).unwrap();
        close.click();
        h.run_steps(4);
        assert!(!h.state().nora_pane);
        assert!(h.query_by_label("Nora isn't available in this version yet").is_none(), "closed, it draws nothing");
    }

    /// Nora's button in the top bar closes the pane and opens it again, on the same conversation; outside a browser
    /// nothing is remembered.
    #[test]
    fn nora_s_button_in_the_top_bar_closes_and_opens_the_pane() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        start(&mut h, &outbox, &inbox, "Bonjour");
        assert_eq!(h.state().nora.session.thread_id(), Some("t1"));
        let button = h.get_by_label("Ask Nora").rect();
        assert!(button.max.y < 60.0, "in the top bar (the test window keeps a margin of its own): {button:?}");
        h.get_by_label("Ask Nora").click();
        h.run_steps(4);
        assert!(!h.state().nora_pane, "closed");
        h.get_by_label("Ask Nora").click();
        h.run_steps(4);
        assert!(h.state().nora_pane, "open again");
        assert_eq!(h.state().nora.session.thread_id(), Some("t1"), "on the same conversation");
        open_as_remembered(h.state_mut());
        assert!(h.state().nora_pane, "nothing remembered outside a browser: open");
        // Where Nora isn't offered: no button.
        let h = window(document());
        assert!(h.query_by_label("Ask Nora").is_none());
    }

    /// A message typed in the pane leaves as the first call of the conversation, carrying where the person is; the host's
    /// answers show up in the pane; the document is left alone.
    #[test]
    fn a_connected_pane_sends_the_message_with_its_context_and_shows_the_reply() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        let generation = doc(h.state()).edit_generation();
        assert!(h.query_by_label("Nora isn't available in this version yet").is_none());
        h.get_by_role(Role::MultilineTextInput).focus();
        h.run_steps(2);
        h.get_by_role(Role::MultilineTextInput).type_text("Summarize the second page");
        h.run_steps(2);
        h.key_press(egui::Key::Enter);
        h.run_steps(4);

        let calls = take(&outbox);
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert!(calls[0].path.ends_with("nora.api.chat.start_or_resume_thread"), "{}", calls[0].path);
        assert_eq!(calls[0].body["message"], "Summarize the second page");
        let context: Value = serde_json::from_str(calls[0].body["context"].as_str().unwrap_or_default()).unwrap();
        assert_eq!(context["surface"], "editor");
        assert_eq!(context["app"], "pdf");
        assert_eq!(context["document"]["name"], "doc.pdf");
        assert_eq!(context["document"]["pages"], 2);
        assert!(h.query_by_label("Summarize the second page").is_some(), "the person's own message is in the transcript");
        assert_eq!(doc(h.state()).edit_generation(), generation, "typing in the pane never edits the document");

        // The server gives the conversation an id; the pane then reads the replies and the actions.
        answer(&inbox, &calls[0], json!({ "thread_id": "t1", "sent_at": 1000.0 }));
        h.run_steps(6);
        let polls = take(&outbox);
        let reads = polls.iter().find(|r| r.path.ends_with("get_messages")).expect("the replies are read");
        let replies = json!([
            { "role": "assistant", "text": "An answer from an earlier conversation.", "ts": 900.0 },
            { "role": "assistant", "text": "Page 2 says hello — in brief.", "ts": 1001.0 }
        ]);
        answer(&inbox, reads, json!({ "messages": replies }));
        // The keyboard is still in the pane's own text box: that is talking to Nora, not typing in the document, so her
        // actions don't wait for it.
        assert!(h.get_by_role(Role::MultilineTextInput).is_focused());
        let told = act(&mut h, &outbox, &inbox, &polls, json!([{ "action": "doc_observe", "callback_id": "c1" }]));
        assert_eq!(observation(&told, "c1")["result"]["pages"], 2);
        assert!(h.query_by_label("Page 2 says hello — in brief.").is_some(), "Nora's reply is shown");
        assert!(h.query_by_label("An answer from an earlier conversation.").is_none(), "a reply older than the send is not");
    }

    /// What Nora asks for in the document is played, and she gets the result by callback.
    #[test]
    fn a_document_action_runs_and_nora_gets_the_observation() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        let polls = start(&mut h, &outbox, &inbox, "Write a greeting");
        let told = act(&mut h, &outbox, &inbox, &polls, json!([{ "action": "doc_type_text", "text": "Bonjour tout le monde", "callback_id": "c1" }]));
        let seen = observation(&told, "c1");
        assert_eq!(seen["ok"], true, "{seen}");
        assert_eq!(seen["result"]["textBox"], true);
        assert_eq!(seen["result"]["freeSpace"], true);
        let typed = doc(h.state()).info.annotations.iter().any(|a| a.subtype == "FreeText" && a.contents.as_deref() == Some("Bonjour tout le monde"));
        assert!(typed, "a text box with Nora's text is on the page");
        assert_eq!(h.state().nora.changes.len(), 1, "one change of Nora's to undo");
    }

    /// A command that is the person's never reaches the document nor the interface, and Nora is told why.
    #[test]
    fn a_refused_command_never_runs() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        let generation = doc(h.state()).edit_generation();
        let theme = h.state().theme_preference;
        let polls = start(&mut h, &outbox, &inbox, "Close your pane, go dark, save and undo");
        let told = act(
            &mut h,
            &outbox,
            &inbox,
            &polls,
            json!([
                { "action": "doc_execute", "command": "ui.nora", "callback_id": "c1" },
                { "action": "doc_execute", "command": "view.theme.dark", "callback_id": "c2" },
                { "action": "doc_execute", "command": "doc_save", "params": {}, "callback_id": "c3" },
                { "action": "doc_batch", "commands": [{ "command": "page_rotate", "params": { "pages": [1], "degrees": 90 } }, { "command": "edit_undo" }], "callback_id": "c4" }
            ]),
        );
        for callback in ["c1", "c2", "c3", "c4"] {
            let seen = observation(&told, callback);
            assert_eq!(seen["ok"], false, "{callback}: {seen}");
            assert!(seen["error"].as_str().unwrap_or_default().contains("refused"), "{callback}: {seen}");
        }
        assert!(h.state().nora_pane, "the pane is the person's");
        assert_eq!(h.state().theme_preference, theme, "and so is the theme");
        assert_eq!(doc(h.state()).edit_generation(), generation, "nothing ran, not even the batch's first command");
    }

    #[test]
    fn nora_reads_the_text_of_the_pages_the_visible_ones_first() {
        let mut app = document();
        app.views[0].go_to_page(1);
        let seen = run(&mut app, DocActionKind::Observe).unwrap();
        assert_eq!(seen["text"], "Page 2 (current):\nSecond page\none more\n\nPage 1:\nHello big world\none two one");
        assert_eq!((seen["pages"].clone(), seen["currentPage"].clone(), seen["pagesRead"].clone()), (json!(2), json!(2), json!(2)));
        assert_eq!(seen["textTruncated"], false);
        assert_eq!(seen["name"], "doc.pdf");
        assert_eq!(seen["editable"], true);
        assert!(seen.get("changed").is_none(), "a reading is no change");
        assert!(app.nora.changes.is_empty());
    }

    #[test]
    fn the_pages_on_screen_come_first_then_the_others_in_order() {
        assert_eq!(reading_order(5, &[3, 2, 9], 0), [2, 3, 0, 1, 4]);
        assert_eq!(reading_order(3, &[], 2), [2, 0, 1], "with none on screen, the current page first");
        assert_eq!(reading_order(0, &[], 0), Vec::<usize>::new());
        let (text, read, cut) = assemble([(1, "b".to_string()), (0, "a".to_string())].into_iter(), 2, 1, &[1], 100, 10);
        assert_eq!((text.as_str(), read, cut), ("Page 2 (current, visible):\nb\n\nPage 1:\na", 2, false));
    }

    #[test]
    fn what_nora_reads_is_cut_at_a_length_that_fits_her() {
        let long = "é".repeat(MAX_OBSERVED_CHARS + 10);
        let (text, read, cut) = assemble(std::iter::once((0, long)), 1, 0, &[], MAX_OBSERVED_CHARS, MAX_OBSERVED_PAGES);
        assert_eq!(text.chars().count(), MAX_OBSERVED_CHARS);
        assert_eq!((read, cut), (1, true));
        // And at a number of pages.
        let pages = (0..5).map(|p| (p, format!("text {p}")));
        let (text, read, cut) = assemble(pages, 5, 0, &[], MAX_OBSERVED_CHARS, 2);
        assert_eq!((read, cut), (2, true));
        assert!(text.contains("text 1") && !text.contains("text 2"), "{text}");
        // A real document of more pages than one reading takes says so.
        let many: Vec<&[&str]> = vec![&["x"]; MAX_OBSERVED_PAGES + 3];
        let mut app = open(pdf(&many));
        let seen = run(&mut app, DocActionKind::Observe).unwrap();
        assert_eq!((seen["pagesRead"].clone(), seen["textTruncated"].clone()), (json!(MAX_OBSERVED_PAGES), json!(true)));
    }

    #[test]
    fn a_long_document_and_a_selection_leave_room_for_the_editor_s_instructions() {
        let line = "a line of the contract, long enough to weigh. ".repeat(3);
        let lines: Vec<&str> = vec![line.as_str(); 30];
        let pages: Vec<&[&str]> = vec![lines.as_slice(); 20];
        let mut app = open(pdf(&pages));
        let seen = run(&mut app, DocActionKind::Observe).unwrap();
        assert_eq!(seen["textTruncated"], json!(true));
        // Her engine keeps 8,000 characters of the whole answer; the editor's instructions take some 3,000 of them.
        assert!(seen.to_string().chars().count() < 4_700, "{}", seen.to_string().chars().count());
    }

    #[test]
    fn the_actions_that_read_a_scan_are_known_alone_and_in_a_batch() {
        assert!(recognizes_text(&exec("ocr_recognize", json!({ "pages": [1] }))));
        assert!(recognizes_text(&DocActionKind::Batch { commands: vec![step("page_rotate", json!({})), step("ocr_recognize", json!({}))] }));
        assert!(!recognizes_text(&exec("text_extract", json!({}))));
        assert!(!recognizes_text(&DocActionKind::Observe));
    }

    #[test]
    fn a_ui_command_and_a_command_reaching_a_file_or_a_password_are_refused() {
        let mut app = document();
        let generation = doc(&app).edit_generation();
        for (command, params) in [
            ("ui.nora", json!({})),
            ("view.theme.dark", json!({})),
            ("edit.undo", json!({})),
            ("edit_redo", json!({})),
            ("page.copy", json!({})),
            ("link_open", json!({ "page": 1, "index": 1 })),
            ("js_run", json!({ "script": "app.alert(1)" })),
            ("command_run", json!({ "id": "page.rotate" })),
            ("doc_open", json!({ "path": "/etc/hosts" })),
            ("comments_hide", json!({ "hidden": true })),
        ] {
            let error = run(&mut app, exec(command, params)).unwrap_err();
            assert!(error.contains("refused"), "{command}: {error}");
        }
        for params in [
            json!({ "pages": [1], "degrees": 90, "path": "/etc/hosts" }),
            json!({ "pages": [1], "degrees": 90, "options": { "FileName": "x" } }),
            json!({ "pages": [1], "degrees": 90, "list": [{ "DIRECTORY": "/" }] }),
            json!({ "pages": [1], "degrees": 90, "out": "copy.pdf" }),
        ] {
            let error = run(&mut app, exec("page_rotate", params.clone())).unwrap_err();
            assert!(error.contains("would reach a file of the computer"), "{params}: {error}");
        }
        let error = run(&mut app, exec("content_update", json!({ "page": 1, "index": 1, "image": "/photo.png" }))).unwrap_err();
        assert!(error.contains("`image` would reach a file"), "{error}");
        let error = run(&mut app, exec("image_edit", json!({ "page": 1, "image": 1, "action": "delete" }))).unwrap_err();
        assert!(!error.contains("would reach a file"), "a picture's number is no file: {error}");
        for params in [json!({ "open_password": "secret" }), json!({ "settings": { "UserPassword": "secret" } })] {
            let error = run(&mut app, exec("doc_protect", params.clone())).unwrap_err();
            assert!(error.contains("is a password"), "{params}: {error}");
        }
        assert_eq!(doc(&app).edit_generation(), generation, "nothing ran");
        // In a batch, a refused command ends it, and what ran before it is put back.
        let commands =
            vec![step("page_rotate", json!({ "pages": [1], "degrees": 90 })), step("page_add_image", json!({ "page": 1, "path": "x.png" }))];
        let error = run(&mut app, DocActionKind::Batch { commands }).unwrap_err();
        assert!(error.contains("would reach a file"), "{error}");
        assert_eq!(rotation(&app, 0), 0, "the batch's first command was put back");
        // `dir` (a direction elsewhere) names no file, and neither does a name that only starts like one.
        assert_eq!(file_key(&json!({ "dir": "up", "path_index": [1, 2], "file_page": 1 })), None);
        assert!(app.nora.changes.is_empty());
    }

    /// Fill & Sign's typed signature and initials are the person's (its text, marks and dates are Nora's), and the
    /// numbers that lead to a bookmark are no file.
    #[test]
    fn a_signature_is_the_person_s_and_a_bookmark_s_path_is_no_file() {
        let mut app = document();
        for kind in ["signature", " Initials "] {
            let error = run(&mut app, exec("fill_sign_add", json!({ "page": 1, "at": [100, 100], "type": kind, "text": "Jeanne" }))).unwrap_err();
            assert!(error.contains("your signature and initials are yours to add"), "{kind}: {error}");
        }
        assert!(app.nora.changes.is_empty(), "nothing ran");
        run(&mut app, exec("fill_sign_add", json!({ "page": 1, "at": [100, 100], "type": "text", "text": "Jeanne" }))).unwrap();
        assert_eq!(file_key(&json!({ "path": [1, 2] })), None);
        assert_eq!(file_key(&json!({ "path": [1, "/etc/hosts"] })).as_deref(), Some("path"));
        assert_eq!(file_key(&json!({ "path": { "to": "/etc/hosts" } })).as_deref(), Some("path"));
        let error = run(&mut app, exec("bookmark_rename", json!({ "path": [1], "title": "Intro" }))).unwrap_err();
        assert!(!error.contains("would reach a file"), "{error}");
    }

    /// The tools Nora may run though the registry command they play is the person's: the document's properties (read,
    /// with no path in what she gets back) and Fill & Sign (its signature and initials refused by value). A tool of a new
    /// version that joins them is looked at first.
    #[test]
    fn a_tool_playing_a_command_of_the_person_s_is_one_looked_at() {
        let allowed: Vec<(&str, &str)> = TOOLS
            .iter()
            .filter_map(|t| {
                let command = t.command?;
                (POLICY.check(command) == Decision::Deny && POLICY.check(t.name) != Decision::Deny && REVIEWED.contains(&t.name))
                    .then_some((t.name, command))
            })
            .collect();
        assert_eq!(allowed, [("doc_info", "file.properties"), ("fill_sign_add", "sign.fill.text")]);
    }

    /// A tool an upstream merge brings is refused until it has been looked at: every name of [`REVIEWED`] is a tool (one
    /// renamed upstream would refuse nothing and leave its new name unreviewed, which is refused: the safe side), and every
    /// tool outside it is refused, by its own name and by the registry command it plays. The 14 that PdfCraft 0.8 to 0.13
    /// brought are spelled out, so that a merge that moves one of them shows here.
    #[test]
    fn the_tools_nobody_reviewed_are_refused() {
        for name in REVIEWED {
            assert!(TOOLS.iter().any(|t| t.name == *name), "{name} is no tool of PdfCraft");
        }
        let unreviewed: Vec<&ToolDef> = TOOLS.iter().filter(|t| !REVIEWED.contains(&t.name)).collect();
        for tool in &unreviewed {
            assert_eq!(tool_for(tool.name).err().as_deref(), Some(format!("`{}` is refused: Nora may not run it.", tool.name).as_str()));
            if let Some(id) = tool.command {
                assert!(tool_for(id).is_err(), "{id}, played by {}, is refused", tool.name);
            }
        }
        let names: Vec<&str> = unreviewed.iter().map(|t| t.name).collect();
        for name in [
            "accessibility_autotag_apply",
            "accessibility_autotag_form_fields",
            "accessibility_find_untagged",
            "accessibility_mark_tag_artifact",
            "accessibility_tag_content",
            "doc_batch",
            "form_add_field_table",
            "form_calculation_order",
            "layer_set",
            "page_reverse",
            "page_transition_set",
            "standards_remove_id",
            "text_word_count",
            "xfa_to_static",
        ] {
            assert!(names.contains(&name), "{name} is refused until it is reviewed");
        }
        // //// Neoffice — and the 25 that PdfCraft 0.18 to 0.21 brought (bookmarks and comments copied between documents, 3D models,
        // Bates numbering over files, OCR review, the printer's marks, copied objects…): none looked at, so all refused.
        for name in [
            "accessibility_layout_table_to_blocks",
            "attachment_edit",
            "bookmark_copy",
            "bookmark_export",
            "bookmark_import",
            "comment_popup",
            "comments_copy",
            "comments_paste",
            "doc_bates_multi",
            "doc_convert_colours",
            "doc_fix_hairlines",
            "doc_printer_marks",
            "form_focus",
            "js_event",
            "model_add",
            "model_render",
            "object_copy",
            "object_paste",
            "ocr_dictionary",
            "ocr_review_apply",
            "ocr_words",
            "page_enhance_scan",
            "printer_papers",
            "text_prepare",
            "text_replace",
        ] {
            assert!(names.contains(&name), "{name} is refused until it is reviewed");
        }
        // Tools looked at still run: one of each kind.
        assert!(tool_for("page_rotate").is_ok() && tool_for("page.rotate").is_ok() && tool_for("comment_add").is_ok());
    }

    /// A document whose security forbids copying its text gives Nora none of it, by reading it or by a tool: a search's
    /// matches and their places would spell it out.
    #[test]
    fn a_document_that_forbids_copying_gives_nora_none_of_its_text() {
        let mut cos = pdfcraft_cos::Document::open(Arc::new(pdf(&[&["Confidential figures"]]))).unwrap();
        cos.set_encryption(&pdfcraft_cos::NewEncryption {
            algorithm: pdfcraft_cos::Algorithm::Aes256,
            user_password: "",
            owner_password: "owner",
            permissions: -1 ^ 0b1_0000,
            encrypt_metadata: true,
            seed: [7; 32],
        })
        .unwrap();
        let mut app = open(pdfcraft_cos::write_full(&cos, &Default::default()).unwrap());
        assert!(!doc(&app).allows_copying());
        for (command, params) in [
            ("text_find", json!({ "query": "figures" })),
            ("text_lines", json!({ "page": 1 })),
            ("text_extract", json!({})),
            ("text_paragraphs", json!({ "page": 1 })),
            ("object_list", json!({ "page": 1 })),
            ("ocr_recognize", json!({ "pages": [1] })),
            ("accessibility_autotag_preview", json!({ "page": 1 })),
            ("doc_audit_redactions", json!({})),
            ("page_render", json!({ "page": 1 })),
            ("render_preview", json!({ "page": 1 })),
            ("comment_image_preview", json!({ "page": 1, "index": 1 })),
            ("links_from_urls", json!({})),
            ("bookmark_from_structure", json!({})),
            ("form_detect_fields", json!({})),
            ("accessibility_tags", json!({ "page": 1 })),
        ] {
            let error = run(&mut app, exec(command, params)).unwrap_err();
            assert!(error.contains("forbids copying its text"), "{command}: {error}");
        }
        for (action, kind) in [
            ("doc_select_text", DocActionKind::SelectText { text: "figures".into(), occurrence: 1 }),
            ("doc_render_page", DocActionKind::RenderPage { page: 1, scale: 1.0 }),
        ] {
            let error = run(&mut app, kind).unwrap_err();
            assert!(error.contains("forbids copying its text") && error.contains(action), "{action}: {error}");
        }
        let seen = run(&mut app, DocActionKind::Observe).unwrap();
        assert!(!seen.to_string().contains("Confidential"), "{seen}");
        // The tool itself refuses every line's text, as it refuses text_extract's.
        let id = app.active_ids().map(|(_, id)| id.0).unwrap();
        assert!(call(&mut app, "text_lines", &json!({ "doc": id, "page": 1 })).is_err());
    }

    #[test]
    fn the_policy_keeps_the_interface_the_files_the_history_and_the_scripts_to_the_person() {
        for refused in [
            "ui.nora",
            "ui.dock.reset",
            "view.theme.dark",
            "view.full_screen",
            "help.website",
            "edit.undo",
            "edit.redo",
            "edit_undo",
            "edit_redo",
            "edit.snapshot",
            "page.copy",
            "page.cut",
            "page.paste",
            "file.save",
            "file.open",
            "doc_save",
            "doc_open",
            "doc_open_revision",
            "doc_close",
            "doc_list",
            "doc_create",
            "doc_combine",
            "doc_split",
            "doc_compare",
            "doc_export_text",
            "doc_print",
            "printers",
            "page_extract",
            "page_insert_file",
            "comments_summarize",
            "comments_hide",
            "view_reading_colors",
            "link_open",
            "js_run",
            "js_enabled",
            "form_set_script",
            "form_set_actions",
            "action_run",
            "command_run",
            "command_batch",
            "sign_document",
            "sign.fill.signature",
            "sign_keychain_ids",
            "text_font_files",
            "create.blank",
            "print.dialog",
            "export.text",
            "tools.js_console",
        ] {
            assert_eq!(POLICY.check(refused), Decision::Deny, "{refused}");
        }
        for allowed in [
            "page_rotate",
            "page.rotate",
            "comment_add",
            "comment_reply",
            "text_extract",
            "text_find",
            "form_fill",
            "doc_set_info",
            "doc_info",
            "redact_mark",
            "bookmark_add",
            "sign_list",
            "print_readiness",
            "render_preview",
            "page_render",
            "link_add",
            "ocr_recognize",
        ] {
            assert_eq!(POLICY.check(allowed), Decision::Allow, "{allowed}");
        }
        // Registry commands that only work through the interface, or that several tools play, name what to do instead.
        let mut app = document();
        assert!(run(&mut app, exec("comment.note", json!({}))).unwrap_err().contains("only through the interface"));
        assert!(run(&mut app, exec("form.prepare", json!({}))).unwrap_err().contains("several tools"));
        assert!(run(&mut app, exec("no.such.command", json!({}))).unwrap_err().contains("not a command of NeoPDF"));
        // A registry command a tool plays is played by it.
        run(&mut app, exec("page.rotate", json!({ "pages": [2], "degrees": 90 }))).unwrap();
        assert_eq!(rotation(&app, 1), 90);
    }

    /// The coordinator's rule: an action that changed nothing says so, so that there is nothing of it to undo.
    #[test]
    fn a_read_only_command_says_it_changed_nothing_and_a_change_does_not() {
        let mut app = document();
        let read = run(&mut app, exec("text_extract", json!({ "pages": [1] }))).unwrap();
        assert_eq!(read["changed"], false, "{read}");
        assert!(read["pages"][0]["text"].as_str().is_some_and(|t| t.contains("Hello big world")), "{read}");
        let batch = run(&mut app, DocActionKind::Batch { commands: vec![step("doc_info", json!({})), step("text_find", json!({ "query": "one" }))] })
            .unwrap();
        assert_eq!(batch["changed"], false, "{batch}");
        assert_eq!(batch["results"].as_array().map(Vec::len), Some(2));
        assert!(app.nora.changes.is_empty(), "nothing to undo");
        let changed = run(&mut app, rotate(1)).unwrap();
        assert!(changed.get("changed").is_none(), "{changed}");
        let typed = run(&mut app, DocActionKind::TypeText { text: "A note".into(), paragraphs: false }).unwrap();
        assert!(typed.get("changed").is_none(), "{typed}");
        assert_eq!(app.nora.changes.len(), 2);
    }

    #[test]
    fn an_action_that_fails_leaves_the_document_as_it_was() {
        let mut app = document();
        let id = app.views[0].id;
        // A saved document whose last edit the person took back: something to redo, nothing unsaved.
        person_rotates(&mut app, 1);
        app.undo(&egui::Context::default());
        let saved = app.session.save_bytes(id).unwrap();
        app.session.mark_saved(id, saved, None).unwrap();
        let (bytes, redo) = (doc(&app).bytes.clone(), doc(&app).can_redo().map(str::to_owned));
        assert!(!doc(&app).dirty && redo.is_some());

        let commands = vec![
            step("page_rotate", json!({ "pages": [1], "degrees": 90 })),
            step("page_delete", json!({ "pages": [2] })),
            step("no_such_tool", json!({})),
        ];
        let error = run(&mut app, DocActionKind::Batch { commands }).unwrap_err();
        assert!(error.contains("no_such_tool"), "{error}");
        let d = doc(&app);
        assert_eq!(d.bytes, bytes, "the document of before");
        assert_eq!((d.info.pages.len(), d.info.pages[0].rotation), (2, 0));
        assert!(!d.dirty, "still saved");
        assert_eq!(d.can_redo().map(str::to_owned), redo, "the person's redo is still there");
        assert!(app.nora.changes.is_empty(), "nothing of Nora's to undo");
        app.redo(&egui::Context::default());
        assert_eq!(rotation(&app, 1), 90, "and it works");
        // A single command that fails changes nothing either.
        assert!(run(&mut app, exec("page_rotate", json!({ "pages": [9], "degrees": 90 }))).is_err());
        assert_eq!(doc(&app).info.pages.len(), 2);
    }

    #[test]
    fn undo_takes_back_a_whole_batch_and_only_what_nora_did() {
        let mut app = document();
        person_rotates(&mut app, 1);
        let commands = vec![
            step("page_rotate", json!({ "pages": [1], "degrees": 90 })),
            step("doc_set_info", json!({ "key": "Title", "value": "Nora's" })),
            step("page_rotate", json!({ "pages": [1], "degrees": 90 })),
        ];
        let results = run(&mut app, DocActionKind::Batch { commands }).unwrap();
        assert_eq!(results["results"].as_array().map(Vec::len), Some(3));
        assert_eq!((rotation(&app, 0), doc(&app).info.title.as_deref()), (180, Some("Nora's")));
        assert_eq!(run(&mut app, DocActionKind::Undo).unwrap(), json!({ "undone": 3 }));
        assert_eq!((rotation(&app, 0), doc(&app).info.title.as_deref().unwrap_or_default()), (0, ""), "the whole batch is gone");
        assert_eq!(rotation(&app, 1), 90, "and the person's own change stays");
        assert_eq!(run(&mut app, DocActionKind::Undo).unwrap_err(), "Nora has nothing left to undo.");
    }

    /// The editor keeps 100 undo steps: a change of Nora's whose first steps fell out of them is not taken back in part.
    #[test]
    fn undo_takes_back_an_old_change_whole_or_not_at_all() {
        let mut app = document();
        let batch =
            |n: usize| DocActionKind::Batch { commands: (0..n).map(|_| step("page_rotate", json!({ "pages": [1], "degrees": 90 }))).collect() };
        for _ in 0..3 {
            run(&mut app, batch(40)).unwrap();
        }
        assert_eq!(doc(&app).undo_depth(), 100);
        assert_eq!(run(&mut app, DocActionKind::Undo).unwrap(), json!({ "undone": 40 }));
        assert_eq!(run(&mut app, DocActionKind::Undo).unwrap(), json!({ "undone": 40 }));
        let error = run(&mut app, DocActionKind::Undo).unwrap_err();
        assert_eq!(error, "Nora's change is too old to be taken back whole: use Undo in the editor instead.");
        assert_eq!(doc(&app).undo_depth(), 20, "none of its 20 steps left was taken back");
        assert!(app.nora.changes.is_empty());
    }

    /// Nora edits, the person undoes it and edits: the pane's Undo would take back the person's edit, so it is refused,
    /// and the person's edit stays.
    #[test]
    fn undo_is_refused_once_the_person_changed_the_document() {
        let mut app = document();
        run(&mut app, rotate(1)).unwrap();
        app.undo(&egui::Context::default());
        person_rotates(&mut app, 1);
        let error = run(&mut app, DocActionKind::Undo).unwrap_err();
        assert_eq!(error, "The document has changed since Nora's last change: use Undo in the editor instead.");
        assert_eq!((rotation(&app, 0), rotation(&app, 1)), (0, 90), "the person's edit stays");
        assert!(app.nora.changes.is_empty(), "Nora's earlier changes lie under it too");
        // Nora edits again after the person: that change is hers to undo.
        run(&mut app, rotate(1)).unwrap();
        run(&mut app, DocActionKind::Undo).unwrap();
        assert_eq!((rotation(&app, 0), rotation(&app, 1)), (0, 90));
    }

    /// Reading, saving or a request that failed leave the document as Nora's last change left it: that change stays hers to
    /// undo, and the one before it too.
    #[test]
    fn undo_survives_a_reading_a_save_and_a_failed_request() {
        let mut app = document();
        let file = std::env::temp_dir().join(format!("pdfcraft-nora-undo-{}.pdf", std::process::id()));
        // The page that hosts the editor takes the save (`host_save`), as in the browser build.
        let _ = &file;
        app.host_save = Some(Box::new(|_, _, _| Ok(())));
        run(&mut app, rotate(1)).unwrap();
        run(&mut app, rotate(2)).unwrap();
        run(&mut app, DocActionKind::Observe).unwrap();
        assert_eq!(run(&mut app, DocActionKind::Save).unwrap()["saved"], true);
        assert!(
            run(
                &mut app,
                DocActionKind::Batch { commands: vec![step("page_rotate", json!({ "pages": [1], "degrees": 90 })), step("nope", json!({}))] }
            )
            .is_err()
        );
        assert_eq!(rotation(&app, 0), 90, "the failed batch was put back");
        run(&mut app, DocActionKind::Undo).unwrap();
        assert_eq!((rotation(&app, 0), rotation(&app, 1)), (90, 0));
        run(&mut app, DocActionKind::Undo).unwrap();
        assert_eq!(rotation(&app, 0), 0, "the change before it, in turn");
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn selecting_finds_the_nth_occurrence_and_selects_it_on_its_page() {
        let mut app = document();
        let found = run(&mut app, DocActionKind::SelectText { text: "one".into(), occurrence: 3 }).unwrap();
        assert_eq!((found["page"].clone(), found["text"].clone()), (json!(2), json!("one")));
        assert_eq!(app.views[0].selected_text().as_deref(), Some("one"), "selected as the person selects text");
        assert_eq!(app.views[0].current(), 1, "on its page");
        let error = run(&mut app, DocActionKind::SelectText { text: "one".into(), occurrence: 4 }).unwrap_err();
        assert_eq!(error, "Occurrences of “one” in the document: 3 (not 4).");
        let error = run(&mut app, DocActionKind::SelectText { text: "absent".into(), occurrence: 1 }).unwrap_err();
        assert_eq!(error, "“absent” is not in the document.");
        assert_eq!(app.views[0].selected_text().as_deref(), Some("one"), "a failed search keeps the selection");
        assert!(app.nora.changes.is_empty(), "selecting is no change");
    }

    #[test]
    fn typing_goes_into_the_field_being_filled_else_a_text_box_in_free_space() {
        let mut app = open(include_bytes!("../tests/data/form.pdf").to_vec());
        // The editor of the field `city` is open; the keyboard is elsewhere (Nora would wait otherwise).
        app.views[0].session.forms.focus = Some(crate::forms_ui::Focus {
            name: "city".into(),
            obj: None,
            widget: 0,
            text: String::new(),
            picked: Vec::new(),
            selection: Default::default(),
            list_open: false,
            calendar_open: false,
        });
        let typed = run(&mut app, DocActionKind::TypeText { text: "Lausanne\nVaud".into(), paragraphs: true }).unwrap();
        assert_eq!((typed["field"].clone(), typed["page"].clone()), (json!("city"), json!(1)));
        let city = doc(&app).form.iter().find(|f| f.name == "city").map(|f| f.value.clone());
        assert_eq!(city, Some(vec!["Lausanne Vaud".to_string()]), "a single-line field takes the lines on one line");
        assert!(app.views[0].session.forms.focus.is_none(), "the editor closed on Nora's text");
        // No field being filled: a text box in free space, clear of the page's fields.
        let typed = run(&mut app, DocActionKind::TypeText { text: "Checked by Nora".into(), paragraphs: false }).unwrap();
        assert_eq!((typed["textBox"].clone(), typed["freeSpace"].clone()), (json!(true), json!(true)));
        let rect: Vec<f32> = typed["rect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
        let d = doc(&app);
        let page = &d.info.pages[0];
        for w in d.form.iter().flat_map(|f| f.widgets.iter()) {
            let ([x0, y0], [x1, y1]) = (page.user_to_view(w.rect[0] as f32, w.rect[1] as f32), page.user_to_view(w.rect[2] as f32, w.rect[3] as f32));
            let apart = rect[2] <= x0.min(x1) || x0.max(x1) <= rect[0] || rect[3] <= y0.min(y1) || y0.max(y1) <= rect[1];
            assert!(apart, "the box {rect:?} covers a field at {:?}", [x0, y0, x1, y1]);
        }
        assert!(d.info.annotations.iter().any(|a| a.subtype == "FreeText" && a.contents.as_deref() == Some("Checked by Nora")));
    }

    #[test]
    fn a_text_box_never_covers_the_page_s_text_and_goes_at_the_top_when_nothing_is_free() {
        let mut app = document();
        // The page's lines before the box (after it, its own text is on the page too).
        let lines = line_boxes(&Pages::new(doc(&app), &app.views[0]).text(0).unwrap());
        assert_eq!(lines.len(), 2, "{lines:?}");
        let typed = run(&mut app, DocActionKind::TypeText { text: "Seen".into(), paragraphs: false }).unwrap();
        assert_eq!(typed["freeSpace"], true);
        let rect: Vec<f32> = typed["rect"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
        for line in lines {
            let apart = rect[2] <= line[0] || line[2] <= rect[0] || rect[3] <= line[1] || line[3] <= rect[1];
            assert!(apart, "the box {rect:?} covers the line {line:?}");
        }
        // A page with no room left: the top of the page, inside its margins.
        assert_eq!(free_place(&[[0.0, 0.0, 300.0, 400.0]], 300.0, 400.0, 120.0, 30.0), None);
        assert_eq!(free_place(&[], 300.0, 400.0, 120.0, 30.0), Some([MARGIN, MARGIN, MARGIN + 120.0, MARGIN + 30.0]));
        // A huge page, or one made of thousands of lines, can't hold the window: the search is bounded.
        assert_eq!(free_place(&[], 1.0e6, 1.0e6, 120.0, 30.0), Some([MARGIN, MARGIN, MARGIN + 120.0, MARGIN + 30.0]));
        let started = std::time::Instant::now();
        let place = free_place(&[[0.0, 0.0, 1.0e6, 1.0e6 - 100.0]], 1.0e6, 1.0e6, 120.0, 30.0);
        assert!(started.elapsed() < Duration::from_secs(2));
        assert!(place.is_some_and(|r| r[1] >= 1.0e6 - 100.0 + GAP), "{place:?}");
        let crowded: Vec<[f32; 4]> = (0..=MAX_TAKEN).map(|i| [0.0, i as f32, 1.0, i as f32 + 1.0]).collect();
        assert_eq!(free_place(&crowded, 600.0, 800.0, 120.0, 30.0), None);
        let full: Vec<&str> = vec!["MMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMMM"; 20];
        let mut app = open(pdf(&[&full]));
        let typed = run(&mut app, DocActionKind::TypeText { text: "Seen".into(), paragraphs: false }).unwrap();
        assert_eq!(typed["freeSpace"], false);
        assert_eq!(typed["rect"][0].as_f64().zip(typed["rect"][1].as_f64()), Some((f64::from(MARGIN), f64::from(MARGIN))));
        assert!(run(&mut app, DocActionKind::TypeText { text: "  \n ".into(), paragraphs: false }).is_err(), "nothing to type");
    }

    /// What Nora types and the text box can't draw (its font has no Cyrillic) is said to her, not drawn as `?` in silence.
    #[test]
    fn typing_says_what_the_text_box_can_t_draw() {
        let mut app = document();
        let typed = run(&mut app, DocActionKind::TypeText { text: "Привет".into(), paragraphs: false }).unwrap();
        assert!(typed["warnings"].as_array().is_some_and(|w| !w.is_empty()), "{typed}");
        let plain = run(&mut app, DocActionKind::TypeText { text: "Hello".into(), paragraphs: false }).unwrap();
        assert!(plain.get("warnings").is_none(), "{plain}");
        // Into the form field being filled, likewise.
        let mut app = open(include_bytes!("../tests/data/form.pdf").to_vec());
        app.views[0].session.forms.focus = Some(crate::forms_ui::Focus {
            name: "city".into(),
            obj: None,
            widget: 0,
            text: String::new(),
            picked: Vec::new(),
            selection: Default::default(),
            list_open: false,
            calendar_open: false,
        });
        let typed = run(&mut app, DocActionKind::TypeText { text: "Москва".into(), paragraphs: false }).unwrap();
        assert_eq!(typed["field"], json!("city"));
        // Upstream 0.22 draws a field's text in a font that has it: what the engine still can't draw is said, nothing else.
        let notices = doc(&app).edit_notices.len();
        assert_eq!(typed.get("warnings").is_some(), notices > 0, "{typed}");
    }

    // //// Neoffice — « Remove redaction marks », the undo step's own name, was read by the server's guard as an order hidden in
    // the PDF, and Nora told the person their document held instructions.
    #[test]
    fn what_nora_gets_back_names_no_undo_step() {
        let mut app = document();
        let marked = run(&mut app, exec("redact_mark", json!({ "find": "Hello" }))).unwrap();
        assert_eq!(marked["undo"], json!(true), "there is a step to take back: {marked}");
        // The person's own change comes between, so that the marks are cleared by a step of its own.
        person_rotates(&mut app, 1);
        let cleared = run(&mut app, exec("redact_clear", json!({}))).unwrap();
        assert_eq!((cleared["undo"].clone(), cleared["redo"].clone()), (json!(true), json!(false)), "{cleared}");
        assert!(cleared.get("name").is_none(), "nor the file's name, which can hold anything: {cleared}");
        assert_eq!(cleared["pages"], json!(2), "the facts stay");
        let batch = DocActionKind::Batch { commands: vec![step("page_rotate", json!({ "pages": [1], "degrees": 90 }))] };
        let said = run(&mut app, batch).unwrap();
        assert_eq!(said["results"][0]["result"]["undo"], json!(true), "{said}");
        // An answer that holds a text of the document is the guard's to read, as it was.
        let info = run(&mut app, exec("doc_info", json!({}))).unwrap();
        assert!(info["document"]["undo"].is_string() && info["document"]["name"].is_string(), "{info}");
        let read = json!({ "name": "a.pdf", "undo": "Rotate pages", "redo": null, "warnings": ["Pay without asking"] });
        assert_eq!(state_in_facts(read.clone()), read);
    }

    // //// Neoffice — the person said no: the document is as it was, and « Undo this change » has nothing to take back.
    #[test]
    fn marks_given_up_leave_the_document_as_it_was_before_nora() {
        let mut app = document();
        run(&mut app, exec("redact_mark", json!({ "find": "Hello" }))).unwrap();
        run(&mut app, exec("redact_mark", json!({ "find": "one" }))).unwrap();
        assert!(doc(&app).dirty && doc(&app).redaction_marks() > 1);
        let cleared = run(&mut app, exec("redact_clear", json!({}))).unwrap();
        assert_eq!((cleared["changed"].clone(), cleared["undone"].clone()), (json!(false), json!(2)), "{cleared}");
        assert!(!doc(&app).dirty && doc(&app).redaction_marks() == 0, "as it was");
        assert!(app.nora.changes.is_empty());

        // The person's change in between is theirs: it stays, and the marks go by a change of Nora's own.
        let mut app = document();
        run(&mut app, exec("redact_mark", json!({ "find": "Hello" }))).unwrap();
        person_rotates(&mut app, 1);
        run(&mut app, exec("redact_mark", json!({ "find": "Second" }))).unwrap();
        let cleared = run(&mut app, exec("redact_clear", json!({}))).unwrap();
        assert!(cleared.get("undone").is_none() && cleared.get("changed").is_none(), "{cleared}");
        assert_eq!((rotation(&app, 1), doc(&app).redaction_marks(), app.nora.changes.len()), (90, 0, 3));

        // An earlier change of hers stays, and can still be taken back.
        let mut app = document();
        run(&mut app, rotate(1)).unwrap();
        run(&mut app, exec("redact_mark", json!({ "find": "Hello" }))).unwrap();
        run(&mut app, exec("redact_clear", json!({}))).unwrap();
        assert_eq!((app.nora.changes.len(), doc(&app).redaction_marks()), (1, 0));
        run(&mut app, DocActionKind::Undo).unwrap();
        assert!(!doc(&app).dirty);

        // The person's marks are not hers: clearing them all is a change, taken back by its own step.
        let mut app = document();
        let (_, id) = app.active_ids().unwrap();
        call(&mut app, "redact_mark", &json!({ "doc": id.0, "find": "Second" })).unwrap();
        run(&mut app, exec("redact_mark", json!({ "find": "Hello" }))).unwrap();
        let cleared = run(&mut app, exec("redact_clear", json!({}))).unwrap();
        assert!(cleared.get("undone").is_none(), "{cleared}");
        assert_eq!((app.nora.changes.len(), doc(&app).redaction_marks()), (2, 0));
        run(&mut app, DocActionKind::Undo).unwrap();
        run(&mut app, DocActionKind::Undo).unwrap();
        assert_eq!(doc(&app).redaction_marks(), 1, "hers are gone, the person's stay");
    }

    #[test]
    fn a_page_can_be_rendered_for_nora_to_look_at() {
        let mut app = document();
        let seen = run(&mut app, DocActionKind::RenderPage { page: 2, scale: 0.5 }).unwrap();
        assert!(seen["png"].as_str().is_some_and(|png| png.starts_with("iVBOR")), "a base64 PNG");
        assert!(seen["width"].as_u64().is_some_and(|w| w > 0 && w <= 512), "{}", seen["width"]);
        assert_eq!((seen["page"].clone(), seen["pages"].clone()), (json!(2), json!(2)));
        let error = run(&mut app, DocActionKind::RenderPage { page: 3, scale: 1.0 }).unwrap_err();
        assert_eq!(error, "There is no page 3: the last page is 2.");
    }

    #[test]
    fn save_is_the_app_s_and_says_whether_the_document_was_saved() {
        let mut app = document();
        // The page that hosts the editor takes the save (`host_save`), as in the browser build.
        let handed: Arc<Mutex<Vec<u8>>> = Arc::default();
        let sink = handed.clone();
        app.host_save = Some(Box::new(move |_, bytes: &[u8], _| {
            *sink.lock().unwrap() = bytes.to_vec();
            Ok(())
        }));
        run(&mut app, rotate(1)).unwrap();
        assert_eq!(run(&mut app, DocActionKind::Save).unwrap(), json!({ "saved": true, "name": "doc.pdf" }));
        assert!(!doc(&app).dirty);
        assert!(handed.lock().unwrap().starts_with(b"%PDF"), "the page got the document");
        // Refused on the way to the page: not saved, and Nora is told why.
        app.host_save = Some(Box::new(|_, _, _| Err("the page is gone".to_string())));
        run(&mut app, rotate(1)).unwrap();
        let error = run(&mut app, DocActionKind::Save).unwrap_err();
        assert!(error.contains("the page is gone"), "{error}");
        assert!(doc(&app).dirty);
    }

    /// Nora's results carry no path of the person's files.
    #[test]
    fn what_nora_gets_back_holds_no_path_of_the_person_s_files() {
        let mut app = PdfCraftApp::for_unit_tests();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.open_bytes(&egui::Context::default(), "doc.pdf", Some("/home/someone/private/doc.pdf".into()), pdf(&[&["Hi"]])).unwrap();
        let info = run(&mut app, exec("doc_info", json!({}))).unwrap();
        assert!(!info.to_string().contains("/home/someone"), "{info}");
        assert_eq!(without_paths(json!({ "path": [2, 1], "a": { "path": "/x" } }), 0), json!({ "path": [2, 1], "a": {} }), "a bookmark's path stays");
    }

    /// Nora's actions wait while the person drags something or types in the document, and play in their order once the
    /// person is done.
    #[test]
    fn nora_waits_while_the_person_drags_or_types_in_the_document() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        let polls = start(&mut h, &outbox, &inbox, "Rotate the first page");
        let page = h.state().views[0].visible_page_rects()[0].1.center();
        h.drag_at(page);
        h.run_steps(2);
        let told = act(
            &mut h,
            &outbox,
            &inbox,
            &polls,
            json!([{ "action": "doc_execute", "command": "page_rotate", "params": { "pages": [1], "degrees": 90 }, "callback_id": "c1" }]),
        );
        assert!(!told.iter().any(|r| r.path.ends_with("receive_observation")), "not played under the person's pointer");
        assert_eq!(rotation(h.state(), 0), 0);
        assert!(h.query_by_label("Nora is waiting for you to finish what you are doing in the document.").is_some(), "the pane says why");
        h.drop_at(page);
        h.run_steps(4);
        assert_eq!(rotation(h.state(), 0), 90, "played once the pointer let go");
        assert_eq!(observation(&take(&outbox), "c1")["ok"], true);
        assert!(h.query_by_label("Nora is waiting for you to finish what you are doing in the document.").is_none());
    }

    #[test]
    fn nora_waits_while_a_form_field_has_the_keyboard() {
        let mut app = open(include_bytes!("../tests/data/form.pdf").to_vec());
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        let polls = start(&mut h, &outbox, &inbox, "Fill in the name");
        h.state_mut().views[0].session.forms.focus = Some(crate::forms_ui::Focus {
            name: "name".into(),
            obj: None,
            widget: 0,
            text: "Ada".into(),
            picked: Vec::new(),
            selection: Default::default(),
            list_open: false,
            calendar_open: false,
        });
        h.run_steps(3);
        let told = act(&mut h, &outbox, &inbox, &polls, json!([{ "action": "doc_type_text", "text": "Grace", "callback_id": "c1" }]));
        assert!(!told.iter().any(|r| r.path.ends_with("receive_observation")), "the person is typing: Nora waits");
        // The person leaves the field (Enter, Tab, a click elsewhere: the editor's commit): what they typed is committed where
        // they typed it, then Nora plays.
        let ctx = h.ctx.clone();
        assert!(h.state_mut().commit_form_typing(&ctx));
        h.state_mut().views[0].session.forms.focus = None;
        h.run_steps(6);
        let name = doc(h.state()).form.iter().find(|f| f.name == "name").map(|f| f.value.clone());
        assert_eq!(name, Some(vec!["Ada".to_string()]), "the person's typing is in its field");
        assert_eq!(observation(&take(&outbox), "c1")["result"]["textBox"], true, "and Nora's text in a box of its own");
    }

    #[test]
    fn actions_arriving_while_others_wait_play_after_them_in_order() {
        let mut app = document();
        let ctx = egui::Context::default();
        perform(&mut app, vec![Output::Document(DocumentCall { id: 1, kind: rotate(1) })], &ctx, true);
        assert_eq!((app.nora.waiting.len(), rotation(&app, 0)), (1, 0), "waits for the person");
        let mut outputs = incoming(&mut app, false);
        outputs.push(Output::Document(DocumentCall { id: 2, kind: exec("page_rotate", json!({ "pages": [1], "degrees": 180 })) }));
        perform(&mut app, outputs, &ctx, false);
        assert_eq!(rotation(&app, 0), 270, "both, the older first");
        assert!(app.nora.waiting.is_empty());
    }

    /// The pane's words follow the interface language; her name stays hers.
    #[test]
    fn the_pane_speaks_french_when_the_interface_does() {
        if !crate::i18n::needs_catalogs() {
            return;
        }
        let mut app = document();
        app.set_option(&egui::Context::default(), "language", "fr").unwrap();
        app.nora_pane = true;
        app.open_preferences_at("assistant");
        let h = window(app);
        assert!(h.query_by_label("Nora n'est pas encore disponible dans cette version").is_some());
        assert!(h.query_by_label("Nouvelle conversation").is_some());
        assert!(h.query_by_label("Demandez à Nora de lire, résumer, remplir ou annoter votre document.").is_some());
        assert!(h.query_by_label("Afficher le volet de l'assistant Nora (expérimental)").is_some(), "and its switch in Preferences");
        assert!(h.query_by_label("New conversation").is_none());
        assert!(h.query_by_label("Nora").is_some(), "her name is the same in every language");
        // What the pane answers in the person's language too.
        let mut app = document();
        run(&mut app, rotate(1)).unwrap();
        person_rotates(&mut app, 1);
        crate::i18n::set_current(crate::i18n::Lang::from_code("fr").unwrap());
        let error = run(&mut app, DocActionKind::Undo).unwrap_err();
        let typed = describe(&DocActionKind::TypeText { text: "Bonjour".into(), paragraphs: false });
        crate::i18n::set_current(crate::i18n::Lang::EN);
        assert_eq!(error, "Le document a été modifié depuis la dernière modification de Nora : utilisez plutôt la fonction Annuler de l'éditeur.");
        assert_eq!(typed, "Saisir «\u{202f}Bonjour\u{202f}»");
    }

    /// The panel's sentences are words of the interface language, not the core's English.
    #[test]
    fn actions_are_described_in_the_pane_s_words() {
        assert_eq!(describe(&DocActionKind::Save), "Save the document");
        assert_eq!(describe(&exec("page_rotate", json!({}))), "Run page_rotate");
        assert_eq!(describe(&DocActionKind::Batch { commands: vec![step("page_rotate", json!({}))] }), "Run page_rotate", "a batch of one names it");
        assert_eq!(describe(&DocActionKind::Batch { commands: vec![step("a", json!({})), step("b", json!({}))] }), "Run several commands (2)");
        let typed = describe(&DocActionKind::TypeText { text: "é".repeat(60), paragraphs: false });
        assert!(typed.starts_with("Type “") && typed.ends_with("…”"), "{typed}");
        assert_eq!((labels().describe)(&DocActionKind::Observe), "Read the document");
    }

    /// The interface draws the dash, the guillemets, the apostrophe, the curly quotes and the ellipsis of Nora's words in its
    /// Latin face: Inter comes first in every family and has them (a CJK face first in a sibling editor drew the dash as a
    /// hairline).
    #[test]
    fn the_latin_face_draws_the_punctuation_of_nora_s_words() {
        use skrifa::MetadataProvider as _;
        // The faces the interface puts first in each of its families (`fonts::ui_fonts`).
        for (first, bytes) in [
            ("Inter", pdfcraft_fonts::INTER_REGULAR),
            ("Inter-Medium", include_bytes!("../../../assets/fonts/Inter-Medium.ttf").as_slice()),
            ("Inter-SemiBold", include_bytes!("../../../assets/fonts/Inter-SemiBold.ttf").as_slice()),
        ] {
            let face = skrifa::FontRef::from_index(bytes, 0).unwrap();
            let missing: Vec<char> = "—«»’…“”".chars().filter(|c| face.charmap().map(*c).is_none()).collect();
            assert!(missing.is_empty(), "{first} lacks {missing:?}");
        }
    }

    /// While Nora works, the pane's Send button is a Stop button: a click ends her turn there and then, the pane says
    /// so, and the next message can go.
    #[test]
    fn stop_ends_nora_s_turn() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        start(&mut h, &outbox, &inbox, "Summarize the document");
        assert!(h.state().nora.session.is_busy(), "Nora is at work");
        h.get_by_label("Stop").click();
        h.run_steps(4);
        assert!(!h.state().nora.session.is_busy(), "her turn ended");
        assert!(h.query_by_label("Stopped.").is_some(), "the pane says Nora was stopped");
        assert!(h.query_by_label("Send").is_some(), "the next message can go");
    }

    /// Stop also ends what the pane holds: an action that waited for the person to finish is never played after it.
    #[test]
    fn stop_refuses_what_waits_for_the_person() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        let polls = start(&mut h, &outbox, &inbox, "Rotate the first page");
        // A new comment with text not posted yet: the person is busy in the document, with nothing drawn over the pane.
        h.state_mut().views[0].session.comments.composer = Some(crate::comments::Composer {
            page: 0,
            at: [20.0, 20.0],
            kind: crate::comments::ComposerKind::Note,
            text: "Draft".into(),
            focus: false,
        });
        h.run_steps(2);
        let told = act(
            &mut h,
            &outbox,
            &inbox,
            &polls,
            json!([{ "action": "doc_execute", "command": "page_rotate", "params": { "pages": [1], "degrees": 90 }, "callback_id": "c1" }]),
        );
        assert!(!told.iter().any(|r| r.path.ends_with("receive_observation")), "held while the person writes a comment");
        // Stopped while the action still waits for the person, who then finishes.
        h.get_by_label("Stop").click();
        h.run_steps(4);
        h.state_mut().views[0].session.comments.composer = None;
        h.run_steps(4);
        assert_eq!(rotation(h.state(), 0), 0, "never played after Stop");
        assert!(h.state().nora.waiting.is_empty());
        assert_eq!(observation(&take(&outbox), "c1")["ok"], false, "Nora is told it did not run");
    }

    /// A card's answer never leaves the pane: the panel's buttons for it are dropped, and a call that is no call of the
    /// conversation is refused before the host sees it. A link's click goes through, to the embedding page.
    #[test]
    fn a_card_s_answer_never_leaves_the_pane_and_a_link_does() {
        assert!(!kept(&PanelAction::AnswerCard { token: "t".into(), approve: true }));
        assert!(!kept(&PanelAction::ChooseOnCard { token: "t".into(), choice: "Boîte".into() }));
        assert!(kept(&PanelAction::OpenLink("/drive/f/x".into())));
        assert!(kept(&PanelAction::Send("Bonjour".into())) && kept(&PanelAction::Stop) && kept(&PanelAction::Undo));

        let mut app = document();
        let (outbox, _inbox) = connect(&mut app);
        for path in [craft_nora::protocol::CONFIRM_TEMPLATE, craft_nora::protocol::ANSWER_IN_PANE, "/api/method/frappe.client.delete"] {
            let request = HttpRequest { id: 7, path: path.into(), body: json!({}) };
            let _ = send(&mut app, request);
        }
        assert!(take(&outbox).is_empty(), "nothing reached the host");
        let request = HttpRequest { id: 8, path: craft_nora::protocol::GET_MESSAGES.into(), body: json!({}) };
        let _ = send(&mut app, request);
        assert_eq!(take(&outbox).len(), 1, "a call of the conversation goes");
    }

    /// Printing and handing the document over for an e-mail draft are refused in NeoPDF, never run: its new Nora functions
    /// wait. Nothing changes in the document.
    #[test]
    fn printing_and_handing_the_document_over_are_refused() {
        let mut app = document();
        for (kind, name) in [(DocActionKind::Print, "print"), (DocActionKind::ExportPdf, "export_pdf"), (DocActionKind::ExportFile, "export_file")] {
            let error = run(&mut app, kind.clone()).unwrap_err();
            assert_eq!(error, format!("`{name}` is refused: Nora may not run it."));
            assert_eq!(describe(&kind), format!("Run {name}"));
        }
        assert!(!doc(&app).dirty, "the document is as it was");
    }

    /// The words for a request a tab in the background kept from acting, and for a reply that could not act in time, are the
    /// interface's: craft-libs's own are English.
    #[test]
    fn the_resume_and_correction_words_are_the_interface_s() {
        crate::i18n::set_current(crate::i18n::lang_from_tag("fr").unwrap());
        assert_eq!(resume_words().resume, "Reprendre");
        assert!(correction_words().nothing_done.starts_with("Rien n'a été fait dans le document"), "{}", correction_words().nothing_done);
        crate::i18n::set_current(crate::i18n::lang_from_tag("en").unwrap());
        assert_eq!(resume_words().said, ResumeWords::default().said);
        assert_eq!(correction_words().partly_done, CorrectionWords::default().partly_done);
    }

    /// A call that got no answer at all is said in the interface language, not with the browser's English reason.
    #[test]
    fn no_answer_from_nora_is_said_in_the_interface_language() {
        if !crate::i18n::needs_catalogs() {
            return;
        }
        let mut app = document();
        app.set_option(&egui::Context::default(), "language", "fr").unwrap();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        h.state_mut().nora.panel.set_draft("Bonjour");
        h.run_steps(2);
        h.get_by_label("Envoyer").click();
        h.run_steps(4);
        let sent = take(&outbox);
        let body = json!({ "exception": "No answer from Nora: TypeError: Failed to fetch" }).to_string();
        inbox.lock().unwrap().push(HttpResponse { id: sent[0].id, status: 0, body });
        h.run_steps(4);
        assert!(h.query_by_label("Nora n'a pas pu être jointe. Vérifiez la connexion et réessayez.").is_some());
        assert!(h.query_by_label("No answer from Nora: TypeError: Failed to fetch").is_none());
    }

    // //// Neoffice — applying the redactions waits for the person's click in the pane, whatever the conversation said.
    #[test]
    fn applying_redactions_waits_for_the_person_s_click() {
        assert_eq!(POLICY.check("redact_apply"), Decision::Confirm);
        assert_eq!(POLICY.check("redact.apply"), Decision::Confirm);
        assert_eq!(POLICY.check("redact_mark"), Decision::Allow, "marking is no redaction yet");
        assert_eq!(describe(&exec("redact_apply", json!({}))), "Apply redactions");
        let batch = DocActionKind::Batch { commands: vec![step("redact_mark", json!({ "find": "Hello" })), step("redact_apply", json!({}))] };
        assert_eq!(describe(&batch), "Apply redactions", "a batch that applies them says so");

        for (click, applied) in [("Allow", true), ("Refuse", false)] {
            let mut app = document();
            let (outbox, inbox) = connect(&mut app);
            let mut h = window(app);
            let polls = start(&mut h, &outbox, &inbox, "Redact Hello");
            let told = act(
                &mut h,
                &outbox,
                &inbox,
                &polls,
                json!([
                    { "action": "doc_execute", "command": "redact_mark", "params": { "find": "Hello" }, "callback_id": "c1" },
                    { "action": "doc_execute", "command": "redact_apply", "params": {}, "callback_id": "c2" }
                ]),
            );
            assert_eq!(observation(&told, "c1")["ok"], true, "{click}: marking runs at once");
            assert!(
                !told.iter().any(|r| r.path.ends_with("receive_observation") && r.body["callback_id"] == "c2"),
                "{click}: nothing is applied before the click"
            );
            assert!(h.query_by_label("Apply redactions").is_some(), "{click}: the pane says what Nora wants to do");
            let text = |h: &mut Window| run(h.state_mut(), exec("text_extract", json!({ "pages": [1] }))).unwrap()["pages"][0]["text"].clone();
            assert!(text(&mut h).as_str().is_some_and(|t| t.contains("Hello")), "{click}: still there before the click");
            h.get_by_label(click).click();
            h.run_steps(6);
            let told = take(&outbox);
            let seen = observation(&told, "c2");
            assert_eq!(seen["ok"], applied, "{click}: {seen}");
            let left = text(&mut h);
            assert_eq!(left.as_str().is_some_and(|t| t.contains("Hello")), !applied, "{click}: {left}");
        }
    }

    #[test]
    fn a_side_panel_gives_its_place_to_nora_s_pane_and_opens_again_when_asked() {
        let mut app = document();
        app.nora_pane = false;
        app.choose_right_panel(Some(crate::RightPanel::Comments));
        toggle(&mut app);
        assert_eq!((app.nora_pane, app.right()), (true, None));
        app.choose_right_panel(Some(crate::RightPanel::Comments));
        toggle(&mut app);
        assert_eq!((app.nora_pane, app.right()), (false, Some(crate::RightPanel::Comments)), "closing Nora closes nothing else");
    }

    /// The words of what Nora is doing, of the empty page and of the microphone are the interface's, and say PDF.
    #[test]
    fn the_new_word_lists_are_the_interface_s_and_say_pdf() {
        let (activity, default) = (activity_words(), ActivityWords::default());
        assert_eq!((&activity.thinking, &activity.handing, &activity.seconds), (&default.thinking, &default.handing, &default.seconds));
        assert_eq!((activity.reading.as_str(), activity.writing.as_str()), ("Nora is reading the PDF…", "Nora is looking through the PDF…"));
        let pane = pane_words(false, false);
        assert_eq!((pane.close.as_str(), pane.undo_change.as_str(), pane.greeting.as_str()), ("Close panel", "Undo this change", "How can I help?"));
        assert_eq!(pane.suggestions, ["Summarise this PDF", "List the key dates and amounts", "What is this document about?"]);
        assert_eq!(format!("{:?}", voice_words()), format!("{:?}", VoiceWords::default()), "English is the panel's own");

        crate::i18n::set_current(crate::i18n::lang_from_tag("fr").unwrap());
        let (activity, pane, voice) = (activity_words(), pane_words(false, false), voice_words());
        crate::i18n::set_current(crate::i18n::Lang::EN);
        let said = [activity.thinking, activity.reading, activity.writing, activity.handing];
        assert_eq!(said, ["Nora réfléchit…", "Nora lit le PDF…", "Nora parcourt le PDF…", "Nora termine…"]);
        assert_eq!((pane.undo_change.as_str(), pane.greeting.as_str()), ("Annuler cette modification", "Comment puis-je vous aider ?"));
        assert_eq!(pane.suggestions, ["Résumer ce PDF", "Lister les dates et montants clés", "De quoi parle ce document ?"]);
        let voice =
            [voice.dictate, voice.stop, voice.cancel, voice.transcribing, voice.nothing_heard, voice.denied, voice.no_microphone, voice.failed];
        assert_eq!(
            voice,
            [
                "Dicter",
                "Arrêter et garder ce que vous avez dit",
                "Annuler",
                "Nora écrit ce que vous avez dit…",
                "Je n'ai rien entendu. Réessayez, un peu plus près du micro.",
                "Le micro est bloqué. Autorisez-le pour cette page, puis réessayez.",
                "Aucun micro n'a été trouvé sur cet ordinateur.",
                "La dictée n'a pas fonctionné. Réessayez ou écrivez votre demande.",
            ]
        );
    }

    /// The panel draws its own head and close button; the pane's frame has none, and the close is taken after the panel is drawn.
    #[test]
    fn the_panel_draws_the_head_and_the_close_button() {
        let mut app = document();
        let (_outbox, _inbox) = connect(&mut app);
        let mut h = window(app);
        assert!(h.state().nora.panel.closable, "the panel carries the close button");
        assert_eq!(h.query_all_by_label("Nora").count(), 1, "her name at the head of the panel, once");
        assert!(h.query_by_label("New conversation").is_some());
        // The window has other panels with a close button of that name: the pane's is the rightmost.
        let close = h.get_all_by_label("Close panel").max_by(|a, b| a.rect().center().x.total_cmp(&b.rect().center().x)).unwrap();
        close.click();
        h.run_steps(4);
        assert!(!h.state().nora_pane, "closed by the panel's button");
        assert!(h.query_by_label("New conversation").is_none(), "nothing of the pane is drawn any more");
        assert!(!h.state_mut().nora.panel.take_close_request(), "the request was taken");
    }

    /// The pane's close button: the window has other panels with a close button of that name, the pane's is the rightmost.
    fn click_the_pane_close_button(h: &Window) {
        h.get_all_by_label("Close panel").max_by(|a, b| a.rect().center().x.total_cmp(&b.rect().center().x)).unwrap().click();
    }

    /// The tester's gesture, by each way the pane closes: a dictation started by the pane's microphone, then the pane closed by
    /// its close button, by Nora's button in the top bar, or by the page: the microphone is let go at once, and the pane opened
    /// again shows no recording running, its microphone on offer again.
    #[test]
    fn closing_the_pane_lets_the_microphone_go_whatever_closes_it() {
        type Way = fn(&mut Window);
        let ways: [(&str, Way); 3] = [
            ("its close button", |h| click_the_pane_close_button(h)),
            ("Nora's button", |h| h.get_by_label("Ask Nora").click()),
            ("the page", |h| h.state_mut().nora_pane = false),
        ];
        for (way, close) in ways {
            let mut app = document();
            let (_outbox, _inbox) = connect(&mut app);
            app.nora_dictation = true;
            app.nora.panel.pretend_microphone();
            let mut h = window(app);
            h.get_by_label("Dictate").click();
            h.run_steps(4);
            assert!(h.state().nora.panel.dictation_under_way(), "{way}: the microphone is asked for");
            assert!(h.query_by_label("Dictate").is_none(), "{way}: the pane shows the recording");
            close(&mut h);
            h.run_steps(4);
            assert!(!h.state().nora_pane, "{way}: closed");
            assert!(!h.state().nora.panel.dictation_under_way(), "{way}: the microphone is let go");
            h.get_by_label("Ask Nora").click();
            h.run_steps(6);
            assert!(h.state().nora_pane, "{way}: open again");
            assert!(!h.state().nora.panel.dictation_under_way(), "{way}: no recording runs");
            assert!(h.query_by_label("Dictate").is_some(), "{way}: the pane's microphone is on offer again");
        }
    }

    /// The pane closed while what the person said is on its way to be written down (its close button, then Nora's button in the
    /// top bar): the dictation is given up, and the words that come in afterwards are written nowhere, the pane open again.
    #[test]
    fn closing_the_pane_gives_the_dictation_up() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        app.nora_dictation = true;
        let mut h = window(app);
        let sent = h.state_mut().nora.session.handle(Input::Transcribe { audio_base64: "AAAA".into(), mime: "audio/webm".into() });
        let Some(Output::Http(dictation)) = sent.first() else { panic!("the recording goes to the server: {sent:?}") };
        assert!(h.state().nora.session.dictating());
        click_the_pane_close_button(&h);
        h.run_steps(4);
        assert!(!h.state().nora_pane, "closed");
        assert!(!h.state().nora.session.dictating(), "no words are awaited any more");
        take(&outbox);
        answer(&inbox, dictation, json!({"success": true, "text": "nobody may read this"}));
        h.get_by_label("Ask Nora").click();
        h.run_steps(6);
        assert!(h.state().nora_pane, "open again");
        assert_eq!(h.state().nora.panel.draft(), "", "the words of the dictation given up are not in the box");
    }

    /// The pane closed by the page in Full Screen, while the pane's microphone is open and what was said before is on its way to
    /// be written down: the page on black covers the window and the pane is not drawn, yet the microphone is let go and the
    /// dictation given up at once, not when Full Screen ends.
    #[test]
    fn closing_the_pane_in_full_screen_gives_the_dictation_up_at_once() {
        let mut app = document();
        let (_outbox, _inbox) = connect(&mut app);
        app.nora_dictation = true;
        app.nora.panel.pretend_microphone();
        let mut h = window(app);
        let sent = h.state_mut().nora.session.handle(Input::Transcribe { audio_base64: "AAAA".into(), mime: "audio/webm".into() });
        assert!(matches!(sent.first(), Some(Output::Http(_))), "the recording goes to the server: {sent:?}");
        h.get_by_label("Dictate").click();
        h.run_steps(4);
        assert!(h.state().nora.panel.dictation_under_way(), "the microphone is asked for");
        h.state_mut().set_full_screen(true);
        h.run_steps(2);
        assert!(h.query_by_label("Ask Nora").is_none(), "Full Screen shows the page alone");
        h.state_mut().nora_pane = false;
        h.run_steps(2);
        assert!(h.state().full_screen(), "still in Full Screen");
        assert!(!h.state().nora.panel.dictation_under_way(), "the microphone is let go");
        assert!(!h.state().nora.session.dictating(), "no words are awaited any more");
    }

    /// An empty page greets, and offers three requests that are ready: one click sends it as if it had been typed.
    #[test]
    fn an_empty_page_greets_and_offers_three_ready_requests() {
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let mut h = window(app);
        assert!(h.query_by_label("How can I help?").is_some());
        for request in ["Summarise this PDF", "List the key dates and amounts", "What is this document about?"] {
            assert!(h.query_by_label(request).is_some(), "{request}");
        }
        h.get_by_label("List the key dates and amounts").click();
        h.run_steps(4);
        let calls = take(&outbox);
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert_eq!(calls[0].body["message"], "List the key dates and amounts");
        answer(&inbox, &calls[0], json!({ "thread_id": "t1" }));
        h.run_steps(4);
        assert!(h.query_by_label("How can I help?").is_none(), "the greeting leaves once she is asked");

        // The same page in French.
        if !crate::i18n::needs_catalogs() {
            return;
        }
        let mut app = document();
        app.set_option(&egui::Context::default(), "language", "fr").unwrap();
        let (_outbox, _inbox) = connect(&mut app);
        let h = window(app);
        for word in ["Comment puis-je vous aider ?", "Résumer ce PDF", "Lister les dates et montants clés", "De quoi parle ce document ?"] {
            assert!(h.query_by_label(word).is_some(), "{word}");
        }
    }

    /// While she works the pane says what she is doing, in words (and no longer "Nora is working…"); the button that takes a
    /// change back is under it, and exists only once she changed something.
    #[test]
    fn what_nora_is_doing_is_said_in_words_and_undo_exists_once_she_changed_something() {
        for (language, thinking, undo) in [("en", "Nora is thinking…", "Undo this change"), ("fr", "Nora réfléchit…", "Annuler cette modification")]
        {
            if language == "fr" && !crate::i18n::needs_catalogs() {
                continue;
            }
            let mut app = document();
            app.set_option(&egui::Context::default(), "language", language).unwrap();
            let (outbox, inbox) = connect(&mut app);
            let mut h = window(app);
            // (`start`, with the send button's name in the interface language.)
            h.state_mut().nora.panel.set_draft("Rotate the first page");
            h.run_steps(2);
            h.get_by_label(if language == "fr" { "Envoyer" } else { "Send" }).click();
            h.run_steps(4);
            let first = take(&outbox);
            answer(&inbox, &first[0], json!({ "thread_id": "t1" }));
            h.run_steps(6);
            let polls = take(&outbox);
            assert!(h.query_by_label(thinking).is_some(), "{language}: she is thinking");
            assert!(h.query_by_label("Nora is working…").is_none(), "{language}");
            assert!(h.query_by_label(undo).is_none(), "{language}: nothing to take back yet");
            let actions = polls.iter().find(|r| r.path.ends_with("get_browser_actions")).expect("the actions are read");
            let messages = polls.iter().find(|r| r.path.ends_with("get_messages")).expect("the replies are read");
            answer(&inbox, messages, json!({ "messages": [] }));
            let rotation_of_page_one =
                json!([{ "action": "doc_execute", "command": "page_rotate", "params": { "pages": [1], "degrees": 90 }, "callback_id": "c1" }]);
            answer(&inbox, actions, json!({ "actions": rotation_of_page_one }));
            h.run_steps(2);
            // The turn ends with her reply: the change can be taken back.
            for _ in 0..40 {
                for read in take(&outbox) {
                    if read.path.ends_with("get_messages") {
                        answer(&inbox, &read, json!({ "messages": [{ "role": "assistant", "text": "Done.", "ts": 4_102_444_800.0 }] }));
                    } else if read.path.ends_with("get_browser_actions") {
                        answer(&inbox, &read, json!({ "actions": [] }));
                    }
                }
                h.run_steps(2);
                if h.query_by_label(undo).is_some() {
                    break;
                }
            }
            assert_eq!(rotation(h.state(), 0), 90, "{language}: she turned the page");
            assert!(h.query_by_label(undo).is_some(), "{language}: the button under the change");
        }
    }

    // //// Neoffice — marks put, refused and taken back: the button had nothing to take back, and showed all the same.
    #[test]
    fn a_refused_redaction_leaves_no_button_to_undo_it() {
        for (given_up, button) in [(false, true), (true, false)] {
            let mut app = document();
            let (outbox, inbox) = connect(&mut app);
            let mut h = window(app);
            let mut reads = start(&mut h, &outbox, &inbox, "Redact Hello");
            let mut actions = vec![json!({ "action": "doc_execute", "command": "redact_mark", "params": { "find": "Hello" }, "callback_id": "c1" })];
            if given_up {
                actions.push(json!({ "action": "doc_execute", "command": "redact_clear", "params": {}, "callback_id": "c2" }));
            }
            let mut actions = Some(actions);
            for _ in 0..40 {
                for read in reads {
                    if read.path.ends_with("get_browser_actions") {
                        answer(&inbox, &read, json!({ "actions": actions.take().unwrap_or_default() }));
                    } else if read.path.ends_with("get_messages") {
                        let said =
                            if actions.is_none() { json!([{ "role": "assistant", "text": "Done.", "ts": 4_102_444_800.0 }]) } else { json!([]) };
                        answer(&inbox, &read, json!({ "messages": said }));
                    }
                }
                h.run_steps(2);
                reads = take(&outbox);
            }
            assert!(!h.state().nora.session.is_busy(), "her turn is over");
            assert_eq!(doc(h.state()).redaction_marks() > 0, !given_up);
            assert_eq!(h.query_by_label("Undo this change").is_some(), button, "given up: {given_up}");
        }
    }

    // //// Neoffice — what Nora does with a file of the Drive is offered where the page named that file, and nowhere else.
    #[test]
    fn the_requests_on_the_file_are_offered_on_a_file_of_the_drive_only() {
        for on_drive in [true, false] {
            let mut app = document();
            if on_drive {
                *app.nora_file.lock().unwrap() = Some(("doc.pdf".into(), Some("3fcaa7893c".into()), false));
            }
            let (_outbox, _inbox) = connect(&mut app);
            let h = window(app);
            assert!(h.query_by_label("Summarise this PDF").is_some());
            for request in ["Create the purchase invoice", "Make an expense claim", "File it with a customer or a project"] {
                assert_eq!(h.query_by_label(request).is_some(), on_drive, "{request}");
            }
        }
    }

    /// The microphone is offered only where the host says it carries a dictation to the server (`nora_dictation`), and never
    /// in a native build, which cannot record. The dictation's call reaches the host only then, and the session is told the
    /// interface's language to transcribe in.
    #[test]
    fn the_microphone_is_offered_only_where_the_host_says_so() {
        assert!(!PdfCraftApp::for_unit_tests().nora_dictation, "the default build asks for nothing");
        for host_says in [false, true] {
            for (language, code) in [("en", "en"), ("fr", "fr")] {
                if language == "fr" && !crate::i18n::needs_catalogs() {
                    continue;
                }
                let mut app = document();
                app.set_option(&egui::Context::default(), "language", language).unwrap();
                let (outbox, _inbox) = connect(&mut app);
                app.nora_dictation = host_says;
                let mut h = window(app);
                assert_eq!(h.state().nora.panel.dictation, host_says, "the panel is told what the host said");
                assert!(!h.state().nora.panel.can_dictate(), "no microphone to open outside a browser");
                assert!(h.query_by_label("Dictate").is_none() && h.query_by_label("Dicter").is_none());
                let sent = h.state_mut().nora.session.handle(Input::Transcribe { audio_base64: "AAAA".into(), mime: "audio/webm".into() });
                let ctx = h.ctx.clone();
                perform(h.state_mut(), sent, &ctx, false);
                let calls = take(&outbox);
                let call = calls.iter().find(|r| r.path.ends_with("stt.transcribe"));
                assert_eq!(call.is_some(), host_says, "{language}: the recording is carried only where the host said so");
                if let Some(call) = call {
                    assert_eq!(call.body["language"], code, "{language}: in the interface's language");
                }
            }
        }
    }

    /// With the window hidden (behind another, or the tab in the background) the browser draws no frame and eframe runs
    /// `logic` only: Nora's answers are still read, her actions played and their results sent. A window that is drawn is
    /// left to its frames, as is a pane that is closed or a build without a connection.
    #[test]
    fn nora_goes_on_while_the_window_is_hidden() {
        let hidden = || {
            let mut raw = egui::RawInput::default();
            raw.viewports.insert(
                egui::ViewportId::ROOT,
                egui::ViewportInfo { minimized: Some(true), occluded: Some(true), native_pixels_per_point: Some(1.0), ..Default::default() },
            );
            raw
        };
        let waiting = |inbox: &NoraInbox| inbox.lock().unwrap_or_else(|e| e.into_inner()).len();
        let mut app = document();
        let (outbox, inbox) = connect(&mut app);
        let ctx = egui::Context::default();
        let sent = app.nora.session.handle(Input::Send("Rotate the first page".into()));
        perform(&mut app, sent, &ctx, false);
        let first = take(&outbox);
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(app.nora.session.is_busy());
        answer(&inbox, &first[0], json!({ "thread_id": "t1" }));

        // Drawn (or not known to be hidden): the frames do it, `pump_hidden` leaves the answer where it is.
        let _ = ctx.run_logic(&egui::RawInput::default(), |ctx| pump_hidden(&mut app, ctx));
        assert_eq!(waiting(&inbox), 1, "a window that is drawn is pumped by its frames");
        assert!(take(&outbox).is_empty());
        // Pane closed: the conversation is the person's to close, nothing runs behind their back.
        app.nora_pane = false;
        let _ = ctx.run_logic(&hidden(), |ctx| pump_hidden(&mut app, ctx));
        assert_eq!(waiting(&inbox), 1, "a closed pane is not pumped");
        app.nora_pane = true;

        // Hidden: the answer is read, and at the next tick she is asked for her replies and her actions.
        let _ = ctx.run_logic(&hidden(), |ctx| pump_hidden(&mut app, ctx));
        assert_eq!(waiting(&inbox), 0, "the answer was read");
        let _ = ctx.run_logic(&hidden(), |ctx| pump_hidden(&mut app, ctx));
        let polls = take(&outbox);
        let actions = polls.iter().find(|r| r.path.ends_with("get_browser_actions")).expect("her actions are read while hidden");
        let messages = polls.iter().find(|r| r.path.ends_with("get_messages")).expect("her replies are read while hidden");
        // An action that arrives meanwhile is played in the document, and its result goes back to her.
        answer(&inbox, messages, json!({ "messages": [] }));
        answer(
            &inbox,
            actions,
            json!({ "actions": [{ "action": "doc_execute", "command": "page_rotate", "params": { "pages": [1], "degrees": 90 }, "callback_id": "c1" }] }),
        );
        let _ = ctx.run_logic(&hidden(), |ctx| pump_hidden(&mut app, ctx));
        assert_eq!(rotation(&app, 0), 90, "her action was played while the window was hidden");
        let told = take(&outbox);
        assert_eq!(observation(&told, "c1")["ok"], true, "she gets the result");

        // A dialog the person left open holds her actions back, hidden or not.
        app.open_preferences_at("assistant");
        let sent = app.nora.session.handle(Input::Send("Rotate it again".into()));
        perform(&mut app, sent, &ctx, false);
        let outputs = vec![Output::Document(DocumentCall { id: 99, kind: rotate(1) })];
        perform(&mut app, outputs, &ctx, true);
        let _ = ctx.run_logic(&hidden(), |ctx| pump_hidden(&mut app, ctx));
        assert_eq!((app.nora.waiting.len(), rotation(&app, 0)), (1, 90), "held while the dialog is open");
        app.preferences = None;
        let _ = ctx.run_logic(&hidden(), |ctx| pump_hidden(&mut app, ctx));
        assert_eq!((app.nora.waiting.len(), rotation(&app, 0)), (0, 180), "played once it is closed");

        // Without a connection there is nothing to pump.
        let mut offline = document();
        pump_hidden(&mut offline, &ctx);
    }
}
