// //// Neoffice — added file (no upstream equivalent)
//! Lithuanian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora šioje versijoje dar nėra prieinama"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora laukia, kol baigsite tai, ką darote dokumente."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Atsakykite į šią kortelę Nora pokalbyje Neoffice: NeoPDF dar negali to apdoroti.",
    ),
    ("There is no document open for Nora to work in.", "Nėra atverto dokumento, kuriame Nora galėtų dirbti."),
    ("`{command}` is refused: Nora may not run it.", "Komanda `{command}` atmesta: Nora jos vykdyti negali."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Komanda `{command}` NeoPDF programoje negali būti vykdoma Nora: ji veikia tik per sąsają.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Komandą `{command}` apdoroja keli įrankiai ({tools}): nurodykite, kurį iš jų paleisti.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` nėra NeoPDF komanda: command_list nurodo komandas, kurias Nora gali vykdyti.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "Komanda `{command}` atmesta: jos parametrai įdėti pernelyg giliai."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "Komanda `{command}` atmesta: `{key}` pasiektų failą kompiuteryje."),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Komanda `{command}` atmesta: `{key}` yra slaptažodis, kurį įvedate tik jūs.",
    ),
    ("The parameters of `{command}` must be an object.", "Komandos `{command}` parametrai turi būti objektas."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora dirba su dokumentu, atvertu šiame lange: `doc` nurodo kitą dokumentą.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Komanda `{command}` netikėtai nepavyko ({error}); dokumentas nebuvo pakeistas.",
    ),
    ("Commands in one batch: {count} at most.", "Komandų vienoje partijoje: daugiausia {count}."),
    ("`{command}` failed: {error}", "Komanda `{command}` nepavyko: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "„{text}“ pasitaikymai dokumente: {count} (ne {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "„{text}“ nėra pirmuosiuose {pages} dokumento puslapių."),
    ("“{text}” is not in the document.", "„{text}“ dokumente nėra."),
    ("There is no text to type.", "Nėra teksto įvedimui."),
    ("There is no page {page}: the last page is {count}.", "Puslapio {page} nėra. Paskutinis puslapis: {count}."),
    ("{name} was not saved: {why}", "Nepavyko įrašyti failo {name}: {why}"),
    ("Nora has nothing left to undo.", "Nora nebeturi ką anuliuoti."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Dokumentas pasikeitė po paskutinio asistento Nora pakeitimo: vietoj to naudokite redaktoriaus mygtuką Anuliuoti.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Anuliavimas nepavyko žingsnyje {step} iš {count}: {error}"),
    ("New conversation", "Naujas pokalbis"),
    ("Undo the last change Nora made to the document", "Anuliuoti paskutinį dokumento pakeitimą, kurį atliko Nora"),
    ("Ask Nora…", "Klauskite asistento Nora…"),
    ("Send", "Siųsti"),
    ("Nora is working…", "Nora dirba…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Paprašykite asistento Nora perskaityti, apibendrinti, užpildyti arba pažymėti jūsų dokumentą.",
    ),
    ("Nora wants to:", "Nora nori:"),
    ("Refuse", "Atmesti"),
    ("Read the document", "Perskaityti dokumentą"),
    ("Run {command}", "Vykdyti {command}"),
    ("Run several commands ({count})", "Vykdyti kelias komandas ({count})"),
    ("Select “{text}”", "Pasirinkti „{text}“"),
    ("Type “{text}”", "Įvesti „{text}“"),
    ("Look at page {page}", "Peržiūrėti puslapį {page}"),
    ("Save the document", "Įrašyti dokumentą"),
    ("Undo the last change", "Anuliuoti paskutinį pakeitimą"),
    ("Assistant", "Asistentas"),
    ("Show the Nora assistant pane (experimental)", "Rodyti asistento Nora skydelį (eksperimentinis)"),
    ("Nora assistant", "Asistentas Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Komanda `{command}` atmesta: jūsų parašą ir inicialus galite pridėti tik jūs patys.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Komanda `{command}` atmesta: šio dokumento saugos nuostatos draudžia kopijuoti jo tekstą.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Asistento Nora pakeitimas per senas, kad būtų visiškai atšauktas: vietoj to naudokite redaktoriaus mygtuką Anuliuoti.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Sustabdyti"),
    ("Stopped.", "Sustabdyta."),
    ("Nora did not answer in time.", "Nora neatsakė laiku."),
    ("Nora could not be reached. Check the connection and try again.", "Nepavyko prisijungti prie Nora. Patikrinkite ryšį ir bandykite dar kartą."),
    ("Your session has expired. Sign in again.", "Jūsų sesija baigėsi. Prisijunkite iš naujo."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Serveris negalėjo atsakyti (klaida {status}). Bandykite dar kartą po akimirkos.",
    ),
    ("Nora's answer could not be read.", "Nora atsakymo nepavyko perskaityti."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "Ši kortelė buvo fone: Nora negalėjo veikti dokumente."),
    ("Resume", "Tęsti"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Dokumente nieko neatlikta: Nora laiku negalėjo jame veikti. Jei vis dar reikia, paprašykite dar kartą.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Ne viskas atlikta: dalis šio veiksmo laiku negalėjo būti įvykdyta dokumente.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Klausti Nora"),
    ("Nora, the Neoffice assistant", "Nora, Neoffice asistentė"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Pasirinkite anotavimo įrankį arba įveskite tekstą viršuje."),
    ("Resolve", "Pažymėti kaip išspręstą"),
    ("Reopen", "Atidaryti iš naujo"),
    ("Sort by: {sort}", "Rikiuoti pagal: {sort}"),
    ("Last Opened", "Paskutinį kartą atidaryta"),
    ("Created", "Sukurta"),
    ("Files you open show here.", "Čia rodomi jūsų atidaryti failai."),
    ("Search commands", "Ieškoti komandų"),
    ("Search commands, tools and panels…", "Ieškoti komandų, įrankių ir skydelių…"),
    ("Commands", "Komandos"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ naršyti  Enter vykdyti  Esc uždaryti"),
    ("Add tab to group", "Pridėti skirtuką į grupę"),
    ("Add tab to new group", "Pridėti skirtuką į naują grupę"),
    ("Close group", "Uždaryti grupę"),
    ("Duplicate tab", "Dubliuoti skirtuką"),
    ("Files you open in PdfCraft appear here", "Čia rodomi failai, kuriuos atidarote programoje PdfCraft"),
    ("Group name", "Grupės pavadinimas"),
    ("Move to another group", "Perkelti į kitą grupę"),
    ("New group", "Nauja grupė"),
    ("New tab in group", "Naujas skirtukas grupėje"),
    ("Pin tab", "Prisegti skirtuką"),
    ("Remove from group", "Pašalinti iš grupės"),
    ("Split view documents", "Dokumentai skaidytame rodinyje"),
    ("Tab group", "Skirtukų grupė"),
    ("Unpin tab", "Atsegti skirtuką"),
    ("{name} (pinned)", "{name} (prisegta)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: spustelėkite, kad sutrauktumėte, dešiniuoju pelės mygtuku – kad redaguotumėte"),
    ("{name}: Click to expand", "{name}: spustelėkite, kad išskleistumėte"),
    ("This document contains 1 interactive form field.", "Šiame dokumente yra 1 interaktyvus formos laukas."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Viso ekrano veiksena su meniu juosta"),
    ("Calculating…", "Skaičiuojama…"),
    ("Space usage is unavailable for this file.", "Šiam failui vietos naudojimo duomenys nepasiekiami."),
    ("My stamps", "Mano antspaudai"),
    ("Show/Hide", "Rodyti / slėpti"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Šis dokumentas jums bendrinamas tik peržiūrai: galite jį skaityti, ieškoti jame ir kopijuoti, bet ne keisti.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Sukurti pirkimo sąskaitą"),
    ("Make an expense claim", "Sukurti išlaidų ataskaitą"),
    ("File it with a customer or a project", "Priskirti klientui ar projektui"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Įklijuokite su Ctrl+V (Mac kompiuteryje ⌘V): naršyklė neleido redaktoriui skaityti iškarpinės.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Vaizdas nenukopijuotas: naršyklė neleido redaktoriui rašyti į iškarpinę.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Nesukurtas joks PDF: naršyklė neleido redaktoriui skaityti iškarpinės.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Pasirinkite tekstą, vaizdą ar komentarą, kurį norite nukopijuoti"),
    ("Copying isn't available while preparing a form", "Kopijuoti negalima ruošiant formą"),
];
