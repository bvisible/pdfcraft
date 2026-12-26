// //// Neoffice — added file (no upstream equivalent)
// Why: a page that frames the editor (the Drive of the Suite, Neodesk's window) gives it one document to edit, and what
// the editor might open or close beside it is refused or not offered. These are the questions the guards ask
// (`host_owns_documents`, `hide_community`): they sit in a file of their own so that an upstream merge, which moves the
// editor's code about, never has to carry them. The guards themselves are marked where they stand.

use pdfcraft_engine::DocId;

use crate::PdfCraftApp;

// Below this width of a window whose page opens the documents, the tools, the quick toolbar and Nora's pane beside the
// page leave it nothing (12 % on a phone): the page comes first, and Nora sits under it (`is_narrow`).
const NARROW: f32 = 700.0;

// Whether the hosted editor's window is a phone's. The stand-alone editor keeps upstream's layout.
pub(crate) fn is_narrow(app: &PdfCraftApp, ctx: &egui::Context) -> bool {
    app.host_owns_documents && ctx.content_rect().width() < NARROW
}

// Why nothing changes a document the page gave to be read only.
pub(crate) fn view_only_words() -> String {
    crate::i18n::t("This document is shared with you to view: you can read, search and copy it, not change it.").to_string()
}

impl PdfCraftApp {
    // The file named `name` is the hosting page's, and the page said the person may only read it.
    pub(crate) fn host_gave_to_read(&self, name: &str) -> bool {
        self.nora_file
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .as_ref()
            .is_some_and(|(given, _, read_only)| *read_only && given == name)
    }

    pub(crate) fn view_only(&self, id: DocId) -> bool {
        self.session.get(id).is_some_and(|doc| doc.view_only)
    }

    // A page that opens the documents (`host_owns_documents`) has the one to edit; true, and the person is told, when an
    // open has to be refused.
    pub(crate) fn host_refuses_open(&mut self) -> bool {
        if !self.host_owns_documents {
            return false;
        }
        self.notify("This document is opened from the page that hosts the editor.".to_string());
        true
    }

    // The commands that open or create another document. A page that opens the documents (`host_owns_documents`) neither
    // offers them (menus, palette, tab strip) nor runs them: its one document is the page's.
    const HOST_HIDDEN_COMMANDS: &'static [&'static str] = &[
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
        // What only makes another document from the page's one (a comment summary) or opens another to compare with.
        "comment.summarize",
        "doc.compare",
        // The page's document stays in its tab: closing it would leave the editor with nothing to show.
        "file.close",
        "file.close_all",
    ];

    pub(crate) fn host_hides(&self, id: &str) -> bool {
        (self.host_owns_documents && Self::HOST_HIDDEN_COMMANDS.contains(&id))
            // Upstream's links too (the Help menu's Discord, web page, GitHub and website), and its update check, where the
            // page hides the community's (`hide_community`): in the browser build the update check opens upstream's
            // releases page, and the hosting page serves the editor's version.
            || (self.hide_community && (id == "help.check_updates" || pdfcraft_engine::links::for_command(id).is_some()))
    }

    // Told, not offered. What a shortcut or the control channel reaches among the hidden commands gets the page's own
    // words: opened for the commands that bring another document, closed for the ones that close.
    pub(crate) fn host_refuses_command(&mut self, id: &str) {
        if id == "help.check_updates" || pdfcraft_engine::links::for_command(id).is_some() {
            // Hidden with upstream's links: nothing to say, nothing to open.
        } else if matches!(id, "file.close" | "file.close_all") {
            self.notify("This document is closed from the page that hosts the editor.".to_string());
        } else {
            self.host_refuses_open();
        }
    }

    // The page API of upstream's web build (`window.pdfcraft`, opt-in with `?control`) and the control channel under it
    // run any registry command by id and read the screen, which would hand a script the page's one document and all the
    // commands that open, create and close others. A page that hosts the editor (`host_owns_documents`) has its own bridge
    // (`pdfcraft:*` messages) and no use for it: refused there, whatever the address says.
    pub fn host_allows_page_api(&self) -> bool {
        !self.host_owns_documents
    }

    // "Create a PDF", "Combine files" and "Compare files" only open or create other documents; a page that opens the
    // documents has none of them among its tools.
    pub(crate) fn host_hides_tool(&self, id: &str) -> bool {
        self.host_owns_documents && matches!(id, "create" | "combine" | "compare")
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;
    use pdfcraft_engine::Edit;

    use super::*;

    fn pdf() -> Vec<u8> {
        crate::nora_pane::tests::pdf(&[&["The tenant pays the rent"], &["Second page"]])
    }

    /// The editor in its hosting page, which gives it `lease.pdf` to read only, or not.
    fn hosted(read_only: bool) -> PdfCraftApp {
        let mut app = PdfCraftApp::for_unit_tests();
        let ctx = egui::Context::default();
        app.set_option(&ctx, "language", "en").unwrap();
        app.host_owns_documents = true;
        give(&mut app, &ctx, read_only);
        app
    }

    /// The page hands `lease.pdf` over.
    fn give(app: &mut PdfCraftApp, ctx: &egui::Context, read_only: bool) {
        *app.nora_file.lock().unwrap() = Some(("lease.pdf".into(), Some("3fcaa7893c".into()), read_only));
        app.open_bytes(ctx, "lease.pdf", None, pdf()).unwrap();
    }

    fn rotate() -> Edit {
        Edit::RotatePages { pages: vec![0], degrees: 90 }
    }

    #[test]
    fn a_file_given_to_be_read_only_takes_no_change_and_says_why() {
        let ctx = egui::Context::default();
        let mut app = hosted(true);
        let kept: Arc<Mutex<usize>> = Arc::default();
        let sink = kept.clone();
        app.host_save = Some(Box::new(move |_, _, _| {
            *sink.lock().unwrap() += 1;
            Ok(())
        }));
        let (index, id) = app.active_ids().unwrap();
        assert!(app.last_notice == Some(view_only_words()), "said as it opens");
        assert!(!app.apply_edit(&ctx, rotate()));
        assert_eq!(app.last_edit_refusal, Some(view_only_words()));
        assert!(!app.save_view(&ctx, index, crate::editing::SaveTarget::InPlace));
        assert_eq!(*kept.lock().unwrap(), 0, "the page is handed nothing");
        let doc = app.session.get(id).unwrap();
        assert!(!doc.dirty && !doc.allows_annotation() && !doc.allows_form_filling() && !doc.allows_modification() && !doc.allows_assembly());
        assert!(doc.allows_copying() && doc.allows_printing(), "reading, copying and printing stay");
        let enabled = |id: &str| pdfcraft_engine::commands::command(id).is_some_and(|spec| app.command_enabled(spec));
        assert!(enabled("edit.find") && enabled("view.zoom.in"), "and so do searching and zooming");
    }

    #[test]
    fn a_file_the_page_says_nothing_of_can_be_changed() {
        let ctx = egui::Context::default();
        let mut app = hosted(false);
        assert!(app.apply_edit(&ctx, rotate()));
        // The field goes with the file it came with.
        let mut app = hosted(true);
        app.open_bytes(&ctx, "other.pdf", None, pdf()).unwrap();
        assert!(app.apply_edit(&ctx, rotate()));
    }

    /// The editor in a window `size` large, the pane open or not, once laid out; and how wide the page is drawn, of 1.
    fn page_share(size: egui::Vec2, nora: bool) -> (f64, Harness<'static, PdfCraftApp>) {
        let mut app = PdfCraftApp::for_unit_tests();
        app.set_option(&egui::Context::default(), "language", "en").unwrap();
        app.host_owns_documents = true;
        app.nora_http = Some(Box::new(|_| {}));
        app.nora_pane = nora;
        let mut h = Harness::builder().with_size(size).build_eframe(move |cc| {
            PdfCraftApp::install_runtime(&cc.egui_ctx);
            app
        });
        // The file comes once the editor runs, as the page sends it.
        h.run_steps(4);
        let ctx = h.ctx.clone();
        give(h.state_mut(), &ctx, false);
        h.run_steps(12);
        let view = &h.state().views[0];
        let share = view.view.zoom * (4.0 / 3.0) * f64::from(h.state().session.get(view.id).unwrap().info.pages[0].width) / f64::from(size.x);
        if let Ok(dir) = std::env::var("PDFCRAFT_PHONE_SHOTS") {
            h.render().unwrap().save(format!("{dir}/{}-{}.png", size.x, if nora { "nora" } else { "alone" })).unwrap();
        }
        (share, h)
    }

    #[test]
    fn on_a_phone_the_page_has_the_width_with_and_without_nora() {
        for nora in [false, true] {
            let (share, h) = page_share(egui::vec2(375.0, 720.0), nora);
            assert!(share > 0.75, "nora {nora}: the page takes {share:.2} of the width");
            assert_eq!(h.state().views[0].view.offset.1, 0.0, "nora {nora}: the first page opens at its top");
            assert_eq!(h.query_by_label("How can I help?").is_some(), nora);
            for (request, on_a_phone) in
                [("Summarise this PDF", true), ("Create the purchase invoice", true), ("What is this document about?", false)]
            {
                assert_eq!(h.query_by_label(request).is_some(), nora && on_a_phone, "{request}");
            }
        }
    }

    #[test]
    fn the_tools_open_on_a_phone_when_asked_and_a_wide_window_keeps_its_own() {
        let (_, mut h) = page_share(egui::vec2(375.0, 720.0), false);
        assert!(!h.state().left_open());
        h.state_mut().set_left_open(true);
        h.run_steps(4);
        assert!(h.state().left_open());
        h.state_mut().set_left_open(false);
        h.run_steps(2);
        assert!(!h.state().left_open());
        h.set_size(egui::vec2(1400.0, 900.0));
        h.run_steps(4);
        assert!(h.state().left_open(), "a wide window shows them as before");
    }
}
