// //// Neoffice — added file (no upstream equivalent)
//! Italian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora non è ancora disponibile in questa versione"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora attende che tu finisca ciò che stai facendo nel documento."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Risponda a questa scheda nella chat di Nora in Neoffice: NeoPDF non è ancora in grado di gestirla.",
    ),
    ("There is no document open for Nora to work in.", "Non c'è nessun documento aperto in cui Nora possa lavorare."),
    ("`{command}` is refused: Nora may not run it.", "Il comando `{command}` è rifiutato: Nora non ha il permesso di eseguirlo."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Il comando `{command}` non può essere eseguito da Nora in NeoPDF: funziona solo tramite l'interfaccia.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Il comando `{command}` è disponibile in più strumenti ({tools}): indica quello da eseguire.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` non è un comando di NeoPDF: command_list elenca quelli che Nora può eseguire.",
    ),
    (
        "`{command}` is refused: its parameters are nested too deeply.",
        "Il comando `{command}` è rifiutato: i suoi parametri sono annidati troppo in profondità.",
    ),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Il comando `{command}` è rifiutato: `{key}` raggiungerebbe un file del computer.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Il comando `{command}` è rifiutato: `{key}` è una password, che inserisci solo tu.",
    ),
    ("The parameters of `{command}` must be an object.", "I parametri di `{command}` devono essere un oggetto."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora lavora nel documento aperto in questa finestra: `doc` indica un altro documento.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Il comando `{command}` non è riuscito in modo imprevisto ({error}); il documento non è stato modificato.",
    ),
    ("Commands in one batch: {count} at most.", "Comandi in un solo lotto: al massimo {count}."),
    ("`{command}` failed: {error}", "Il comando `{command}` non è riuscito: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Occorrenze di «{text}» nel documento: {count} (non {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "«{text}» non si trova nelle prime {pages} pagine del documento."),
    ("“{text}” is not in the document.", "«{text}» non si trova nel documento."),
    ("There is no text to type.", "Non c'è alcun testo da digitare."),
    ("There is no page {page}: the last page is {count}.", "Non esiste la pagina {page}: l'ultima è la pagina {count}."),
    ("{name} was not saved: {why}", "Il file {name} non è stato salvato: {why}"),
    ("Nora has nothing left to undo.", "Nora non ha più nulla da annullare."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Il documento è stato modificato dopo l'ultima modifica di Nora: usa invece Annulla nell'editor.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Annullamento non riuscito al passo {step} di {count}: {error}"),
    ("New conversation", "Nuova conversazione"),
    ("Undo the last change Nora made to the document", "Annulla l'ultima modifica fatta da Nora nel documento"),
    ("Ask Nora…", "Chiedi a Nora…"),
    ("Send", "Invia"),
    ("Nora is working…", "Nora sta lavorando…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Chiedi a Nora di leggere, riassumere, compilare o annotare il tuo documento.",
    ),
    ("Nora wants to:", "Nora vuole:"),
    ("Refuse", "Rifiuta"),
    ("Read the document", "Leggere il documento"),
    ("Run {command}", "Eseguire {command}"),
    ("Run several commands ({count})", "Eseguire più comandi ({count})"),
    ("Select “{text}”", "Selezionare «{text}»"),
    ("Type “{text}”", "Digitare «{text}»"),
    ("Look at page {page}", "Consultare la pagina {page}"),
    ("Save the document", "Salvare il documento"),
    ("Undo the last change", "Annullare l'ultima modifica"),
    ("Assistant", "Assistente"),
    ("Show the Nora assistant pane (experimental)", "Mostra il pannello dell'assistente Nora (sperimentale)"),
    ("Nora assistant", "Assistente Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Il comando `{command}` è rifiutato: solo tu puoi aggiungere la tua firma e le tue iniziali.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Il comando `{command}` è rifiutato: le impostazioni di sicurezza di questo documento vietano di copiarne il testo.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "La modifica di Nora è troppo vecchia per essere annullata per intero: usa invece Annulla nell'editor.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Interrompi"),
    ("Stopped.", "Interrotto."),
    ("Nora did not answer in time.", "Nora non ha risposto in tempo."),
    ("Nora could not be reached. Check the connection and try again.", "Nora non è raggiungibile. Controlli la connessione e riprovi."),
    ("Your session has expired. Sign in again.", "La sessione è scaduta. Acceda di nuovo."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Il server non ha potuto rispondere (errore {status}). Riprovi tra poco.",
    ),
    ("Nora's answer could not be read.", "Non è stato possibile leggere la risposta di Nora."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    (
        "This tab was in the background: Nora could not act in the document.",
        "Questa scheda era in secondo piano: Nora non ha potuto agire nel documento.",
    ),
    ("Resume", "Riprendi"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Nel documento non è stato fatto nulla: Nora non ha potuto agire in tempo. Richiedi di nuovo se ti serve ancora.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Non tutto è stato fatto: una parte non ha potuto essere eseguita nel documento in tempo.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Chiedi a Nora"),
    ("Nora, the Neoffice assistant", "Nora, l'assistente Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Scegli uno strumento di annotazione o scrivi qui sopra."),
    ("Resolve", "Risolvi"),
    ("Reopen", "Riapri"),
    ("Sort by: {sort}", "Ordina per: {sort}"),
    ("Last Opened", "Ultima apertura"),
    ("Created", "Creazione"),
    ("Files you open show here.", "I file aperti vengono visualizzati qui."),
    ("Search commands", "Cerca comandi"),
    ("Search commands, tools and panels…", "Cerca comandi, strumenti e pannelli…"),
    ("Commands", "Comandi"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ naviga  Invio esegui  Esc chiudi"),
    ("Add tab to group", "Aggiungi scheda al gruppo"),
    ("Add tab to new group", "Aggiungi scheda a un nuovo gruppo"),
    ("Close group", "Chiudi gruppo"),
    ("Duplicate tab", "Duplica scheda"),
    ("Files you open in PdfCraft appear here", "I file aperti in PdfCraft appaiono qui"),
    ("Group name", "Nome gruppo"),
    ("Move to another group", "Sposta in un altro gruppo"),
    ("New group", "Nuovo gruppo"),
    ("New tab in group", "Nuova scheda nel gruppo"),
    ("Pin tab", "Fissa scheda"),
    ("Remove from group", "Rimuovi dal gruppo"),
    ("Split view documents", "Documenti in visualizzazione divisa"),
    ("Tab group", "Gruppo di schede"),
    ("Unpin tab", "Rimuovi fissaggio scheda"),
    ("{name} (pinned)", "{name} (fissata)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: clic per comprimere, clic destro per modificare"),
    ("{name}: Click to expand", "{name}: clic per espandere"),
    ("This document contains 1 interactive form field.", "Questo documento contiene 1 campo modulo interattivo."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Modalità schermo intero con barra dei menu"),
    ("Calculating…", "Calcolo in corso…"),
    ("Space usage is unavailable for this file.", "L’utilizzo dello spazio non è disponibile per questo file."),
    ("My stamps", "I miei timbri"),
    ("Show/Hide", "Mostra/nascondi"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Questo documento è condiviso con te solo in visualizzazione: puoi leggerlo, cercarci dentro e copiarlo, ma non modificarlo.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Crea la fattura d'acquisto"),
    ("Make an expense claim", "Crea una nota spese"),
    ("File it with a customer or a project", "Archivia presso un cliente o un progetto"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Incolli con Ctrl+V (⌘V su Mac): il browser non ha consentito all'editor di leggere gli appunti.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "L'immagine non è stata copiata: il browser non ha consentito all'editor di scrivere negli appunti.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Nessun PDF è stato creato: il browser non ha consentito all'editor di leggere gli appunti.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Selezionare del testo, un'immagine o un commento da copiare"),
    ("Copying isn't available while preparing a form", "La copia non è disponibile durante la preparazione di un modulo"),
];
