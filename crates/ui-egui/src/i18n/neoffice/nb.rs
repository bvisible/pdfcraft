// //// Neoffice — added file (no upstream equivalent)
//! Norwegian Bokmål words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora er ikke tilgjengelig i denne versjonen ennå"),
    (
        "Nora is waiting for you to finish what you are doing in the document.",
        "Nora venter på at du skal bli ferdig med det du holder på med i dokumentet.",
    ),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Svar på dette kortet i Noras chat i Neoffice: NeoPDF kan ikke håndtere det ennå.",
    ),
    ("There is no document open for Nora to work in.", "Det er ikke noe åpent dokument for Nora å jobbe i."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` er avvist: Nora får ikke kjøre den."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "`{command}` kan ikke kjøres av Nora i NeoPDF: den fungerer bare via grensesnittet.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` finnes i flere verktøy ({tools}): oppgi hvilket som skal kjøres.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` er ikke en kommando i NeoPDF: command_list viser dem Nora kan kjøre.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` er avvist: parameterne er nestet for dypt."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "`{command}` er avvist: `{key}` ville nådd en fil på datamaskinen."),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "`{command}` er avvist: `{key}` er et passord, som bare du skriver inn.",
    ),
    ("The parameters of `{command}` must be an object.", "Parameterne til `{command}` må være et objekt."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora jobber i dokumentet som er åpent i dette vinduet: `doc` peker på et annet dokument.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` mislyktes uventet ({error}); dokumentet ble ikke endret.",
    ),
    ("Commands in one batch: {count} at most.", "Kommandoer i én gruppe: høyst {count}."),
    ("`{command}` failed: {error}", "`{command}` mislyktes: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Forekomster av «{text}» i dokumentet: {count} (ikke {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "«{text}» finnes ikke på de første {pages} sidene i dokumentet."),
    ("“{text}” is not in the document.", "«{text}» finnes ikke i dokumentet."),
    ("There is no text to type.", "Det er ingen tekst å skrive."),
    ("There is no page {page}: the last page is {count}.", "Det finnes ingen side {page}: siste side er {count}."),
    ("{name} was not saved: {why}", "{name} ble ikke lagret: {why}"),
    ("Nora has nothing left to undo.", "Nora har ikke noe mer å angre."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Dokumentet er endret siden Noras siste endring: bruk Angre i editoren i stedet.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Angre mislyktes på trinn {step} av {count}: {error}"),
    ("New conversation", "Ny samtale"),
    ("Undo the last change Nora made to the document", "Angre den siste endringen Nora gjorde i dokumentet"),
    ("Ask Nora…", "Spør Nora…"),
    ("Send", "Send"),
    ("Nora is working…", "Nora jobber…"),
    ("Ask Nora to read, summarize, fill in or annotate your document.", "Be Nora lese, oppsummere, fylle ut eller annotere dokumentet ditt."),
    ("Nora wants to:", "Nora vil:"),
    ("Refuse", "Avslå"),
    ("Read the document", "Les dokumentet"),
    ("Run {command}", "Kjør {command}"),
    ("Run several commands ({count})", "Kjør flere kommandoer ({count})"),
    ("Select “{text}”", "Velg «{text}»"),
    ("Type “{text}”", "Skriv «{text}»"),
    ("Look at page {page}", "Se på side {page}"),
    ("Save the document", "Lagre dokumentet"),
    ("Undo the last change", "Angre den siste endringen"),
    ("Assistant", "Assistent"),
    ("Show the Nora assistant pane (experimental)", "Vis Nora-assistentpanelet (eksperimentelt)"),
    ("Nora assistant", "Nora-assistent"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "`{command}` er avvist: signaturen og initialene dine er det bare du som legger til.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` er avvist: dokumentets sikkerhet forbyr kopiering av teksten.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Noras endring er for gammel til å angres helt: bruk Angre i editoren i stedet.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Stopp"),
    ("Stopped.", "Stoppet."),
    ("Nora did not answer in time.", "Nora svarte ikke i tide."),
    ("Nora could not be reached. Check the connection and try again.", "Nora kunne ikke nås. Sjekk tilkoblingen og prøv igjen."),
    ("Your session has expired. Sign in again.", "Økten din har utløpt. Logg inn på nytt."),
    ("The server could not answer (error {status}). Try again in a moment.", "Serveren kunne ikke svare (feil {status}). Prøv igjen om litt."),
    ("Nora's answer could not be read.", "Noras svar kunne ikke leses."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "Denne fanen var i bakgrunnen: Nora kunne ikke utføre noe i dokumentet."),
    ("Resume", "Fortsett"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Ingenting ble gjort i dokumentet: Nora kunne ikke utføre det i tide. Spør igjen hvis du fortsatt trenger det.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Ikke alt ble gjort: en del av det kunne ikke kjøres i dokumentet i tide.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Spør Nora"),
    ("Nora, the Neoffice assistant", "Nora, Neoffice-assistenten"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Velg et merkeverktøy, eller skriv i boksen over."),
    ("Resolve", "Merk som løst"),
    ("Reopen", "Åpne igjen"),
    ("Sort by: {sort}", "Sorter etter: {sort}"),
    ("Last Opened", "Sist åpnet"),
    ("Created", "Opprettet"),
    ("Files you open show here.", "Filene du åpner vises her."),
    ("Search commands", "Søk i kommandoer"),
    ("Search commands, tools and panels…", "Søk i kommandoer, verktøy og paneler…"),
    ("Commands", "Kommandoer"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ naviger  Enter kjør  Esc lukk"),
    ("Add tab to group", "Legg fane til gruppe"),
    ("Add tab to new group", "Legg fane til ny gruppe"),
    ("Close group", "Lukk gruppe"),
    ("Duplicate tab", "Dupliser fane"),
    ("Files you open in PdfCraft appear here", "Filene du åpner i PdfCraft, vises her"),
    ("Group name", "Gruppenavn"),
    ("Move to another group", "Flytt til en annen gruppe"),
    ("New group", "Ny gruppe"),
    ("New tab in group", "Ny fane i gruppe"),
    ("Pin tab", "Fest fane"),
    ("Remove from group", "Fjern fra gruppe"),
    ("Split view documents", "Dokumenter i delt visning"),
    ("Tab group", "Fanegruppe"),
    ("Unpin tab", "Løsne fane"),
    ("{name} (pinned)", "{name} (festet)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: klikk for å skjule, høyreklikk for å redigere"),
    ("{name}: Click to expand", "{name}: klikk for å vise"),
    ("This document contains 1 interactive form field.", "Dette dokumentet inneholder ett interaktivt skjemafelt."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Fullskjermmodus med menylinje"),
    ("Calculating…", "Beregner…"),
    ("Space usage is unavailable for this file.", "Plassbruk er ikke tilgjengelig for denne filen."),
    ("My stamps", "Mine stempler"),
    ("Show/Hide", "Vis/skjul"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Dette dokumentet er delt med deg for lesing: du kan lese det, søke i det og kopiere det, men ikke endre det.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Opprett innkjøpsfaktura"),
    ("Make an expense claim", "Lag et utgiftskrav"),
    ("File it with a customer or a project", "Arkiver hos en kunde eller et prosjekt"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Lim inn med Ctrl+V (⌘V på Mac): nettleseren tillot ikke at editoren leste utklippstavlen.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Bildet ble ikke kopiert: nettleseren tillot ikke at editoren skrev til utklippstavlen.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Ingen PDF ble opprettet: nettleseren tillot ikke at editoren leste utklippstavlen.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Velg tekst, bilde eller kommentar for å kopiere"),
    ("Copying isn't available while preparing a form", "Kopiering er ikke tilgjengelig mens et skjema klargjøres"),
];
