# Neoffice fork markers

Map of **our** divergence from upstream (`storytold/pdfcraft`) in this fork (`bvisible/pdfcraft`, branch
`version-15`). Everything that can carry a comment carries a `//// Neoffice — …` marker in place:
`// //// Neoffice — …` in Rust (a bare `////` is an error for clippy), `# //// Neoffice — …` in TOML
and YAML, `<!-- //// Neoffice — … -->` in Markdown. This file holds the base of the divergence and
what cannot carry a comment.

At the next upstream merge, `grep -rn "////"` in the source plus this file give the complete
picture of what is ours and why.

- **Upstream**: `storytold/pdfcraft`, branch `main`.
- **Base of the divergence**: `1955e563` (`1955e5635f37405e001a086eb00f06762d3296a7`), the tag `v0.23.2`, merged on 2026-12-24 (77 commits
  after `v0.23.1`). Before: `b4ac3696` (`b4ac369611fa8433b657615135f913b1e7952cbd`), the tag `v0.23.1`, merged on 2026-12-01 (1,069
  commits after `v0.21.1`, merges aside; its common ancestor with upstream's `main` is `34fdd242`), then `b503b2e6`, the tag `v0.21.1`,
  merged on 2026-11-12 (in two steps, after the tag `v0.19.0`, `8c572792`, the same day), then `7d78f3e1`, the tag `v0.17.0`, merged on 2026-11-02 (after the tag `v0.14.0`,
  `5a78b223`), and `53199fb4`, the tag `v0.13.0`, on 2026-10-24. `version-15` was cut on 2026-10-13 at the tag `v0.7.1` (`7163ba3d`).
  Move it at each upstream merge. The check works it out itself (the common ancestor with upstream's `main`), so this line is for the
  reader. **Upstream's tags since 0.18 are cut off `main`** (a release branch with its own version commits, merged back into `main`
  only in part): the common ancestor with `main` is then the last `main` commit the tag took in (`1d2af990` for 0.21.1, `34fdd242` for 0.23.1), and the
  version bumps of the release commits count as changes the check wants marked: `Cargo.toml` (`[workspace.package]` and the block of
  internal crates) carries a marker for them.
- **What the 0.23.1 to 0.23.2 merge changed for us**: upstream gave the web build its page hook back (`host_save`, `HostSaveFn`, #9005), so
  the field, the type and `editing/save.rs`'s `save_to_host` are upstream's again, with our marked additions: it is built natively too
  and asked from `save_then` (so that the integration tests save as a page's document does), and a redacted copy keeps its name.
  Upstream's copy that leaves the document unsaved (`SaveTarget::Copy`) comes with it. Upstream still has **no answer to a save**: its
  document counts as saved whatever the page did, so our bridge (`apps/pdfcraft-web/src/host.rs`) and `host_saves` stay. Upstream reads the
  browser's clock itself (`platform::wall_time`): our two changes in the comments panel and in Combine files are gone.
- **Carried from upstream's `main` after `v0.23.2`** (2026-12-24, drop at the merge that contains them): `4871cd86` and `b445a71a`, the
  text of the pages in the browser (since 0.23.1 the web build never read it: no text selection, no highlight on text, no search
  result, no copy), marked in `canvas.rs`, `canvas/cache.rs` and `canvas/tests.rs`; `deb20c39` and `285e9f90`, `Cargo.lock` only (`p521`,
  `ecdsa`, `serde`, `pin-project-lite`), and `serde_json` at 1.0.157 as on upstream's `main`: advisories RUSTSEC-2026-0649, 0650, 0659 and 0662.
- **Carried from craft-libs after the framework revision `9888a585`** (2026-12-28, drop when the framework moves to a revision that holds
  them): `526c0081` and `4d085446`, the translated labels of the framework's own commands (the menu of a text field was English in every
  language). One crate, `craft-ui-contract`, comes from `bvisible/craft-libs` at the tag `pdfcraft-0.23.2-command-labels` (`00cade9f`),
  through a `[patch]` at the end of `Cargo.toml`; in `Cargo.lock` its `source` line is the only change.
- **What the 0.21 to 0.23.1 merge had to carry over by hand**: upstream rebuilt the interface on craft-libs's framework (`craft`
  facade: `AppShell`, `TitleBar`, the dock, `TabStrip`, `CommandPalette`, `PreferencesWindow`, typed settings in `app/settings.rs`) and
  deleted `theme.rs`, `widgets.rs`, `dialogs/palette.rs` and the tab strip of `chrome.rs`, so every guard below sits again where upstream's
  code now is: the title bar's trailing buttons (`chrome.rs`: Discord, Nora's launcher, the account button), the document tabs and their
  menu (`chrome/doc_tabs.rs`: no Open, no close button, no Duplicate tab, Close Tab, Close other tabs, Close tabs to the right or Reopen
  Closed Tab for a page's document; `menus/tab_context.rs` refuses them whatever asks; tab groups (`tab_group.rs`, new) neither add a tab
  (New tab in group) nor close one (Close group, `close_tab_keys`)), the palette (`chrome/mode_bar.rs`, `palette_entries`), Home
  (`home.rs`), the toolbar's slots and drawer (`hotbar.rs`), the All tools lists (`panels/tools.rs`, `panels/all_tools_ui.rs`), About
  (`dialogs/about.rs`: our name, no community link for a hosting page), the drop veil and dropped files (`chrome.rs`, `app/input.rs`), and
  every created document (`workflows/create_ui.rs`, `open_new_document`). The Nora pane is a slot of the shell (`chrome.rs`, the `nora`
  end slot) with its own resize grip, and Preferences ▸ Assistant a page of upstream's new Preferences window (`dialogs/preferences.rs`),
  the setting a field of the typed settings (`View::nora_pane`, read from the old key on import). Saves: upstream's web build hands a
  save of a document opened from bytes to the browser's save picker (`BrowserFiles`, `Files::save`) and a write to the page through
  `craft-web-host`'s `page_save`, which has no answer; ours goes to the page (`host_save`, `editing/save.rs` `save_to_host`, natively
  tested), and files from the page go to upstream's file intake (`craft::platform::open`). Upstream's `brand.rs` (0.22) holds its logos:
  our product name moved to `neoffice_brand.rs` and `brand.rs` re-exports it. The notices give no text back, so `notify` keeps the last
  one (`last_notice`, for the Nora pane's Save). Our tests moved into upstream's single test binary (`tests/it/neoffice_hosting.rs`).
  Upstream's new workflows `notify-services.yml` (it tells upstream's services on every release, ours included), `nightly.yml`,
  `nightly-dispatch.yml` and `nightly-sign.yml` are disabled in this fork's Actions settings, as its other workflows are.
- **What the 0.17 to 0.21 merge had to carry over by hand**: the interface translations left the repository (0.19: `craft-i18n`, embedded
  from `CRAFT_I18N_DIR` at `craft-i18n.rev`), so our Nora words, which were appended to upstream's 34 catalogs, have a place of their own
  (`i18n/neoffice.rs` and a table per language in `i18n/neoffice/`, below); the web build's host bridge moved to the `craft-web-host` crate, whose answer to a save has no place for
  `pdfcraft:saved { name, ok, error }`, so the bridge we had is kept in `apps/pdfcraft-web/src/host.rs`; Preferences became cards (the
  Assistant switch is a card of `dialogs/preferences.rs`, before JavaScript, which the layout tests want last); the tab strip, the mode bar and the tab menu were rebuilt for split view
  (`chrome.rs`, `panes.rs`: Close Tab and the close button of a view stay hidden for a page's document); the hotbar, the whole registry
  in a strip (`hotbar.rs`: what a hosting page hides is off the bar and out of its picker); a portfolio's first document opens by itself
  (`app/files.rs`: not for a hosting page); the page API `window.pdfcraft` (0.21: not served to a hosting page, `tests/it/neoffice_hosting.rs`).
  Upstream also took our `Document::undo_depth` as its own (0.21), so ours is gone. And at 0.17: upstream split `ui-egui/src/lib.rs` (into `app.rs`, `app/*.rs`,
  `state.rs`, `hooks.rs`, `persist/`, `panels/`, `tools/`, `workflows/`, `dialogs/`, `menus.rs`…), `engine/src/lib.rs` (into
  `session/*.rs`, `document.rs`, `history.rs`…) and `forms/src/af.rs` (into `af/script.rs`, `af/calc.rs`…), moved `i18n/mod.rs` to
  `i18n.rs`, and replaced the menus of the window by one definition for the native macOS menu bar and a bar drawn in the window
  (`menus.rs`, on craft-menu), so each guard below sits where upstream's code now is, and the added helpers sit in new files of our
  own (`host_guard.rs`, `session/checkpoint.rs`, `i18n/neoffice.rs`, `apps/pdfcraft-web/src/host.rs`) that a later split cannot move under us.

## What the fork adds

Three workflow files, an answer to a save in the browser build's host bridge, and the features below.
Every new file carries its own `//// Neoffice — added file` header; the changes to upstream's files
carry a marker in place.

- `.github/workflows/neoffice-web.yml`: builds the browser version on a GitHub runner, started by
  hand, with the packaging script upstream's own release job runs. Upstream's workflows are
  disabled on this fork, because they need upstream's signing secrets.
- **No std clock in the browser build** (since 0.23.1): `std::time::SystemTime::now()` and `Instant::now()` panic on
  wasm32 ("time not implemented on this platform"): opening the comments panel killed 0.23.1's browser build. Upstream corrected its two
  reads in 0.23.2 (`platform::wall_time`) and ours are gone; the check stays, as only a run in a browser would find the next one:
  `neoffice-ci.yml` runs clippy for wasm32 over the crates of the browser build with `.github/clippy-wasm/clippy.toml` (the root
  clippy.toml plus those two methods, `CLIPPY_CONF_DIR`) and denies only `disallowed_methods`.
- `.github/workflows/neoffice-markers.yml`: fails a push to `version-15` when a change to
  upstream's code since the common ancestor carries no marker.
- `.github/workflows/neoffice-ci.yml`: runs upstream's whole quality gate, `cargo xtask ci`, in one
  job on a GitHub runner (by hand, or on a push that touches code), because the maintainer's Mac has
  too little disk to run it for every change. It checks out craft-fonts at the commit upstream's own CI uses (`craft-fonts-ref` of its
  `ci.yml`: `b076417b` since 0.15, which the build script of pdfcraft-fonts needs for its required Simplified Chinese manifest); move it
  with upstream's. Since 0.19 it also checks out `craft-i18n` at the commit of `craft-i18n.rev` (the interface translations left the
  repository: without that checkout the interface is English only; `CRAFT_I18N_DIR` and `CRAFT_I18N_REQUIRED=1`), as upstream's gate does
  with its own shared action, which this fork's Actions settings don't allow. `neoffice-web.yml` does the same, and fails when French,
  German, Spanish and Italian (a row of upstream's catalog and one of ours in each) are not in the wasm.
- **The host bridge of the browser build is ours** (`apps/pdfcraft-web/src/host.rs`, an added file; `main.rs` declares it and calls it where
  upstream calls its own). From 0.19 upstream's bridge is the `craft-web-host` crate's (the same contract for every Craft app,
  `data-host="page"` as a second transport); its answer to a save carries an `id` and has no place for our `pdfcraft:saved { name, ok,
  error }`, which the crate would drop, so a save the page refused would show as stored. We keep the bridge of 0.17 (the messages the
  pages that host the editor speak: `pdfcraft:ready`, `open`, `save`, `dirty`, `failed`, and our `saved`), and `craft-web-host` is not a
  dependency (`apps/pdfcraft-web/Cargo.toml`, marked); `craft-web-api`, for `window.pdfcraft`, is (below). Take upstream's bridge back
  when the crate carries `{ name, ok, error }`.
- **The answer to a save, in the host bridge of the browser build** (`?host=parent`: the
  `postMessage` contract of a same-origin page that frames the editor, `pdfcraft:ready`, `open`,
  `save`, `dirty` and `failed`, which WordCraft, GridCraft and DeckCraft speak too, so that one host
  page drives every Craft editor). Ours is `pdfcraft:saved { name, ok, error }`, which the page sends
  once it tried to store a file that `pdfcraft:save` gave it. Upstream's bridge has no answer: the
  document counts as saved as soon as the file is handed over, even when the page could not store it
  (a right refused, a lock, the network). `ok: false` puts the document back to unsaved (the
  unsaved-changes flag and `pdfcraft:dirty` follow) and the notice says why, with the existing
  `Couldn't save {name}: {e}` string; `ok: true` or no answer changes nothing. An answer names a file,
  not a save: when the same name was saved twice before the answer, it counts for the last save, and
  an answer that no open document carries (no name, a document closed right after its save) is taken
  for the active document, the safe side of a doubt.
  New files: `crates/ui-egui/src/host_saves.rs` (the queue the web shell fills and the app empties
  every frame, and what an answer does to the session), `crates/ui-egui/tests/it/neoffice_hosting.rs` (since 0.23.1; before, `crates/ui-egui/tests/host_saves.rs`) and
  `crates/engine/src/session/checkpoint.rs` (`Session::mark_unsaved`, with the Nora pane's `checkpoint` and `restore`).
  Marked changes: `crates/ui-egui/src/lib.rs` (the module and the queue as a field), `app.rs` (its default and the one call in
  `logic`), `crates/engine/src/tests.rs` (the test of `mark_unsaved`; since upstream 0.11 it also sets the editor's
  `unsaved_file`, which Undo and Redo read to work out whether the document is saved, so that Redo back to the state the page
  could not store leaves it unsaved), `apps/pdfcraft-web/src/main.rs` (reads the message). Drop it when upstream ships its own
  answer to a save, keeping `pdfcraft:saved`.
- **A menu's Paste reads the browser's clipboard** (2026-12-28; new files `crates/ui-egui/src/browser_paste.rs` and
  `apps/pdfcraft-web/src/clipboard.rs`, tests `tests/it/neoffice_browser_paste.rs`; marked lines in `lib.rs`, `app.rs` (the field),
  `app/frame.rs`, `commands.rs` (`run_fired`), `apps/pdfcraft-web/src/main.rs` and its `Cargo.toml` (web-sys features)). Upstream asks
  for the clipboard with `ViewportCommand::RequestPaste`, which eframe's web runner logs and drops: Edit ▸ Paste, the page's menu and a
  text field's did nothing in a browser, and the Paste left waiting took the next Ctrl+V from wherever it was typed. An egui plugin now
  takes the request out of the frame's output and asks `navigator.clipboard`; what it reads comes in as the paste event of the desktop.
  A refusal says to paste with Ctrl+V, and Ctrl+V takes a picture too, which eframe does not read. Drop both files when eframe's web
  runner answers `RequestPaste` and reads pictures.
- **No page API in a hosting page** (`PdfCraftApp::host_allows_page_api`, in `host_guard.rs`; marked lines in `apps/pdfcraft-web/src/main.rs`
  and `crates/ui-egui/src/app/control.rs`; new test file `crates/ui-egui/tests/it/neoffice_hosting.rs` (since 0.23.1; before, `crates/ui-egui/tests/host_page_api.rs`)): upstream's web build offers `window.pdfcraft`
  (0.21, opt-in with `?control`), the page's command API over the UI control channel, which runs any registry command by id and reads the
  screen. A page that hosts the editor (`host_owns_documents`, set by `?host=parent`) gets none: `main.rs` does not install it, and
  `attach_control` does not serve the channel (its client's calls answer "the app has closed"), so neither `window.pdfcraft` nor any other
  client can run the commands that open, create or close documents there. A page that is not a host has upstream's, opt-in as before.
- **Split view and the portfolio's first document**: split view (0.20, View ▸ Split, a tab's right-click Split right/down) shows the page's
  document in two panes, as two views of one document: no other document and no other window, so it stays; its second view has no close
  button and `request_close_tab` refuses it, as it does the first (`chrome.rs`, `editing/close.rs`), and View ▸ Split ends it. A PDF
  portfolio opens the document its `/D` names in a tab of its own by itself (0.20): not in a hosting page (`open_portfolio_initial` in
  `app/files.rs`). Test file `crates/ui-egui/tests/it/neoffice_hosting.rs` (since 0.23.1; before, `crates/ui-egui/tests/host_views.rs`).
- **The hotbar** (0.19, a strip of shortcuts to the whole command registry, with a picker that lists it all): a hosting page's hotbar shows
  none of the commands `host_hides` names and its picker lists none (marked lines in `hotbar.rs`, with two tests there): they would only
  tell the person that the page opens the documents.
- **`?author=` always wins** (`apps/pdfcraft-web/src/main.rs`). Upstream used it only while the
  comment author was still the web default, "Guest". The browser saves that name with the other
  settings, so the first name a host passed stuck: the next user of the same browser, or the same
  user renamed, kept signing comments as the first. The host knows who is signed in; WordCraft's
  bridge does the same.

- **What a hosting page hides** (`PdfCraftApp::hide_community`, set by `apps/pdfcraft-web/src/main.rs` next to the host
  bridge, so only when a page frames the editor): upstream's community links are not shown (the title bar's Discord
  button, the Home page's community card, and since upstream 0.17 the Help menu's four links of the window's menu bar), and the link
  commands (`help.discord`…) open nothing; upstream's update check
  (`help.check_updates`, which opens upstream's releases page in the browser build) is neither offered nor run (since 2026-10-24). Marked changes in
  `crates/ui-egui/src/lib.rs` (the field), `chrome.rs`, `home.rs`, `commands.rs` and `menus.rs`, and the question `host_hides` in the new file
  `crates/ui-egui/src/host_guard.rs`; new test file `crates/ui-egui/tests/it/neoffice_hosting.rs` (since 0.23.1; before, `crates/ui-egui/tests/host_community.rs`). Every other build behaves as before.
  Since 2026-12-01 the browser build sets it whatever the page (`main.rs`, before the host bridge): the build opened alone is public
  too (`/assets/suite/craft/pdfcraft/index.html`), and a tester found the Home page's Discord card, the source on GitHub and
  ArtCraft's site there. The desktop application, which this fork does not ship, behaves as upstream's.

- **Upstream's words in the person's language** (2026-12-01): our rows (`i18n/neoffice.rs`, one table per language under
  `i18n/neoffice/`) now also join each language's shared catalog of the host's catalogs (`with_our_rows` in `i18n.rs`, marked), so
  that the framework's own words, which it reads there by id or English text and never through `tr` (craft-libs' word sets: the
  start screen's Last Opened, the comments panel's "Pick an annotation tool, or type above.", the command palette's placeholder and
  key hint), find them; a catalog's own row still wins. 29 rows in the 35 tables (Haiku): those words, the document tabs' menu and
  groups (`chrome/doc_tabs.rs`, `tab_group.rs`) and the form notice of a single field (`canvas/bars.rs`, marked: upstream filled
  "{n} … fields" for one too). The icon buttons the framework names with a command's English registry label (the title bar's
  Save read "Save (Ctrl+S)") take `i18n::registry_label` (marked lines in `chrome.rs`, `chrome/mode_bar.rs`,
  `chrome/view_rail.rs`). Tests in `i18n/neoffice.rs`. Not done: the command palette lays its "no match" line over its key hint,
  which is the framework's (craft-libs), not ours.

- **A hosting page opens the documents** (`PdfCraftApp::host_owns_documents`, set by `apps/pdfcraft-web/src/main.rs`
  next to the host bridge, so only when a page frames the editor): the editor offers no Open, no Recent list and takes
  no document dropped on it, and `file.open`, Open Recent and the other ways of opening a file say that the page opens
  the documents. Nor does it open in a tab of its own what it makes from the page's document (since 2026-10-24): a comment
  summary or another created document (`open_created`), the pages extracted into one document (refused before anything is
  extracted, so Delete pages after extracting takes nothing from the page's document; separate files still download), an
  attachment, a saved revision, a signed version, a comparison's report; Summarize comments and the Compare files tool
  (`comment.summarize`, `doc.compare`, the `compare` tools group) are not offered. The Combine files tab and every other tool are as before.
  Since upstream 0.17 the window's menu bar (`menus.rs`) lists no command that opens or creates a document (File ▸ Open, Open Recent,
  Pin folder, Create and its submenu, Combine files, Close, Close all; View ▸ Tools without the Create, Combine and
  Compare groups and without Summarize comments and Compare; View ▸ Side panels without Compare), and the All tools list, its expanded
  view and the pinned tools of Home leave out the same groups.
  Marked changes in `crates/ui-egui/src/lib.rs` (the field), `app/files.rs` (`open_recent`, `open_path_request`, `open_dialog`,
  `attachment_action`), `app/input.rs` (a dropped file), `app/commands.rs` (`select_tool`), `editing/close.rs` (`request_close_tab`),
  `workflows/files.rs`, `tools/sign_ui.rs`, `workflows/compare_ui.rs`, `home.rs`, `chrome.rs`, `commands.rs`, `menus.rs`,
  `panels/tools.rs`, `panels/all_tools_ui.rs` and `dialogs/palette.rs`; the questions (`host_refuses_open`, `host_hides`,
  `host_hides_tool`, `host_refuses_command`) are in the new file `crates/ui-egui/src/host_guard.rs`; new test file
  `crates/ui-egui/tests/it/neoffice_hosting.rs` (since 0.23.1; before, `crates/ui-egui/tests/host_documents.rs`). Every other build behaves as before.

- **The account button of the tab strip** (new file `crates/ui-egui/src/account.rs`; one marked line in `lib.rs` and two
  in `chrome.rs`'s `tab_strip`; new test file `crates/ui-egui/tests/it/neoffice_hosting.rs` (since 0.23.1; before, `crates/ui-egui/tests/account_button.rs`)): at the right end of the strip,
  the window's top row (left of upstream's own window buttons where the app draws them, since 0.11), the button WordCraft has at the end of its title bar, so the four editors show the person the
  same way: a round badge in the accent colour, a square of the strip's control height, with up to two initials (the
  first letters of the words of `CommentPrefs::author`, the name a hosting page passes as `?author=`), and the name,
  nothing else, as the hover text. The initials take, of white and the theme's dark, the one that reads better on the
  accent, at least 4.5:1 (a test checks it): white on the light theme (5.4:1, the text of the primary buttons there),
  the strip's own colour on the dark theme (5.2:1; white reads at 3.3:1 there). The room the strip keeps
  for its controls on the right counts the button, so the tabs never run under it. It shows only when a name is known:
  not while the name is blank or PdfCraft's default for a user nobody named (the login name, "Guest" on the web). No
  new text.

- **The Nora assistant pane** (new files `crates/ui-egui/src/nora_pane.rs`, with its tests, `crates/ui-egui/src/nora_origin.rs`
  and `apps/pdfcraft-web/src/nora.rs`; marked changes in the workspace `Cargo.toml`, `crates/ui-egui/Cargo.toml` and
  `apps/pdfcraft-web/Cargo.toml`, `deny.toml` (the fork's git source allowed), `crates/ui-egui/src/lib.rs` (the modules, the fields
  `nora_pane`, `nora_http`, `nora_inbox`, `nora_dictation` and `nora`), `hooks.rs` (`NoraHttpFn`, `NoraInbox`), `app.rs` (their defaults, the pane in `ui`, the hidden-window pump in `logic`),
  `app/prefs.rs` (the setting kept in `persist`/`restore`), `app/control.rs` (`set_option("nora")`), `commands.rs` (`ui.nora`), `workflows/js_ui.rs`
  (Preferences ▸ Assistant), `chrome.rs` (Nora's button), `apps/pdfcraft-web/src/main.rs`, and in three
  crates below the shell: `crates/engine/src/commands.rs` (the registry command `ui.nora`, "Nora assistant", in the palette
  and out of the menus), `crates/engine/src/session/checkpoint.rs` (`Session::checkpoint`, `Session::restore`, `Checkpoint`, tested in
  `tests.rs`) and `document.rs` (`Document::undo_depth`, which upstream has had as its own since 0.21: ours is gone), `crates/automation/src/lib.rs` (`Automation::session_mut`; `text_lines` is refused in a document that forbids copying its
  text since upstream 0.12, as ours was, and one marked line of `crates/automation/tests/it/automation.rs` keeps it in upstream's
  list of the tools that refuse it),
  `crates/forms/src/af/script.rs` and `af/tests.rs` (`calculate_js`: a `*/` in a calculation's notation can no longer end its script comment and
  plant a script, tested there; since upstream 0.12 writes a translation after the comment, it is written only for a
  well-formed notation, `checked_notation_js`; upstream refuses such a notation at its callers, `notation_storable`, which keeps refusing a
  notation that holds `*/`, now by an explicit test since `calculate_js` keeps the comment whole whoever calls) and `xtask/src/layers.rs` (the edge `ui-egui → automation` allowed, with its test)):
  Neoffice's assistant, the chat at the right of the window that NeoWrite
  (WordCraft) has, so that the same Nora works in every editor. It is built on `craft-nora` and `craft-nora-ui` from
  Neoffice's craft-libs fork, at the revision `Cargo.toml` pins (`4f48d825` since 2026-10-24, after that fork's merge of
  upstream's main); to follow a newer one, move the revision in `Cargo.toml`. What the newer panel brings that NeoPDF does
  not do for Nora yet stays off: a card is only read (its answer buttons are dropped, `kept`) and a link only its words
  (`open_links` off, `Output::Open` ignored); the pane hands the host only the five calls of the conversation (`CALLS`:
  thread, message, replies, actions, observation), any other is refused before the host sees it (test
  `a_card_s_answer_and_a_link_never_leave_the_pane`); the actions Print, ExportPdf and ExportFile are refused (test
  `printing_and_handing_the_document_over_are_refused`). Since 620d408 (24.10), an action the server addresses to another
  conversation (`for_thread`) or another document (`for_document`; NeoPDF names none, so only the thread counts) is refused,
  never played, so NeoPDF open beside another editor plays only its own; the pane's tick comes before the answers and the
  waiting actions of each frame (as NeoGrille's), and craft-libs's words for a request a tab in the background kept from
  acting (`ResumeWords`) and for a reply that could not act in time (`CorrectionWords`) are the interface's (four strings
  in the 33 catalogs, by Haiku); Stop also answers as stopped the actions the pane still holds (`refuse_held`). Since 4f48d825, after a turn the panel gave up on (no answer
  in time), an open pane still reads the conversation every 15 s for up to 30 minutes, shows a late reply, and refuses
  a late action (craft-nora's design).
  - **When it shows.** Off by default. Preferences ▸ Assistant, `ui.nora` (a toggle, in the command palette as "Nora
    assistant") or `--nora on|off` (`set_option`) shows it, and the setting is kept (`nora_pane`). The browser build opens
    it when the page asks for Nora (`?nora`, read by name with `URLSearchParams`) or makes Nora's calls itself
    (`window.pdfcraftNoraCall(path, body)` on the page or its same-origin parent, as Neodesk does). Outermost at the
    right, not in full screen.
  - **Where the calls go** (`nora_origin.rs`, tested natively; the rule is common to Neoffice's editors): `?nora` is the
    page's own origin; `?nora=<origin>` is taken only when it is the page's own origin (case, a trailing slash and the
    default port make no difference) or when the page and that origin are both loopback (`127.0.0.1`, `localhost`,
    `[::1]`, the workshop's stand-in server); any other origin the address names is ignored, the calls go to the page's
    own origin and the console says why. Another origin only from `window.pdfcraftNora.origin`, set by the hosting page.
    The page's credentials (a Frappe page's CSRF token, `window.pdfcraftNora.headers`) go only with calls to its own
    origin.
  - **The connection is the host's**: the pane never opens one (`nora_http`, `nora_inbox`); without one it says that Nora
    isn't available and offers no text box.
  - **Nora's actions are PdfCraft's commands, played by the headless tools of `pdfcraft-automation`** (the surface of the
    MCP server and `pdfcraft-cli run`; the window's session is swapped into the tools for each call, which is why the
    egui shell now depends on the automation crate, the way upstream meant its control channel to use the tool table).
    Execute and Batch: a tool by its name (`page_rotate`, `comment_add`) or a registry command by its id (`page.rotate`),
    played by the one tool that automates it; a registry command with no tool works only through the interface and is
    refused, as is one several tools play (the error names them). Refused (`REFUSED` in `nora_pane.rs`, beyond `file.`
    and `app.`): the interface (`ui.`, `view.`, `help.`, panels, hidden comments, reading colours, the date format), the
    person's undo history (`edit.undo`, `edit.redo`, `edit_undo`, `edit_redo`), their clipboard (`edit.snapshot`,
    `page.copy`, `page.cut`, `page.paste`), other documents and files (open, create, combine, split, extract, compare,
    close, save, export, import, print), links (`link_open`), scripts and stored automation (`js_`, `tools.`,
    `form_set_script`, `form_set_actions`, `actions.`, `action_`, `command_run`, `command_batch`) and signing (`sign.`
    and the digital ID tools, and Fill & Sign's typed signature and initials, `REFUSED_VALUES`); **any tool that is not in
    `REVIEWED`** (the 161 tools of PdfCraft 0.7.1, whose place in these lists was decided when the pane was written: a tool an
    upstream merge brings is refused until someone has looked at it and moved it there; PdfCraft 0.8 to 0.13 brought 14, all
    refused, among them `doc_batch`, `xfa_to_static`, `layer_set` and the accessibility auto-tagging, and 0.14 to 0.17 brought 8 more, all
    refused: `attachment_add`, `attachment_delete`, `bookmark_set_style`, `bookmark_from_text_styles`, `text_styles`, `text_script`,
    `content_copy` and `doc_backdrops`, and 0.18 to 0.21.1 brought 25 more, all refused: `bookmark_copy`, `bookmark_export`, `bookmark_import`, `comments_copy`, `comments_paste`, `object_copy`, `object_paste`, `doc_bates_multi`, `model_add`, `model_render`, `ocr_dictionary`, `ocr_review_apply`, `ocr_words`, `page_enhance_scan`, `attachment_edit`, `comment_popup`, `doc_convert_colours`, `doc_fix_hairlines`, `doc_printer_marks`, `printer_papers`, `text_prepare`, `text_replace`, `form_focus`, `js_event` and `accessibility_layout_table_to_blocks`, and 0.22 to 0.23.1 brought 9 more, all refused: `bookmark_suggest`, `doc_rename`, `js_advance`, `js_page`, `link_run_javascript`, `page_template_set_hidden`, `page_template_spawn`, `page_templates` and `print_color_profiles`; test `the_tools_nobody_reviewed_are_refused`); any command with a
    parameter that names a file (`paths`, `file`, `files`, `filename`, `folder`, `directory`, `out`, `out_dir`, `output`…,
    and `path` and `image` when they hold text: a bookmark's `path` is a list of numbers) or a password (a name holding
    `password` or `passphrase`), at any depth and in any case; and, in a document that forbids copying its text, every
    tool that gives it (`COPYING_TOOLS`: its lines, paragraphs and objects, a search, OCR, the accessibility tags, what a
    redaction covers, an image of a page, the addresses, headings, labels and tag texts other tools take from it), SelectText
    and RenderPage. **Applying the redactions** (`redact_apply`, `redact.apply`, alone or in a
    batch) waits for the person's click on Allow in the pane (craft-nora's `Decision::Confirm`, `CONFIRMED`): what is under
    the marks is gone for good once the document is saved; marking stays immediate. `doc` is always the active document. A batch holds
    50 commands at most. Results carry no path of the person's files. Observe: the text of the pages, the visible ones
    first, each under `Page n (current, visible):`, cut at 50,000 characters and 50 pages, the page count, the current
    page and the selection (no text of a document that forbids copying it). SelectText: the n-th occurrence, pages in
    order, as written, selected as the person selects text, its page brought into view. TypeText: into the form field
    whose editor is open (not while it has the keyboard: the person is typing there), else into a text box comment on the
    current page, in the first free place (never over the page's text, comments or fields), else at the top of the page,
    signed with the person's name; what it can't draw (`?`) is said in `warnings`. RenderPage: `render_preview`, 1,024 pixels on the longer side at scale 1. Save: the
    app's own Save. Nora's actions wait, in their order, while the person drags, resizes or holds a button, has a dialog,
    a prompt or the palette open, types in a text box that isn't the pane's, or types, draws or chooses in the document;
    the pane says so.
  - **A failed request leaves the document as it was**, its undo and redo history and its unsaved flag included
    (`Session::checkpoint` before, `Session::restore` on failure). **Undo** (the pane's button) takes back Nora's last
    change whole, by the undo steps it took, and only while the document is at the generation that change left it at; a
    reading, a save or a request put back keep it so, and once one change is undone the one before it, if nothing came
    between them, and only when the editor still keeps all its undo steps (`Document::undo_depth`). Otherwise it is
    refused and Nora's earlier changes are forgotten. An action that changed nothing
    answers `"changed": false`.
  - **The words** go through the interface's translations: every new string is in all 34 of our tables (`i18n/neoffice/<code>.rs`, tables read by
    `i18n/neoffice.rs` when craft-i18n has no row for a string; a row upstream's catalog gains wins; translated by a model,
    French reusing the wording of WordCraft's pane; the 12 catalogs upstream added in 0.11 to 0.13 and Persian, which 0.17 added, by Haiku on 2026-10-24 and 2026-11-02). "Nora" is a name and stays untranslated. A language upstream adds to `LANGUAGES` needs its table here too (`i18n/neoffice.rs` has a test that says so), or its Nora words show in English.
  - **The pane of 2026-11-05** (craft-libs `7bc770d`): the panel is the Neoffice design system's (paper, ink, Karla and Forum,
    Lucide icons, Nora's sphere) and draws its own head with the new-conversation and close buttons, so `pane` has no fill, no margin and
    no title row (the old `style()` is gone: the interface passes no colour). What Nora is doing is said in words (reading the PDF, looking
    through it, thinking, finishing up), an empty page greets with three ready requests, and the person can dictate: `nora_dictation`
    (an app field, off by default and in the desktop build) is set by the web build from `window.pdfcraftNoraDictation === true`, on the
    page or the page that frames the editor, and only then does the pane offer its microphone and let the call `nora.api.stt.transcribe`
    through to the host (beyond `CALLS`); the session is told the interface's language for it. Nora's queue is read on while the window is
    hidden (`pump_hidden`, called from `logic`; what the person left under way in the document, or a dialog, still holds her actions back).
    The cards stay unanswered (`cards_unanswered`). The new strings are in the French file only: the other languages show them in English.

- **Our product's name in our builds** (new file `crates/ui-egui/src/neoffice_brand.rs`, `brand.rs` until upstream took that name in 0.22; upstream's `brand.rs` re-exports it): `brand::name()` is
  `NEOFFICE_PRODUCT_NAME` when the build sets it (only the build step of `neoffice-web.yml`: `NeoPDF`), upstream's name
  otherwise, so upstream's builds and every test run are unchanged. `i18n::tr`, `tr_ctx` and `tr_id` pass their result
  through `brand::rebrand`, which swaps the whole word `PdfCraft` in every language without touching the catalogs (the
  Home page's welcome, About, the help texts); the labels of the links to upstream's web page and GitHub keep it. The
  window title and the page title (`sync_titles`), the About dialog's heading, the menus' own words (About, in the window's menu bar,
  `menus.rs`) and the browser print page's title call `brand::name()` (marked lines in `app.rs`, `i18n.rs`, `dialogs.rs`, `menus.rs` and
  `workflows/web_print.rs`). The page title is ours in `apps/pdfcraft-web/index.html`.
  Stored or compared names (storage folders, `pdfcraft:*` messages, the `pdfcraft` canvas, `ai.storyteller.*`) and the
  native app keep upstream's.

## Files that cannot carry a comment

| File | Why it is ours |
|---|---|
| `Cargo.lock` | Upstream's file, plus the Nora pane's dependencies: `craft-nora` and `craft-nora-ui` from `bvisible/craft-libs` (git, at the revision `Cargo.toml` pins), and the new edges of `pdfcraft-ui-egui` (to them and to `pdfcraft-automation`); upstream's lock has no `craft-web-host` for us to drop, since 0.19 it is the web build's bridge crate, which this fork does not use (`pdfcraft-web` has `craft-web-api` and `serde_json` of upstream's). At an upstream merge, take upstream's lock and let cargo add these back (`cargo metadata` resolves without building). `cargo deny` refuses `rustls` below 0.23.46 (RUSTSEC-2026-0349) and `rustls-webpki` below 0.103.16 (RUSTSEC-2026-0382): upstream's lock has both since 0.11; if a later one goes below, `cargo update -p rustls` / `-p rustls-webpki`. `crypto-bigint` 0.7.6 and `ctutils` 0.4.5 (RUSTSEC-2026-0387 and RUSTSEC-2026-0385, operations meant to be constant-time that were not; they reach `rsa` and the elliptic curves of `pdfcraft-sign`) were ours from 2026-10-24 and are upstream's own since 0.14; after a merge, `cargo update -p crypto-bigint -p ctutils` if upstream's lock is below again. |
