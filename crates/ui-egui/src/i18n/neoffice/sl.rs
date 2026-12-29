// //// Neoffice — added file (no upstream equivalent)
//! Slovenian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora še ni na voljo v tej različici"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora čaka, da dokončate, kar počnete v dokumentu."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Na to kartico odgovorite v klepetu Nora v Neoffice: NeoPDF je še ne zna obdelati.",
    ),
    ("There is no document open for Nora to work in.", "Ni odprtega dokumenta, v katerem lahko deluje Nora."),
    ("`{command}` is refused: Nora may not run it.", "Ukaz `{command}` je zavrnjen: Nora ga ne sme zagnati."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Ukaz `{command}` v NeoPDF Nora ne more zagnati: deluje le prek vmesnika.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Ukaz `{command}` obdeluje več orodij ({tools}): izberite, katero naj se zažene.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` ni ukaz programa NeoPDF: command_list navaja ukaze, ki jih Nora lahko zažene.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "Ukaz `{command}` je zavrnjen: njegovi parametri so preveč globoko gnezdeni."),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Ukaz `{command}` je zavrnjen: prek `{key}` bi se prišlo do datoteke v računalniku.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Ukaz `{command}` je zavrnjen: `{key}` je geslo, ki ga vnesete samo vi.",
    ),
    ("The parameters of `{command}` must be an object.", "Parametri ukaza `{command}` morajo biti objekt."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora dela v dokumentu, odprtem v tem oknu: `doc` označuje drug dokument.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Ukaz `{command}` je nepričakovano spodletel ({error}); dokument ni bil spremenjen.",
    ),
    ("Commands in one batch: {count} at most.", "Ukazi v enem paketu: največ {count}."),
    ("`{command}` failed: {error}", "Ukaz `{command}` ni uspel: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Pojavitve „{text}“ v dokumentu: {count} (ne {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "V prvih {pages} straneh dokumenta ni „{text}“."),
    ("“{text}” is not in the document.", "V dokumentu ni „{text}“."),
    ("There is no text to type.", "Ni besedila za vnos."),
    ("There is no page {page}: the last page is {count}.", "Strani {page} ni. Zadnja stran: {count}."),
    ("{name} was not saved: {why}", "Datoteka {name} ni bila shranjena: {why}"),
    ("Nora has nothing left to undo.", "Nora nima več česa razveljaviti."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Dokument se je spremenil od zadnje spremembe, ki jo je naredila Nora: namesto tega uporabite gumb Razveljavi v urejevalniku.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Razveljavitev ni uspela na koraku {step} od {count}: {error}"),
    ("New conversation", "Nov pogovor"),
    ("Undo the last change Nora made to the document", "Razveljavi zadnjo spremembo, ki jo je Nora naredila v dokumentu"),
    ("Ask Nora…", "Vprašajte pomočnika Nora…"),
    ("Send", "Pošlji"),
    ("Nora is working…", "Nora dela…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Prosite pomočnika Nora, naj prebere, povzame, izpolni ali doda opombe k dokumentu.",
    ),
    ("Nora wants to:", "Nora želi:"),
    ("Refuse", "Zavrni"),
    ("Read the document", "Preberi dokument"),
    ("Run {command}", "Zaženi {command}"),
    ("Run several commands ({count})", "Zaženi več ukazov ({count})"),
    ("Select “{text}”", "Izberi „{text}“"),
    ("Type “{text}”", "Vnesi „{text}“"),
    ("Look at page {page}", "Poglej stran {page}"),
    ("Save the document", "Shrani dokument"),
    ("Undo the last change", "Razveljavi zadnjo spremembo"),
    ("Assistant", "Pomočnik"),
    ("Show the Nora assistant pane (experimental)", "Pokaži podokno pomočnika Nora (eksperimentalno)"),
    ("Nora assistant", "Pomočnik Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Ukaz `{command}` je zavrnjen: svoj podpis in svoje začetnice lahko dodate samo vi.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Ukaz `{command}` je zavrnjen: varnostne nastavitve tega dokumenta prepovedujejo kopiranje njegovega besedila.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Sprememba, ki jo je naredila Nora, je prestara, da bi jo bilo mogoče v celoti razveljaviti: namesto tega uporabite gumb Razveljavi v urejevalniku.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Ustavi"),
    ("Stopped.", "Ustavljeno."),
    ("Nora did not answer in time.", "Nora ni odgovorila pravočasno."),
    (
        "Nora could not be reached. Check the connection and try again.",
        "Ni bilo mogoče vzpostaviti povezave z Nora. Preverite povezavo in poskusite znova.",
    ),
    ("Your session has expired. Sign in again.", "Vaša seja je potekla. Prijavite se znova."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Strežnik ni mogel odgovoriti (napaka {status}). Poskusite znova čez trenutek.",
    ),
    ("Nora's answer could not be read.", "Nora odgovora ni bilo mogoče prebrati."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "Ta zavihek je bil v ozadju: Nora ni mogla ukrepati v dokumentu."),
    ("Resume", "Nadaljuj"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "V dokumentu ni bilo nič narejeno: Nora ni mogla pravočasno ukrepati. Vprašajte znova, če še potrebujete.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Ni bilo vse narejeno: del tega v dokumentu ni mogel teči pravočasno.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Vprašajte Noro"),
    ("Nora, the Neoffice assistant", "Nora, asistentka Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Izberite orodje za označevanje ali vnesite besedilo zgoraj."),
    ("Resolve", "Označi kot rešeno"),
    ("Reopen", "Znova odpri"),
    ("Sort by: {sort}", "Razvrsti po: {sort}"),
    ("Last Opened", "Nazadnje odprto"),
    ("Created", "Ustvarjeno"),
    ("Files you open show here.", "Tukaj so prikazane datoteke, ki jih odprete."),
    ("Search commands", "Iskanje ukazov"),
    ("Search commands, tools and panels…", "Iščite ukaze, orodja in plošče…"),
    ("Commands", "Ukazi"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ krmarjenje  Enter zaženi  Esc zapri"),
    ("Add tab to group", "Dodaj zavihek v skupino"),
    ("Add tab to new group", "Dodaj zavihek v novo skupino"),
    ("Close group", "Zapri skupino"),
    ("Duplicate tab", "Podvoji zavihek"),
    ("Files you open in PdfCraft appear here", "Datoteke, ki jih odprete v PdfCraft, so prikazane tukaj"),
    ("Group name", "Ime skupine"),
    ("Move to another group", "Premakni v drugo skupino"),
    ("New group", "Nova skupina"),
    ("New tab in group", "Nov zavihek v skupini"),
    ("Pin tab", "Pripni zavihek"),
    ("Remove from group", "Odstrani iz skupine"),
    ("Split view documents", "Dokumenta v razdeljenem pogledu"),
    ("Tab group", "Skupina zavihkov"),
    ("Unpin tab", "Odpni zavihek"),
    ("{name} (pinned)", "{name} (pripeto)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: kliknite za strnitev, z desno tipko za urejanje"),
    ("{name}: Click to expand", "{name}: kliknite za razširitev"),
    ("This document contains 1 interactive form field.", "Ta dokument vsebuje eno interaktivno polje obrazca."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Celozaslonski način z menijsko vrstico"),
    ("Calculating…", "Izračunavanje…"),
    ("Space usage is unavailable for this file.", "Poraba prostora za to datoteko ni na voljo."),
    ("My stamps", "Moji žigi"),
    ("Show/Hide", "Pokaži/skrij"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Ta dokument je z vami deljen samo za ogled: lahko ga berete, iščete po njem in kopirate, ne morete pa ga spreminjati.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Ustvari nakupni račun"),
    ("Make an expense claim", "Ustvari stroškovno poročilo"),
    ("File it with a customer or a project", "Shrani h kupcu ali projektu"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Prilepite s Ctrl+V (⌘V na Macu): brskalnik urejevalniku ni dovolil brati odložišča.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Slika ni bila kopirana: brskalnik urejevalniku ni dovolil pisati v odložišče.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "PDF ni bil ustvarjen: brskalnik urejevalniku ni dovolil brati odložišča.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Izberite besedilo, sliko ali komentar za kopiranje"),
    ("Copying isn't available while preparing a form", "Kopiranje ni na voljo med pripravo obrazca"),
];
