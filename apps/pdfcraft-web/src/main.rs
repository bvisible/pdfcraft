//! PdfCraft in the browser. Build: `cd apps/pdfcraft-web && trunk build --release`
//! (trunk generates the JS loader; no handwritten JS — plan/execution-plan.md §1).
//!
//! `?nora` opens the Nora assistant pane, connected with the page's session (`?nora=<origin>` is taken only for a
//! loopback stand-in from a loopback page); a page that makes Nora's calls itself offers
//! `window.pdfcraftNoraCall(path, body)` instead (see `nora`).
// //// Neoffice — the paragraph above is ours: upstream has no Nora pane.

#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]

// PLAN: apps/pdfcraft-web/Cargo.toml needs `craft = { workspace = true, features = ["host", "platform", "ui", "web-host"] }`; the manifest is not in this set's Files table.

// //// Neoffice — added module: the Nora pane's connection (a `fetch` with the page's own session, or the host's own call).
#[cfg(target_arch = "wasm32")]
mod nora;

// //// Neoffice — added module: a menu's Paste reads the browser's clipboard, and Ctrl+V takes a picture.
#[cfg(target_arch = "wasm32")]
mod clipboard;

#[cfg(any(target_arch = "wasm32", test))]
mod api;

#[cfg(target_arch = "wasm32")]
fn main() {
    use std::sync::Arc;

    use pdfcraft_ui_egui::{AppServices, PdfCraftApp};

    let options = eframe::WebOptions { renderer: eframe::Renderer::Glow, ..Default::default() };
    wasm_bindgen_futures::spawn_local(async move {
        let Some(canvas) = app_canvas() else { return };
        let started = eframe::WebRunner::new()
            .start(
                canvas,
                options,
                Box::new(|cc| {
                    // `settings::open()` is a store over `craft::settings::LocalStorageFiles` on wasm32, with the former PrintCraft key migrated.
                    let settings = pdfcraft_ui_egui::settings::open();
                    install_runtime(cc, startup_lang(settings.get().behavior.language.as_deref()))?;
                    let ctx = cc.egui_ctx.clone();
                    let wake = craft::host::Wake::new(move || ctx.request_repaint());
                    // Files to open: a `?file=` download, the embedding page's `pdfcraft:open`, a drop.
                    let (intake, opens) = craft::platform::open::FileIntake::new(wake.clone());
                    // Picks read the browser's files, holding at most `MAX_OPEN_BYTES` until they are taken; saves go
                    // through the browser's save picker or download.
                    let limits = craft::platform::browser_files::PickLimits {
                        pending_bytes: usize::try_from(host::MAX_OPEN_BYTES).unwrap_or(usize::MAX),
                        ..craft::platform::browser_files::PickLimits::DEFAULT
                    };
                    // //// Neoffice — no `page_saves(craft_web_host::files::page_save)`: this fork keeps its own bridge (`host.rs`),
                    // whose saves the app hands to the page itself (`host_save`, answered by `pdfcraft:saved`); a write that
                    // reaches the file service (an export) downloads, as upstream's does without a page.
                    let files = craft::platform::browser_files::BrowserFiles::new(move || wake.wake()).limits(limits);
                    let app_host = craft::host::Host::builder(pdfcraft_ui_egui::APP_INFO)
                        .files(Arc::new(files))
                        .i18n(pdfcraft_ui_egui::i18n::host_catalogs())
                        .build();
                    let mut app = PdfCraftApp::with_host(Arc::new(app_host), AppServices::system(&cc.egui_ctx, intake));
                    app.session = std::mem::take(&mut app.session).with_wall_clock(
                        || (js_sys::Date::now() / 1000.0).floor() as i64,
                        // JavaScript reports minutes west of UTC; the session uses seconds east.
                        || (-js_sys::Date::new_0().get_timezone_offset() * 60.0) as i64,
                    );
                    app.apply_settings(&settings.get());
                    app.attach_settings(settings);
                    // //// Neoffice — a menu's Paste reads the browser's clipboard (`clipboard.rs`); eframe's web runner drops the
                    // request, so it did nothing here.
                    clipboard::connect(&mut app, &cc.egui_ctx);
                    // //// Neoffice — a page that asks for Nora (`?nora`, read by name) gets the Nora pane, connected with the
                    // page's own session, and open whatever the settings saved, unless the person closed it on an earlier
                    // visit (remembered in the browser, nora_pane::open_as_remembered); a host that makes the calls itself
                    // (`window.pdfcraftNoraCall`, Neodesk) turns it on the same way.
                    if let Some(origin) = nora::requested().or_else(|| nora::offered().then(String::new)) {
                        nora::connect(&mut app, origin, cc.egui_ctx.clone());
                        pdfcraft_ui_egui::open_nora_pane_as_remembered(&mut app);
                    }
                    // `?file=<url>` opens a PDF from a URL (same-origin or CORS-enabled).
                    if let Some(url) = query_param("file") {
                        let opens = opens.clone();
                        let ctx = cc.egui_ctx.clone();
                        wasm_bindgen_futures::spawn_local(async move {
                            let name = url.rsplit('/').next().unwrap_or("document.pdf").split('?').next().unwrap_or("document.pdf").to_string();
                            match fetch_bytes(&url).await {
                                Ok(bytes) => opens.open_bytes(name, Arc::from(bytes)),
                                Err(e) => {
                                    eframe::web_sys::console::error_1(&format!("PdfCraft: could not fetch {url}: {e}").into());
                                    // Shown in the app too, not only in the console (#173).
                                    let text = pdfcraft_ui_egui::i18n::fmt(
                                        pdfcraft_ui_egui::i18n::t("Couldn't open {name}: {e}"),
                                        &[("name", &name), ("e", &e)],
                                    );
                                    let _ = craft::ui::notices::NoticeCenter::new().post(&ctx, &craft::ui::notices::PostedNotice::new(text), &[]);
                                }
                            }
                        });
                    }
                    // //// Neoffice — our builds show none of upstream's community links (Discord, its source on GitHub, its site), framed
                    // by a page or opened alone: the stand-alone build is public too (`/assets/suite/craft/pdfcraft/index.html`), and a
                    // tester found its Home page's Discord card there. Upstream shows them; before, only a hosting page hid them.
                    app.hide_community = true;
                    // //// Neoffice — `?host=parent`: a same-origin page embedding PdfCraft in an iframe passes files in and
                    // takes saves back over OUR bridge (`host.rs`), not upstream's `craft-web-host` one, which has no
                    // `pdfcraft:saved { name, ok, error }` (a save the page refused would show as stored), nor
                    // `data-host="page"`, which no page of ours uses.
                    if query_param("host").as_deref() == Some("parent")
                        && let Some(bridge) = host::Bridge::new()
                    {
                        // `?author=`: the host's name for the user signs their comments.
                        // //// Neoffice — upstream kept it "unless they chose a name in PdfCraft (the web default is "Guest")",
                        // but the settings saved in the browser hold the name a first `?author=` set: the next user of that
                        // browser, or the same user under a new name, kept signing as the first. The host knows who is
                        // signed in, so its name wins (WordCraft's bridge does the same).
                        if let Some(author) = query_param("author").map(|a| a.trim().to_string()).filter(|a| !a.is_empty()) {
                            app.comment_prefs.author = author.chars().take(200).collect();
                        }
                        // //// Neoffice — the parent's files go to the app's intake; its answers to a save (`pdfcraft:saved`) to
                        // `refused_saves`; the saves themselves to the page (`host_save`).
                        bridge.listen(opens.clone(), app.refused_saves.clone(), app.nora_file.clone(), cc.egui_ctx.clone());
                        app.host_save = Some(bridge.save_fn());
                        app.host_dirty = Some(bridge.dirty_fn());
                        // //// Neoffice — the page hears that a file it sent did not open, and shows its card over the Home page.
                        app.host_open_failed = Some(bridge.open_failed_fn());
                        // //// Neoffice — and it opens the documents: no Open, Recent or dropped document in the editor.
                        app.host_owns_documents = true;
                        bridge.post_ready();
                    } else if query_param("host").as_deref() == Some("parent") {
                        eframe::web_sys::console::warn_1(
                            &"PdfCraft: ?host=parent needs a framing page on the same origin; saves download instead".into(),
                        );
                    }
                    // `?control`: `window.pdfcraft`, the page's command API (`api`). Opt-in: the control
                    // channel keeps the accessibility tree of every frame.
                    if query_param("control").is_some() {
                        // //// Neoffice — never in a page that hosts the editor (`host_allows_page_api`): the page's one document is the
                        // host's to open, save and close, and this API runs any command and reads the screen. A hosting page gets no
                        // `window.pdfcraft`, and `attach_control` leaves the channel unserved there as well (test `tests/it/neoffice_hosting.rs`).
                        if app.host_allows_page_api() {
                            let (requests, receiver) = std::sync::mpsc::channel();
                            app.attach_control(craft::automation::ControlChannel::new(receiver));
                            api::install(requests);
                        } else {
                            eframe::web_sys::console::warn_1(&"PdfCraft: ?control is ignored: a page hosts the editor".into());
                        }
                    }
                    Ok(Box::new(app))
                }),
            )
            .await;
        if let Err(e) = started {
            eframe::web_sys::console::error_1(&e);
            // //// Neoffice — our bridge (`host.rs`), as above.
            if query_param("host").as_deref() == Some("parent")
                && let Some(bridge) = host::Bridge::new()
            {
                bridge.post_failed(&e.as_string().unwrap_or_else(|| format!("{e:?}")));
            }
        }
    });
}

/// The language the interface starts in: the saved preference, else the browser's.
#[cfg(target_arch = "wasm32")]
fn startup_lang(saved: Option<&str>) -> pdfcraft_ui_egui::i18n::Lang {
    use pdfcraft_ui_egui::i18n::{AUTO, Lang, normalize_pref};
    Lang::from_pref(saved.and_then(normalize_pref).unwrap_or(AUTO))
}

/// Installs the framework runtime on eframe's context, with the interface fonts of `lang`. Once
/// per context, before the app is built. The browser draws the page's frame and opens no OS
/// windows, so the spec names no frame and no app id.
#[cfg(target_arch = "wasm32")]
fn install_runtime(cc: &eframe::CreationContext<'_>, lang: pdfcraft_ui_egui::i18n::Lang) -> Result<(), String> {
    use craft::host::target::ShellInfo;
    use craft::ui::InstallSpec;
    let ctx = cc.egui_ctx.clone();
    let system = craft::ui::runtime::env::SystemReader::start(move || ctx.request_repaint());
    let spec = InstallSpec::new(ShellInfo::default(), std::sync::Arc::new(craft::window::system::SystemWindows)).system(system);
    craft::ui::shell::embed::install(&cc.egui_ctx, spec, &pdfcraft_ui_egui::fonts::ui_fonts(lang))
        .map(drop)
        .map_err(|error| format!("the runtime could not be installed: {error}"))
}

#[cfg(target_arch = "wasm32")]
fn query_param(key: &str) -> Option<String> {
    let search = web_sys::window()?.location().search().ok()?;
    web_sys::UrlSearchParams::new_with_str(&search).ok()?.get(key)
}

#[cfg(target_arch = "wasm32")]
async fn fetch_bytes(url: &str) -> Result<Vec<u8>, String> {
    use eframe::wasm_bindgen::JsCast;
    let window = web_sys::window().ok_or("no window")?;
    let resp = wasm_bindgen_futures::JsFuture::from(window.fetch_with_str(url)).await.map_err(|e| format!("{e:?}"))?;
    let resp: web_sys::Response = resp.dyn_into().map_err(|_| "not a response")?;
    if !resp.ok() {
        return Err(format!("HTTP {}", resp.status()));
    }
    let buf = wasm_bindgen_futures::JsFuture::from(resp.array_buffer().map_err(|e| format!("{e:?}"))?).await.map_err(|e| format!("{e:?}"))?;
    Ok(js_sys::Uint8Array::new(&buf).to_vec())
}

/// The app's canvas: the one element `index.html` and every embedding page must provide, with
/// the id the app looks up.
#[cfg(target_arch = "wasm32")]
fn app_canvas() -> Option<web_sys::HtmlCanvasElement> {
    use eframe::wasm_bindgen::JsCast;
    web_sys::window()?.document()?.get_element_by_id("pdfcraft").and_then(|e| e.dyn_into::<web_sys::HtmlCanvasElement>().ok())
}

// //// Neoffice — the `?host=parent` bridge is ours, in `host.rs`: upstream's (`craft-web-host`) has no `pdfcraft:saved { name, ok, error }`.
#[cfg(target_arch = "wasm32")]
mod host;

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    eprintln!("pdfcraft-web targets wasm32: run `trunk serve` or `trunk build --release` in apps/pdfcraft-web");
}
