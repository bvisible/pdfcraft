// //// Neoffice — added file (no upstream equivalent)
//! Hungarian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora ebben a verzióban még nem érhető el"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora arra vár, hogy befejezd, amit éppen csinálsz a dokumentumban."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Válaszoljon erre a kártyára a Nora csevegőjében a Neoffice-ben: a NeoPDF még nem tudja kezelni.",
    ),
    ("There is no document open for Nora to work in.", "Nincs megnyitott dokumentum, amelyben Nora dolgozhatna."),
    ("`{command}` is refused: Nora may not run it.", "A(z) `{command}` parancs elutasítva: Nora nem futtathatja."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "A(z) `{command}` parancsot Nora nem futtathatja a NeoPDF-ben: csak a felületen keresztül működik.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "A(z) `{command}` több eszközhöz is tartozik ({tools}): meg kell adni, melyiket kell futtatni.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "A(z) `{command}` nem a NeoPDF parancsa: a command_list azokat sorolja fel, amelyeket Nora futtathat.",
    ),
    (
        "`{command}` is refused: its parameters are nested too deeply.",
        "A(z) `{command}` parancs elutasítva: a paraméterei túl mélyen vannak egymásba ágyazva.",
    ),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "A(z) `{command}` parancs elutasítva: a `{key}` a számítógép egy fájljához férne hozzá.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "A(z) `{command}` parancs elutasítva: a `{key}` jelszó, amelyet csak te adhatsz meg.",
    ),
    ("The parameters of `{command}` must be an object.", "A(z) `{command}` paramétereinek objektumnak kell lennie."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora az ebben az ablakban megnyitott dokumentumban dolgozik: a `doc` egy másikat nevez meg.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "A(z) `{command}` váratlanul meghiúsult ({error}); a dokumentum nem változott.",
    ),
    ("Commands in one batch: {count} at most.", "Egy kötegben futtatható parancsok: legfeljebb {count}."),
    ("`{command}` failed: {error}", "A(z) `{command}` meghiúsult: {error}"),
    (
        "Occurrences of “{text}” in the document: {count} (not {occurrence}).",
        "„{text}” előfordulásainak száma a dokumentumban: {count} (nem {occurrence}).",
    ),
    ("“{text}” is not in the first {pages} pages of the document.", "„{text}” nincs a dokumentum első {pages} oldalán."),
    ("“{text}” is not in the document.", "„{text}” nincs a dokumentumban."),
    ("There is no text to type.", "Nincs beírandó szöveg."),
    ("There is no page {page}: the last page is {count}.", "Nincs {page}. oldal: az utolsó oldal a(z) {count}. oldal."),
    ("{name} was not saved: {why}", "A(z) {name} nem lett mentve: {why}"),
    ("Nora has nothing left to undo.", "Nora-nak már nincs visszavonható módosítása."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "A dokumentum Nora utolsó módosítása óta megváltozott: használd inkább a szerkesztőben a Visszavonást.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "A visszavonás a(z) {step}. lépésnél meghiúsult ({count} lépésből): {error}"),
    ("New conversation", "Új beszélgetés"),
    ("Undo the last change Nora made to the document", "Nora utolsó, a dokumentumon végzett módosításának visszavonása"),
    ("Ask Nora…", "Írj Nora-nak…"),
    ("Send", "Küldés"),
    ("Nora is working…", "Nora dolgozik…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Kérd meg Nora-t, hogy olvassa el, foglalja össze, töltse ki vagy jegyzetekkel lássa el a dokumentumodat.",
    ),
    ("Nora wants to:", "Nora engedélyt kér a következőkre:"),
    ("Refuse", "Elutasítás"),
    ("Read the document", "A dokumentum olvasása"),
    ("Run {command}", "A(z) {command} futtatása"),
    ("Run several commands ({count})", "Több parancs futtatása ({count})"),
    ("Select “{text}”", "„{text}” kijelölése"),
    ("Type “{text}”", "„{text}” beírása"),
    ("Look at page {page}", "{page}. oldal megtekintése"),
    ("Save the document", "A dokumentum mentése"),
    ("Undo the last change", "Az utolsó módosítás visszavonása"),
    ("Assistant", "Asszisztens"),
    ("Show the Nora assistant pane (experimental)", "A Nora-asszisztens panel megjelenítése (kísérleti)"),
    ("Nora assistant", "Nora-asszisztens"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "A(z) `{command}` parancs elutasítva: az aláírásodat és monogramodat csak te adhatod hozzá.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "A(z) `{command}` parancs elutasítva: a dokumentum biztonsági beállításai tiltják a szövegének a másolását.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Nora módosítása túl régi ahhoz, hogy egészében visszavonható legyen: használd inkább a szerkesztőben a Visszavonást.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Leállítás"),
    ("Stopped.", "Leállítva."),
    ("Nora did not answer in time.", "Nora nem válaszolt időben."),
    ("Nora could not be reached. Check the connection and try again.", "Nora nem érhető el. Ellenőrizze a kapcsolatot, majd próbálja újra."),
    ("Your session has expired. Sign in again.", "A munkamenet lejárt. Jelentkezzen be újra."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "A kiszolgáló nem tudott válaszolni (hiba: {status}). Próbálja újra néhány perc múlva.",
    ),
    ("Nora's answer could not be read.", "Nora válaszát nem sikerült értelmezni."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    (
        "This tab was in the background: Nora could not act in the document.",
        "Ez a lap a háttérben volt: Nora nem tudott műveletet végrehajtani a dokumentumban.",
    ),
    ("Resume", "Folytatás"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "A dokumentumban semmi sem történt: Nora nem tudott időben műveletet végrehajtani. Ha továbbra is szükség van rá, kérdezze újra.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Nem minden készült el: egy része nem futhatott le időben a dokumentumban.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Kérdezze Norát"),
    ("Nora, the Neoffice assistant", "Nora, a Neoffice asszisztense"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Válasszon jegyzetelőeszközt, vagy írjon fent."),
    ("Resolve", "Megoldottnak jelölés"),
    ("Reopen", "Újranyitás"),
    ("Sort by: {sort}", "Rendezés: {sort}"),
    ("Last Opened", "Utoljára megnyitva"),
    ("Created", "Létrehozva"),
    ("Files you open show here.", "Az Ön által megnyitott fájlok itt jelennek meg."),
    ("Search commands", "Parancsok keresése"),
    ("Search commands, tools and panels…", "Parancsok, eszközök és panelek keresése…"),
    ("Commands", "Parancsok"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ léptetés  Enter futtatás  Esc bezárás"),
    ("Add tab to group", "Lap hozzáadása csoporthoz"),
    ("Add tab to new group", "Lap hozzáadása új csoporthoz"),
    ("Close group", "Csoport bezárása"),
    ("Duplicate tab", "Lap duplikálása"),
    ("Files you open in PdfCraft appear here", "A PdfCraftban megnyitott fájlok itt jelennek meg"),
    ("Group name", "Csoport neve"),
    ("Move to another group", "Áthelyezés másik csoportba"),
    ("New group", "Új csoport"),
    ("New tab in group", "Új lap a csoportban"),
    ("Pin tab", "Lap rögzítése"),
    ("Remove from group", "Eltávolítás a csoportból"),
    ("Split view documents", "Osztott nézetű dokumentumok"),
    ("Tab group", "Lapcsoport"),
    ("Unpin tab", "Lap rögzítésének feloldása"),
    ("{name} (pinned)", "{name} (rögzítve)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: kattintson az összecsukáshoz, jobb gombbal a szerkesztéshez"),
    ("{name}: Click to expand", "{name}: kattintson a kibontáshoz"),
    ("This document contains 1 interactive form field.", "Ez a dokumentum 1 interaktív űrlapmezőt tartalmaz."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Teljes képernyő menüsorral"),
    ("Calculating…", "Számítás…"),
    ("Space usage is unavailable for this file.", "A helyfoglalás ehhez a fájlhoz nem érhető el."),
    ("My stamps", "Saját bélyegzőim"),
    ("Show/Hide", "Megjelenítés/elrejtés"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Ez a dokumentum csak megtekintésre van megosztva veled: olvashatod, kereshetsz benne és másolhatod, de nem módosíthatod.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Beszerzési számla létrehozása"),
    ("Make an expense claim", "Költségelszámolás készítése"),
    ("File it with a customer or a project", "Iktatás ügyfélhez vagy projekthez"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Illessze be a Ctrl+V (Macen ⌘V) billentyűkkel: a böngésző nem engedte a szerkesztőnek olvasni a vágólapot.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "A kép másolása nem sikerült: a böngésző nem engedte a szerkesztőnek írni a vágólapra.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Nem jött létre PDF: a böngésző nem engedte a szerkesztőnek olvasni a vágólapot.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Jelöljön ki szöveget, képet vagy megjegyzést a másoláshoz"),
    ("Copying isn't available while preparing a form", "Űrlap előkészítése közben nem használható a másolás"),
];
