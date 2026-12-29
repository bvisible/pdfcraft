// //// Neoffice — added file (no upstream equivalent)
//! Bosnian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed; Bosnian came with upstream 0.22). Read by
//! `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora još nije dostupna u ovoj verziji"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora čeka da završite ono što radite u dokumentu."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Odgovorite na ovu karticu u Norinom razgovoru u Neoffice-u: NeoPDF je još ne podržava.",
    ),
    ("There is no document open for Nora to work in.", "Nema otvorenog dokumenta u kojem Nora može raditi."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` je odbijena: Nora je ne smije pokrenuti."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Nora u NeoPDF-u ne može pokrenuti `{command}`: radi samo kroz korisničko sučelje.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` obrađuje više alata ({tools}): navedite onaj koji treba pokrenuti.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` nije naredba NeoPDF-a: command_list navodi naredbe koje Nora može pokrenuti.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` je odbijena: parametri su previše duboko ugnježdeni."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "`{command}` je odbijena: `{key}` bi pristupio datoteci na računaru."),
    ("`{command}` is refused: `{key}` is a password, which only you enter.", "`{command}` je odbijena: `{key}` je lozinka, koju unosite samo vi."),
    ("The parameters of `{command}` must be an object.", "Parametri za `{command}` moraju biti objekat."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora radi u dokumentu otvorenom u ovom prozoru: `doc` navodi drugi dokument.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` je neočekivano zakazala ({error}); dokument nije promijenjen.",
    ),
    ("Commands in one batch: {count} at most.", "Naredbi u jednoj seriji: najviše {count}."),
    ("`{command}` failed: {error}", "`{command}` nije uspjela: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Pojave “{text}” u dokumentu: {count} (ne {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "“{text}” nije na prvih {pages} stranica dokumenta."),
    ("“{text}” is not in the document.", "“{text}” nije u dokumentu."),
    ("There is no text to type.", "Nema teksta za unos."),
    ("There is no page {page}: the last page is {count}.", "Nema stranice {page}: posljednja stranica je {count}."),
    ("{name} was not saved: {why}", "{name} nije sačuvan: {why}"),
    ("Nora has nothing left to undo.", "Nora nema više ništa za poništiti."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Dokument je promijenjen od Norine posljednje izmjene: umjesto toga koristite Poništi u uređivaču.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Poništavanje nije uspjelo na koraku {step} od {count}: {error}"),
    ("New conversation", "Novi razgovor"),
    ("Undo the last change Nora made to the document", "Poništi posljednju izmjenu koju je Nora napravila u dokumentu"),
    ("Ask Nora…", "Pitajte Noru…"),
    ("Send", "Pošalji"),
    ("Nora is working…", "Nora radi…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Zamolite Noru da pročita, sažme, popuni ili napiše bilješke u vašem dokumentu.",
    ),
    ("Nora wants to:", "Nora želi da:"),
    ("Refuse", "Odbij"),
    ("Read the document", "Pročitaj dokument"),
    ("Run {command}", "Pokreni {command}"),
    ("Run several commands ({count})", "Pokreni više naredbi ({count})"),
    ("Select “{text}”", "Odaberi “{text}”"),
    ("Type “{text}”", "Unesi “{text}”"),
    ("Look at page {page}", "Pogledaj stranicu {page}"),
    ("Save the document", "Sačuvaj dokument"),
    ("Undo the last change", "Poništi posljednju izmjenu"),
    ("Assistant", "Asistent"),
    ("Show the Nora assistant pane (experimental)", "Prikaži panel Nora asistenta (eksperimentalno)"),
    ("Nora assistant", "Nora asistent"),
    ("`{command}` is refused: your signature and initials are yours to add.", "`{command}` je odbijena: potpis i inicijale dodajete sami."),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` je odbijena: sigurnosne postavke ovog dokumenta zabranjuju kopiranje teksta.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Norina izmjena je prestara da bi se u cijelosti poništila: umjesto toga koristite Poništi u uređivaču.",
    ),
    ("Stop", "Zaustavi"),
    ("Stopped.", "Zaustavljeno."),
    ("Nora did not answer in time.", "Nora nije odgovorila na vrijeme."),
    ("Nora could not be reached. Check the connection and try again.", "Nora nije dostupna. Provjerite vezu i pokušajte ponovo."),
    ("Your session has expired. Sign in again.", "Vaša sesija je istekla. Prijavite se ponovo."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Server nije mogao odgovoriti (greška {status}). Pokušajte ponovo za trenutak.",
    ),
    ("Nora's answer could not be read.", "Norin odgovor nije moguće pročitati."),
    ("This tab was in the background: Nora could not act in the document.", "Ova kartica je bila u pozadini: Nora nije mogla djelovati u dokumentu."),
    ("Resume", "Nastavi"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "U dokumentu nije ništa urađeno: Nora na vrijeme nije mogla djelovati. Ponovo zatražite ako vam i dalje treba.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Nije sve urađeno: dio nije mogao biti izvršen u dokumentu na vrijeme.",
    ),
    ("Ask Nora", "Pitajte Noru"),
    ("Nora, the Neoffice assistant", "Nora, Neoffice asistent"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Odaberite alat za napomene ili unesite tekst iznad."),
    ("Resolve", "Riješi"),
    ("Reopen", "Ponovo otvori"),
    ("Sort by: {sort}", "Sortiraj po: {sort}"),
    ("Last Opened", "Posljednje otvoreno"),
    ("Created", "Kreirano"),
    ("Files you open show here.", "Ovdje se prikazuju datoteke koje otvorite."),
    ("Search commands", "Pretraži komande"),
    ("Search commands, tools and panels…", "Pretraži komande, alate i panele…"),
    ("Commands", "Komande"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ kretanje  Enter pokreni  Esc zatvori"),
    ("Add tab to group", "Dodaj karticu u grupu"),
    ("Add tab to new group", "Dodaj karticu u novu grupu"),
    ("Close group", "Zatvori grupu"),
    ("Duplicate tab", "Dupliciraj karticu"),
    ("Files you open in PdfCraft appear here", "Datoteke koje otvorite u PdfCraft-u pojavljuju se ovdje"),
    ("Group name", "Naziv grupe"),
    ("Move to another group", "Premjesti u drugu grupu"),
    ("New group", "Nova grupa"),
    ("New tab in group", "Nova kartica u grupi"),
    ("Pin tab", "Prikači karticu"),
    ("Remove from group", "Ukloni iz grupe"),
    ("Split view documents", "Dokumenti u podijeljenom prikazu"),
    ("Tab group", "Grupa kartica"),
    ("Unpin tab", "Otkači karticu"),
    ("{name} (pinned)", "{name} (prikačeno)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: kliknite za sažimanje, desnim klikom za uređivanje"),
    ("{name}: Click to expand", "{name}: kliknite za proširivanje"),
    ("This document contains 1 interactive form field.", "Ovaj dokument sadrži 1 interaktivno polje obrasca."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Način rada preko cijelog ekrana sa trakom menija"),
    ("Calculating…", "Računanje…"),
    ("Space usage is unavailable for this file.", "Iskorištenost prostora nije dostupna za ovu datoteku."),
    ("My stamps", "Moji pečati"),
    ("Show/Hide", "Prikaži/sakrij"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Ovaj dokument je podijeljen s vama samo za pregled: možete ga čitati, pretraživati i kopirati, ali ne i mijenjati.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Kreiraj ulaznu fakturu"),
    ("Make an expense claim", "Napravi izvještaj o troškovima"),
    ("File it with a customer or a project", "Arhiviraj kod kupca ili projekta"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Zalijepite pomoću Ctrl+V (⌘V na Macu): preglednik nije dozvolio uređivaču da čita međuspremnik.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Slika nije kopirana: preglednik nije dozvolio uređivaču da piše u međuspremnik.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Nijedan PDF nije kreiran: preglednik nije dozvolio uređivaču da čita međuspremnik.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Odaberite tekst, sliku ili komentar za kopiranje"),
    ("Copying isn't available while preparing a form", "Kopiranje nije dostupno dok pripremate obrazac"),
];
