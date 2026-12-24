// //// Neoffice — added file (no upstream equivalent): a page that frames the editor (`?host=parent`, our bridge).
//! A hosting page (the Drive of a Neoffice instance, Neodesk's window) gives the editor one document, takes what it saves
//! and answers each save (`pdfcraft:saved`). These are the guarantees the fork keeps on upstream's interface:
//!
//! - the page's document stays the only one: nothing opens, creates or closes another document or opens another window
//!   of one (Home, the tab strip and its menu, the menus, the palette, the tools, a dropped file, a portfolio, the
//!   commands that make a document from the page's one);
//! - a save goes to the page (`host_save`), never to the browser's save picker, and a save the page refused never shows as
//!   stored: the document is unsaved again (`pdfcraft:dirty`) and a notice says why;
//! - no control channel (`window.pdfcraft`) for a hosting page;
//! - upstream's community links and update check are hidden where the page hides them (`hide_community`);
//! - the account button shows the person the page names.
//!
//! Everywhere else upstream's behaviour is unchanged, which each test checks beside the hosted case.

use std::sync::{Arc, Mutex};

use craft::automation::ControlRequest;
use craft::host::{InlineJobs, ManualJobs, Wake};
use craft::platform::clipboard::Clipboard;
use craft::platform::open::{FileIntake, IntakeSender};
use craft::platform::watch::FileWatch;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use pdfcraft_engine::Edit;
use pdfcraft_ui_egui::{AppServices, PdfCraftApp, SaveTarget};

use crate::support;

/// An `n`-page document with a proper xref table.
fn fixture(n: usize) -> Vec<u8> {
    let mut objs: Vec<String> = vec!["<< /Type /Catalog /Pages 2 0 R >>".into()];
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 4 + 2 * i)).collect();
    objs.push(format!("<< /Type /Pages /Kids [{}] /Count {n} /MediaBox [0 0 200 300] >>", kids.join(" ")));
    objs.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".into());
    for i in 0..n {
        objs.push(format!("<< /Type /Page /Parent 2 0 R /Contents {} 0 R /Resources << /Font << /F1 3 0 R >> >> >>", 5 + 2 * i));
        let body = format!("BT /F1 24 Tf 20 150 Td (Page {}) Tj ET", i + 1);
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

/// A one-page portfolio of `files` (name, bytes), with `catalog` (its `/Collection`) in its catalog.
fn portfolio(catalog: &str, files: &[(&str, &[u8])]) -> Vec<u8> {
    let names: String = files.iter().enumerate().map(|(i, (name, _))| format!("({name}) {} 0 R ", 5 + 2 * i)).collect();
    let mut objs: Vec<Vec<u8>> = vec![
        format!("<< /Type /Catalog /Pages 2 0 R {catalog} /Names << /EmbeddedFiles << /Names [{names}] >> >> >>").into_bytes(),
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] /Resources << >> >>".to_vec(),
    ];
    for (i, (name, data)) in files.iter().enumerate() {
        objs.push([format!("<< /Type /EmbeddedFile /Length {} >>\nstream\n", data.len()).as_bytes(), data, b"\nendstream"].concat());
        objs.push(format!("<< /Type /Filespec /F ({name}) /UF ({name}) /EF << /F {} 0 R >> >>", 4 + 2 * i).into_bytes());
    }
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, o) in objs.iter().enumerate() {
        offsets.push(out.len());
        out.extend_from_slice(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(o);
        out.extend_from_slice(b"\nendobj\n");
    }
    let xref = out.len();
    out.extend_from_slice(format!("xref\n0 {}\n0000000000 65535 f \n", objs.len() + 1).as_bytes());
    for o in offsets {
        out.extend_from_slice(format!("{o:010} 00000 n \n").as_bytes());
    }
    out.extend_from_slice(format!("trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n", objs.len() + 1).as_bytes());
    out
}

/// An English app whose jobs run where they are queued, with the file intake's other end (what a page's
/// `pdfcraft:open` feeds).
fn app_with_intake() -> (PdfCraftApp, IntakeSender) {
    let (intake, sender) = FileIntake::new(Wake::none());
    let services = AppServices::new(
        Wake::none(),
        Clipboard::new(support::RecordingClipboard::default()),
        None,
        None,
        intake,
        FileWatch::new(Wake::none()).inline(),
    );
    let host = Arc::new(
        craft::host::Host::builder(craft::host::AppInfo { id: "pdfcraft", name: "PdfCraft", version: "0" }).jobs(Arc::new(InlineJobs)).build(),
    );
    let mut app = PdfCraftApp::with_host(host, services);
    app.set_option(&egui::Context::default(), "language", "en").unwrap();
    (app, sender)
}

/// A window over `app`, after `setup`.
fn window(app: PdfCraftApp, setup: impl FnOnce(&egui::Context, &mut PdfCraftApp) + 'static) -> Harness<'static, PdfCraftApp> {
    let mut h = Harness::builder().with_size(egui::vec2(1400.0, 900.0)).build_eframe(move |cc| {
        support::install_runtime(&cc.egui_ctx);
        let mut app = app;
        setup(&cc.egui_ctx, &mut app);
        app
    });
    h.run_steps(4);
    h
}

/// A window whose page opens the documents (`hosted`) or not.
fn harness(hosted: bool) -> Harness<'static, PdfCraftApp> {
    let (app, _) = app_with_intake();
    window(app, move |_, app| {
        app.host_owns_documents = hosted;
        app.hide_community = hosted;
    })
}

/// The same, with a one-page document open, as the page's `pdfcraft:open` brings it.
fn with_a_document(hosted: bool) -> Harness<'static, PdfCraftApp> {
    let (app, _) = app_with_intake();
    let mut h = window(app, move |ctx, app| {
        app.host_owns_documents = hosted;
        app.hide_community = hosted;
        app.open_bytes(ctx, "page.pdf", None, fixture(1)).unwrap();
    });
    h.run_steps(4);
    h
}

fn said(h: &Harness<'static, PdfCraftApp>) -> String {
    support::shown_notice(h).unwrap_or_default()
}

fn run(h: &mut Harness<'static, PdfCraftApp>, id: &str) -> bool {
    let ctx = h.ctx.clone();
    h.state_mut().execute(&ctx, id)
}

#[test]
fn the_home_page_offers_no_open_and_no_recent_files_to_a_host_that_opens_the_documents() {
    let shown = harness(false);
    assert!(shown.query_all_by_label("Open file").count() > 0, "the Open file tile elsewhere");

    let hosted = harness(true);
    hosted.get_by_label_contains("Welcome to");
    assert!(hosted.query_all_by_label("Open file").next().is_none(), "the Open file tile");
    assert!(hosted.query_all_by_label_contains("Join the ArtCraft community").next().is_none(), "the community card");
    // The tools are where they were.
    assert!(hosted.query_all_by_label_contains("Organize").count() > 0, "the recommended tools");
}

#[test]
fn opening_a_file_is_refused_when_the_host_opens_the_documents() {
    let mut hosted = harness(true);
    let before = hosted.state().views.len();
    assert!(!run(&mut hosted, "file.open"), "file.open ran");
    hosted.state_mut().open_dialog();
    hosted.state_mut().open_recent("/tmp/another.pdf");
    hosted.run_steps(2);
    assert_eq!(hosted.state().views.len(), before, "no document came in");
    assert!(said(&hosted).contains("hosts the editor"), "the person is told: {:?}", said(&hosted));
}

/// A file dropped on the window, as the windowing layer hands it over: a file on disk.
#[derive(Debug)]
struct Dropped(std::path::PathBuf);

impl egui::DroppedFile for Dropped {
    fn path(&self) -> &std::path::Path {
        &self.0
    }
    fn bytes(&self) -> Result<Vec<u8>, String> {
        std::fs::read(&self.0).map_err(|e| e.to_string())
    }
}

#[test]
fn a_file_dropped_on_the_editor_never_opens_beside_the_page_s_document() {
    let dir = std::env::temp_dir().join(format!("neoffice-drop-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("other.pdf");
    std::fs::write(&file, fixture(2)).unwrap();
    for hosted in [false, true] {
        let mut h = with_a_document(hosted);
        // Held over the window for a frame, then dropped, as a platform does.
        h.input_mut().hovered_files = vec![egui::HoveredFile { path: Some(file.clone()), mime: String::new() }];
        h.step();
        h.input_mut().hovered_files.clear();
        h.input_mut().dropped_files.push(Arc::new(Dropped(file.clone())));
        if hosted {
            h.run_steps(10);
            assert_eq!(h.state().views.len(), 1, "the dropped file opened beside the page's document");
        } else {
            assert!(support::step_until(&mut h, |h| h.state().views.len() > 1), "elsewhere the dropped file opens in a tab");
        }
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn the_tab_strip_and_the_tools_list_offer_no_other_document_to_a_host_that_opens_the_documents() {
    let shown = with_a_document(false);
    assert!(shown.query_all_by_label("Create a PDF").count() > 0, "the Create a PDF tool");
    assert!(shown.query_all_by_label("Combine files").count() > 0, "the Combine files tool");
    let open_buttons = |h: &Harness<'static, PdfCraftApp>| h.query_all_by_label("Open…").count() + h.query_all_by_label("Open").count();
    assert!(open_buttons(&shown) > 0, "the strip's Open button elsewhere");

    let hosted = with_a_document(true);
    hosted.get_by_label_contains("page.pdf");
    assert_eq!(open_buttons(&hosted), 0, "the strip's Open button");
    assert!(hosted.query_all_by_label("Create a PDF").next().is_none(), "the Create a PDF tool");
    assert!(hosted.query_all_by_label("Combine files").next().is_none(), "the Combine files tool");
    // The tools that work on the document are where they were.
    assert!(hosted.query_all_by_label("Organize pages").count() > 0, "the tools of the document");
}

/// A tool that needs a document, chosen with Home in front (the page's document behind it), asks for a file elsewhere and
/// runs on it; a page that opens the documents gets no file picker and no other document.
#[test]
fn a_tool_chosen_on_home_asks_for_no_other_file_when_the_host_opens_the_documents() {
    let mut hosted = with_a_document(true);
    hosted.state_mut().active = None;
    hosted.run_steps(2);
    let ctx = hosted.ctx.clone();
    hosted.state_mut().run_command(&ctx, "page.rotate");
    hosted.run_steps(3);
    assert_eq!(hosted.state().views.len(), 1, "no other document came in");
    assert!(said(&hosted).contains("hosts the editor"), "the person is told: {:?}", said(&hosted));
}

#[test]
fn creating_a_document_is_refused_when_the_host_opens_the_documents() {
    let mut shown = with_a_document(false);
    let before = shown.state().views.len();
    run(&mut shown, "create.blank");
    shown.run_steps(2);
    assert_eq!(shown.state().views.len(), before + 1, "elsewhere a blank PDF opens in a tab of its own");

    let mut hosted = with_a_document(true);
    let before = hosted.state().views.len();
    for id in ["create.blank", "create.file", "create.images", "create.clipboard", "create.multiple", "create.multiple_separate", "page.combine"] {
        assert!(!run(&mut hosted, id), "{id} ran");
    }
    // The control channel's way to a tool, too.
    let ctx = hosted.ctx.clone();
    hosted.state_mut().set_option(&ctx, "tool", "create").unwrap();
    hosted.run_steps(3);
    assert!(hosted.query_all_by_label("Multiple files").next().is_none(), "the Create a PDF tool opened");
    assert_eq!(hosted.state().views.len(), before, "no other document came in");
    assert!(!hosted.state().combine_showing(), "no Combine tab");
    assert!(said(&hosted).contains("hosts the editor"), "the person is told: {:?}", said(&hosted));
}

#[test]
fn the_document_of_the_host_stays_in_its_tab() {
    let mut shown = with_a_document(false);
    let ctx = shown.ctx.clone();
    shown.state_mut().request_close_tab(&ctx, 0);
    shown.run_steps(2);
    assert_eq!(shown.state().views.len(), 0, "elsewhere a tab closes");

    let mut hosted = with_a_document(true);
    assert!(!run(&mut hosted, "file.close"), "file.close ran");
    assert!(!run(&mut hosted, "file.close_all"), "file.close_all ran");
    let ctx = hosted.ctx.clone();
    hosted.state_mut().request_close_tab(&ctx, 0);
    hosted.state_mut().close_other_tabs(&ctx, 0);
    hosted.state_mut().close_tabs_to_right(&ctx, 0);
    hosted.run_steps(2);
    assert_eq!(hosted.state().views.len(), 1, "the page's document is still open");
    assert!(said(&hosted).contains("closed from the page"), "the person is told: {:?}", said(&hosted));
}

/// What the editor makes from the page's document opens in a tab of its own elsewhere: a comment summary, a saved
/// revision, a signed version, the pages extracted into one document. A page that opens the documents gets none of them,
/// and Delete pages after extracting takes nothing from the page's document.
#[test]
fn a_document_made_from_the_page_s_one_is_refused_when_the_host_opens_the_documents() {
    let mut shown = with_a_document(false);
    shown.state_mut().summarize_comments();
    shown.run_steps(2);
    assert_eq!(shown.state().views.len(), 2, "elsewhere the comment summary opens in a tab of its own");

    let mut hosted = with_a_document(true);
    let ctx = hosted.ctx.clone();
    let len = fixture(1).len();
    hosted.state_mut().summarize_comments();
    hosted.state_mut().open_revision(1);
    hosted.state_mut().view_signed_version(len, 1);
    hosted.state_mut().extract_selection(&ctx, pdfcraft_ui_egui::ExtractOptions { delete: true, ..Default::default() });
    hosted.run_steps(2);
    assert_eq!(hosted.state().views.len(), 1, "no other document came in");
    let id = hosted.state().views[0].id;
    assert_eq!(hosted.state().session.get(id).map(|d| d.info.pages.len()), Some(1), "the page's document kept its page");
    assert!(said(&hosted).contains("hosts the editor"), "the person is told: {:?}", said(&hosted));
}

/// Every command id in the window's menu bar (the one definition the native macOS bar and the in-window bar are laid out from).
fn menu_commands(app: &PdfCraftApp) -> Vec<String> {
    app.menu_bar(&egui::Context::default()).items().iter().map(|item| item.command.id.clone()).collect()
}

/// The titles of the submenus of the menu bar, at any depth.
fn menu_titles(app: &PdfCraftApp) -> Vec<String> {
    fn walk(nodes: &[craft::menu::Node], out: &mut Vec<String>) {
        for node in nodes {
            if let craft::menu::Node::Submenu { label, children, .. } = node {
                out.push(label.clone());
                walk(children, out);
            }
        }
    }
    let bar = app.menu_bar(&egui::Context::default());
    let mut titles = Vec::new();
    for menu in &bar.menus {
        walk(&menu.children, &mut titles);
    }
    titles
}

/// The window's menus offer nothing that opens or creates a document, nothing that only answers "the page opens the
/// documents", for a host that opens the documents; elsewhere they list all of it.
#[test]
fn the_menu_bar_offers_no_command_that_opens_or_creates_a_document_to_a_host_that_opens_the_documents() {
    const OPENING: [&str; 15] = [
        "file.open",
        "file.open_recent",
        "file.clear_recent",
        "file.pin_folder",
        "create.blank",
        "create.file",
        "create.multiple",
        "create.multiple_separate",
        "create.images",
        "create.clipboard",
        "page.combine",
        "comment.summarize",
        "doc.compare",
        "file.close",
        "file.close_all",
    ];
    let shown = harness(false);
    let there = menu_commands(shown.state());
    for id in ["file.open", "create.blank", "page.combine", "file.close"] {
        assert!(there.iter().any(|c| c == id), "{id} is in the menus of a window that opens its documents");
    }
    assert!(menu_titles(shown.state()).iter().any(|t| t == "Create"), "the Create submenu");

    let hosted = harness(true);
    let here = menu_commands(hosted.state());
    for id in OPENING {
        assert!(!here.iter().any(|c| c == id), "{id} is in the menus of a window the page opens the documents of");
    }
    let titles = menu_titles(hosted.state());
    for title in ["Create", "Open Recent"] {
        assert!(!titles.iter().any(|t| t == title), "the {title} submenu");
    }
    // The menus are otherwise where they were: saving, printing, the view and the pages.
    for id in ["file.save", "file.save_as", "print.dialog", "view.palette", "page.rotate", "edit.find"] {
        assert!(here.iter().any(|c| c == id), "{id} stays");
    }
    // And the Help menu has none of upstream's links nor its update check, where the page hides upstream's community.
    for id in ["help.discord", "help.app_page", "help.github", "help.website", "help.check_updates"] {
        assert!(there.iter().any(|c| c == id), "{id} is in the Help menu elsewhere");
        assert!(!here.iter().any(|c| c == id), "{id} is in the Help menu of a hosted window");
    }
    for id in ["help.shortcuts", "help.about"] {
        assert!(here.iter().any(|c| c == id), "{id} stays");
    }
}

/// View ▸ Tools lists no Create, Combine or Compare group for such a host; nor does View ▸ Side panels offer the Compare panel.
#[test]
fn the_menu_bar_lists_no_tool_that_opens_another_document_to_a_host_that_opens_the_documents() {
    let group = |name: &str| pdfcraft_engine::catalog::group(name).map(|g| g.label.to_owned()).unwrap_or_default();
    let compare_panel = |app: &PdfCraftApp| {
        app.menu_bar(&egui::Context::default())
            .items()
            .iter()
            .any(|item| item.command.id == "view.panel" && item.command.params.get("panel").and_then(|p| p.as_str()) == Some("compare"))
    };
    let shown = harness(false);
    assert!(compare_panel(shown.state()), "the Compare panel is in View ▸ Side panels elsewhere");
    let hosted = harness(true);
    let titles = menu_titles(hosted.state());
    for id in ["create", "combine", "compare"] {
        assert!(!titles.iter().any(|t| *t == group(id)), "the {id} tool group is in View ▸ Tools of a hosted window");
    }
    assert!(!compare_panel(hosted.state()), "and not in the window the page opens the documents of");
}

/// A PDF portfolio opens the document its `/D` names in a tab of its own (upstream 0.20): not for a page that opens the
/// documents. Split view shows the page's document twice, never another one, and its views can't be closed one by one.
#[test]
fn a_portfolio_opens_its_first_document_by_itself_only_where_no_page_hosts_the_editor() {
    const PAGE: &[u8] = b"%PDF-1.7
1 0 obj << /Type /Catalog /Pages 2 0 R >> endobj
2 0 obj << /Type /Pages /Kids [3 0 R] /Count 1 >> endobj
3 0 obj << /Type /Page /Parent 2 0 R /MediaBox [0 0 200 200] >> endobj
trailer << /Root 1 0 R >>
%%EOF";
    let pdf = portfolio("/Collection << /D (form.pdf) /View /T >>", &[("intro.pdf", PAGE), ("form.pdf", PAGE)]);
    for hosted in [false, true] {
        let (app, _) = app_with_intake();
        let pdf = pdf.clone();
        let mut h = window(app, move |ctx, app| {
            app.host_owns_documents = hosted;
            app.open_bytes(ctx, "page.pdf", None, pdf).unwrap();
        });
        h.run_steps(6);
        let names: Vec<String> = h.state().views.iter().filter_map(|v| h.state().session.get(v.id)).map(|d| d.name.clone()).collect();
        if hosted {
            assert_eq!(names, ["page.pdf"], "the page's document is the only one: nothing opened by itself");
        } else {
            assert_eq!(names, ["page.pdf", "form.pdf"], "elsewhere the document `/D` names is presented in a tab of its own");
        }
    }

    let mut h = with_a_document(true);
    assert!(run(&mut h, "view.split"), "split view is not one of the commands a hosting page hides");
    h.run_steps(3);
    assert_eq!(h.state().views.len(), 2, "two views");
    assert!(h.state().views.iter().all(|v| v.id == h.state().views[0].id), "…of one document");
    let ctx = h.ctx.clone();
    h.state_mut().request_close_tab(&ctx, 1);
    h.state_mut().request_close_tab(&ctx, 0);
    h.run_steps(2);
    assert_eq!(h.state().views.len(), 2, "no view was closed");
    assert!(run(&mut h, "view.split"));
    h.run_steps(3);
    assert_eq!(h.state().views.len(), 1, "split view ends by its own command, the page's document stays");
}

/// What the embedding page was told of its files that did not open: (name, reason).
type Told = Arc<Mutex<Vec<(String, String)>>>;

/// Bytes that are not a PDF, from the embedding page (the file intake): it hears of it, with the file's name and the
/// reason, and no tab opens. A PDF that opens is no failure. Without a page that listens, the editor says it itself.
#[test]
fn a_file_of_the_page_that_did_not_open_is_told_to_the_page() {
    let told = Told::default();
    let (app, page) = app_with_intake();
    let sink = told.clone();
    let mut h = window(app, move |_, app| {
        app.host_owns_documents = true;
        app.host_open_failed = Some(Box::new(move |name: &str, reason: &str| sink.lock().unwrap().push((name.to_string(), reason.to_string()))));
    });
    page.open_bytes("Casse.pdf".into(), Arc::from(&b"not a PDF at all"[..]));
    h.run_steps(4);
    let heard = told.lock().unwrap().clone();
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert_eq!(heard[0].0, "Casse.pdf");
    assert!(!heard[0].1.trim().is_empty(), "the reason is given");
    assert!(h.state().views.is_empty(), "no document came in");

    page.open_bytes("Devis.pdf".into(), Arc::from(fixture(1)));
    h.run_steps(4);
    assert_eq!(told.lock().unwrap().len(), 1, "a PDF that opens is not told");
    assert_eq!(h.state().views.len(), 1, "the page's document opened");

    let (app, page) = app_with_intake();
    let mut h = window(app, |_, _| {});
    page.open_bytes("Casse.pdf".into(), Arc::from(&b"not a PDF at all"[..]));
    h.run_steps(4);
    assert!(said(&h).contains("Casse.pdf"), "{:?}", said(&h));
}

/// The title bar's Discord button and the commands that open upstream's links: not where the page hides upstream's
/// community; nor About's community links.
#[test]
fn the_community_links_are_there_unless_the_host_hides_them() {
    let mut shown = harness(false);
    assert!(shown.query_all_by_label("Discord").count() > 0, "the title bar's button");
    run(&mut shown, "help.discord");
    assert!(support::step_collecting_urls(&mut shown, 3).iter().any(|url| url.contains("discord")), "Discord opens elsewhere");

    let mut hidden = harness(true);
    assert!(hidden.query_all_by_label("Discord").next().is_none(), "the title bar's button");
    assert!(!run(&mut hidden, "help.discord"), "help.discord ran");
    assert!(!run(&mut hidden, "help.check_updates"), "help.check_updates ran");
    assert!(support::step_collecting_urls(&mut hidden, 3).is_empty(), "nothing of upstream's opens");
}

/// A page that hosts the editor gets no control channel: what `attach_control` is given is dropped, so the page API's
/// client (`window.pdfcraft`) has nobody to send to. Elsewhere the channel answers.
#[test]
fn a_page_that_hosts_the_editor_gets_no_control_channel() {
    for hosted in [false, true] {
        let (tx, rx) = std::sync::mpsc::channel();
        let (app, _) = app_with_intake();
        let mut h = window(app, move |_, app| {
            app.host_owns_documents = hosted;
            assert_eq!(app.host_allows_page_api(), !hosted, "the question the web build asks before it installs window.pdfcraft");
            app.attach_control(craft::automation::ControlChannel::new(rx), None);
        });
        let (request, answer) = ControlRequest::new("ui.commands", serde_json::json!({}));
        let sent = tx.send(request);
        if hosted {
            assert!(sent.is_err(), "a hosted window keeps no end of the channel to read from");
        } else {
            assert!(sent.is_ok());
            assert!(support::step_until(&mut h, |_| answer.try_recv().is_ok()), "the channel answers");
        }
    }
}

/// The web build's `main.rs` (wasm only) installs `window.pdfcraft` only behind that question, and says a page hosts the
/// editor before it asks; and it hands the saves to the page itself (`host_save`), never to upstream's file service.
#[test]
fn the_web_build_wires_our_bridge() {
    let main = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../apps/pdfcraft-web/src/main.rs")).expect("the web build's main.rs");
    let installs: Vec<usize> = main.match_indices("api::install(").map(|(at, _)| at).collect();
    assert_eq!(installs.len(), 1, "one place installs window.pdfcraft");
    let guard = main[..installs[0]].rfind("host_allows_page_api()").expect("a question before the install");
    assert!(installs[0] - guard < 300, "the question is the one that guards the install");
    assert!(main.find("app.host_owns_documents = true") < Some(installs[0]), "the page is known before the install");
    assert!(main.contains("app.host_save = Some(bridge.save_fn())"), "the saves go to the page");
    // The code, not its comments (which say what upstream does instead).
    let code: Vec<&str> = main.lines().filter(|line| !line.trim_start().starts_with("//")).collect();
    assert!(!code.iter().any(|line| line.contains("page_saves(")), "upstream's page saves (craft-web-host) are not wired");
    assert!(!code.iter().any(|line| line.contains("craft_web_host")), "upstream's bridge is not used");
}

// --- Saves: the page takes them, and its refusal is never taken for a stored file. ---

/// What the page was handed: (name, save as, bytes).
type Handed = Arc<Mutex<Vec<(String, bool, Vec<u8>)>>>;

/// A hosted window with one two-page document per name (the first one active), whose saves go to a page that
/// answers `ok` (or refuses to take them when `hand_over_fails`), and the reports of `pdfcraft:dirty`.
fn hosted_saves(names: &[&str], hand_over_fails: bool) -> (Harness<'static, PdfCraftApp>, Handed, Arc<Mutex<Vec<bool>>>) {
    let handed = Handed::default();
    let reports: Arc<Mutex<Vec<bool>>> = Arc::default();
    let names: Vec<String> = names.iter().map(|n| (*n).to_owned()).collect();
    let (app, _) = app_with_intake();
    let (sink, dirty) = (handed.clone(), reports.clone());
    let mut h = window(app, move |ctx, app| {
        app.host_owns_documents = true;
        for name in &names {
            app.open_bytes(ctx, name, None, fixture(2)).unwrap();
        }
        app.active = Some(0);
        app.host_save = Some(Box::new(move |name: &str, bytes: &[u8], save_as: bool| {
            if hand_over_fails {
                return Err("the page is gone".to_string());
            }
            sink.lock().unwrap().push((name.to_owned(), save_as, bytes.to_vec()));
            Ok(())
        }));
        app.host_dirty = Some(Box::new(move |d| dirty.lock().unwrap().push(d)));
    });
    h.run_steps(3);
    (h, handed, reports)
}

fn id_of(app: &PdfCraftApp, name: &str) -> pdfcraft_engine::DocId {
    app.session.docs().iter().find(|d| d.name == name).expect("the document is open").id
}

fn dirty(h: &Harness<'static, PdfCraftApp>, name: &str) -> bool {
    h.state().session.get(id_of(h.state(), name)).expect("the document is open").dirty
}

/// A change to `name`'s page `page` that the user would have to save.
fn edit(h: &mut Harness<'static, PdfCraftApp>, name: &str, page: usize) {
    let ctx = h.ctx.clone();
    let app = h.state_mut();
    app.active = app.views.iter().position(|v| v.id == id_of(app, name));
    assert!(app.apply_edit(&ctx, Edit::RotatePages { pages: vec![page], degrees: 90 }), "the edit applies");
    h.run_steps(2);
}

/// The app's own Save of `name` (File ▸ Save, Ctrl+S): `target` In place or As.
fn save(h: &mut Harness<'static, PdfCraftApp>, name: &str, target: SaveTarget) -> bool {
    let ctx = h.ctx.clone();
    let app = h.state_mut();
    app.active = app.views.iter().position(|v| v.id == id_of(app, name));
    let saved = app.save_active(&ctx, target);
    h.run_steps(2);
    saved
}

fn refuse(h: &Harness<'static, PdfCraftApp>, name: Option<&str>, error: Option<&str>) {
    assert!(h.state().refused_saves.answer(name.map(str::to_owned), Some(false), error.map(str::to_owned)), "a refusal is queued");
}

#[test]
fn a_save_goes_to_the_page_and_a_refused_one_is_unsaved_again_and_says_why() {
    let (mut h, handed, reports) = hosted_saves(&["report.pdf"], false);
    edit(&mut h, "report.pdf", 0);
    assert_eq!(reports.lock().unwrap().last(), Some(&true), "the page hears of the change");
    let id = id_of(h.state(), "report.pdf");
    let undo = h.state().session.get(id).unwrap().can_undo().map(str::to_owned);

    // Save: the page gets the document under its own name, not as a Save As; it counts as saved once handed over.
    assert!(save(&mut h, "report.pdf", SaveTarget::InPlace), "saved");
    {
        let handed = handed.lock().unwrap();
        assert_eq!(handed.len(), 1, "one file to the page");
        assert_eq!((handed[0].0.as_str(), handed[0].1), ("report.pdf", false));
        assert!(handed[0].2.starts_with(b"%PDF"), "a PDF");
    }
    assert!(!dirty(&h, "report.pdf"));
    assert_eq!(reports.lock().unwrap().last(), Some(&false));

    // The page could not store it: unsaved again, the page hears it, the person is told why.
    refuse(&h, Some("report.pdf"), Some("Permission denied"));
    h.run_steps(2);
    assert!(dirty(&h, "report.pdf"), "the document has unsaved changes again");
    assert_eq!(h.state().first_dirty(), Some(0));
    assert_eq!(reports.lock().unwrap().last(), Some(&true), "the page is told through pdfcraft:dirty");
    assert_eq!(said(&h), "Couldn't save report.pdf: Permission denied");
    assert!(h.state().refused_saves.is_empty(), "an answer is read once");
    assert_eq!(h.state().session.get(id).unwrap().can_undo().map(str::to_owned), undo, "the edit is still undoable");

    // Save As goes to the page too, said as a Save As (the page keeps it next to the document).
    assert!(save(&mut h, "report.pdf", SaveTarget::As));
    let handed = handed.lock().unwrap();
    assert_eq!((handed[1].0.as_str(), handed[1].1), ("report.pdf", true));
}

#[test]
fn a_save_the_page_could_not_be_handed_is_not_saved() {
    let (mut h, _, _) = hosted_saves(&["report.pdf"], true);
    edit(&mut h, "report.pdf", 0);
    assert!(!save(&mut h, "report.pdf", SaveTarget::InPlace), "nothing was written");
    assert!(dirty(&h, "report.pdf"), "still unsaved");
    assert_eq!(said(&h), "Couldn't save report.pdf: the page is gone");
}

#[test]
fn an_answer_that_is_not_a_refusal_changes_nothing() {
    let (mut h, _, _) = hosted_saves(&["report.pdf"], false);
    edit(&mut h, "report.pdf", 0);
    assert!(save(&mut h, "report.pdf", SaveTarget::InPlace));
    let refused = &h.state().refused_saves;
    assert!(!refused.answer(Some("report.pdf".into()), Some(true), None), "stored");
    assert!(!refused.answer(Some("report.pdf".into()), Some(true), Some("ignored".into())), "stored, whatever else it says");
    assert!(!refused.answer(Some("report.pdf".into()), None, Some("no ok".into())), "no verdict is not a refusal");
    assert!(refused.is_empty());
    h.run_steps(3);
    assert!(!dirty(&h, "report.pdf"));
    assert!(!said(&h).contains("Couldn't save"), "the user is told nothing: {:?}", said(&h));
}

#[test]
fn the_answer_is_for_the_document_that_carries_the_name_else_the_active_one() {
    let (mut h, _, _) = hosted_saves(&["a.pdf", "b.pdf"], false);
    for name in ["a.pdf", "b.pdf"] {
        edit(&mut h, name, 0);
        assert!(save(&mut h, name, SaveTarget::InPlace));
    }
    h.state_mut().active = Some(0);
    refuse(&h, Some("b.pdf"), Some("Locked by someone else"));
    h.run_steps(2);
    assert!(dirty(&h, "b.pdf") && !dirty(&h, "a.pdf"), "only the document with that name");
    assert_eq!(said(&h), "Couldn't save b.pdf: Locked by someone else");

    // A name no document carries (a page that renamed the file): the active document, the safe side of a doubt.
    assert!(save(&mut h, "b.pdf", SaveTarget::InPlace));
    h.state_mut().active = Some(0);
    refuse(&h, Some("gone.pdf"), None);
    h.run_steps(2);
    assert!(dirty(&h, "a.pdf") && !dirty(&h, "b.pdf"));
    assert_eq!(said(&h), "Couldn't save gone.pdf: the page did not say why");
}

#[test]
fn a_huge_reason_does_not_flood_the_notice() {
    let (mut h, _, _) = hosted_saves(&["report.pdf"], false);
    edit(&mut h, "report.pdf", 0);
    assert!(save(&mut h, "report.pdf", SaveTarget::InPlace));
    refuse(&h, Some("report.pdf"), Some(&"x".repeat(1000)));
    h.run_steps(2);
    assert_eq!(said(&h), format!("Couldn't save report.pdf: {}…", "x".repeat(299)));
    refuse(&h, Some("report.pdf"), Some("  Quota\nexceeded \n\n for  this folder "));
    h.run_steps(2);
    assert_eq!(said(&h), "Couldn't save report.pdf: Quota exceeded for this folder");
}

// --- The account button. ---

/// The initials of the name a hosting page passes (`?author=`) are drawn at the end of the title bar; nothing without a name.
#[test]
fn the_account_button_shows_the_initials_of_the_person_the_page_names() {
    let painted = |h: &Harness<'static, PdfCraftApp>, text: &str| {
        h.output().shapes.iter().any(|s| matches!(&s.shape, egui::Shape::Text(t) if t.galley.job.text == text))
    };
    let (app, _) = app_with_intake();
    let named = window(app, |_, app| app.comment_prefs.author = "Jane Doe".to_string());
    assert!(painted(&named, "JD"), "the initials");
    let (app, _) = app_with_intake();
    let nobody = window(app, |_, app| app.comment_prefs.author = String::new());
    assert!(!painted(&nobody, "JD"));
    let _ = ManualJobs::new();
}

/// The page keeps its width beside Nora's pane: neither a commenting tool nor a document with comments opens a second
/// panel there (the page was left at 12 %). Without her pane upstream's behaviour stands, and Comments still opens when asked.
#[test]
fn no_side_panel_opens_by_itself_beside_nora_s_pane() {
    use pdfcraft_ui_egui::RightPanel;
    let annotated = || {
        String::from_utf8(fixture(1))
            .unwrap()
            .replace(
                "/Type /Page /Parent",
                "/Type /Page /Annots [<< /Type /Annot /Subtype /Text /Rect [10 10 30 30] /Contents (To check) >>] /Parent",
            )
            .into_bytes()
    };
    for (nora, expected) in [(false, Some(RightPanel::Comments)), (true, None)] {
        let mut h = with_a_document(true);
        h.state_mut().nora_pane = nora;
        assert!(run(&mut h, "comment.highlight"));
        assert_eq!(support::right(h.state()), expected, "a commenting tool, Nora's pane open: {nora}");
        assert!(run(&mut h, "comment.list"));
        assert_eq!(support::right(h.state()), Some(RightPanel::Comments), "asked for, it opens");

        let (app, _) = app_with_intake();
        let h = window(app, move |ctx, app| {
            app.host_owns_documents = true;
            app.nora_pane = nora;
            app.open_bytes(ctx, "annotated.pdf", None, annotated()).unwrap();
        });
        assert_eq!(support::right(h.state()), expected, "a document with a comment, Nora's pane open: {nora}");
    }
}
