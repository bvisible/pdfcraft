// //// Neoffice — added file (no upstream equivalent)
//! Finnish words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora ei ole vielä saatavilla tässä versiossa"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora odottaa, että lopetat dokumentissa tekemäsi työn."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Vastaa tähän korttiin Noran keskustelussa Neoffice-sovelluksessa: NeoPDF ei vielä osaa käsitellä vastausta.",
    ),
    ("There is no document open for Nora to work in.", "Dokumenttia, jossa Nora voisi työskennellä, ei ole avoinna."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` on estetty: Nora ei saa suorittaa sitä."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Nora ei voi suorittaa komentoa `{command}` NeoPDF-ohjelmassa: se toimii vain käyttöliittymän kautta.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` löytyy useista työkaluista ({tools}): nimeä se, joka suoritetaan.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` ei ole NeoPDF-sovelluksen komento: command_list luettelee komennot, joita Nora voi suorittaa.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` on estetty: sen parametrit ovat liian syvälle sisäkkäin."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "`{command}` on estetty: `{key}` ulottuisi tietokoneen tiedostoon."),
    ("`{command}` is refused: `{key}` is a password, which only you enter.", "`{command}` on estetty: `{key}` on salasana, jonka vain sinä syötät."),
    ("The parameters of `{command}` must be an object.", "Komennon `{command}` parametrien on oltava olio."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora työskentelee tässä ikkunassa avoinna olevassa asiakirjassa: `doc` nimeää toisen asiakirjan.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` epäonnistui odottamatta ({error}): asiakirjaa ei muutettu.",
    ),
    ("Commands in one batch: {count} at most.", "Komentoja yhdessä erässä: enintään {count}."),
    ("`{command}` failed: {error}", "`{command}` epäonnistui: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Tekstin ”{text}” esiintymät asiakirjassa: {count} (ei {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "Teksti ”{text}” ei ole asiakirjan {pages} ensimmäisellä sivulla."),
    ("“{text}” is not in the document.", "Teksti ”{text}” ei ole asiakirjassa."),
    ("There is no text to type.", "Kirjoitettavaa tekstiä ei ole."),
    ("There is no page {page}: the last page is {count}.", "Sivua {page} ei ole: viimeinen sivu on {count}."),
    ("{name} was not saved: {why}", "Tiedostoa {name} ei tallennettu: {why}"),
    ("Nora has nothing left to undo.", "Nora ei ole enää mitään kumottavaa."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Asiakirjaa on muutettu sen jälkeen, kun Nora teki viimeisen muutoksensa: käytä sen sijaan editorin Kumoa-toimintoa.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Kumoaminen epäonnistui vaiheessa {step}/{count}: {error}"),
    ("New conversation", "Uusi keskustelu"),
    ("Undo the last change Nora made to the document", "Kumoa viimeisin muutos, jonka Nora teki asiakirjaan"),
    ("Ask Nora…", "Kysy Nora-avustajalta…"),
    ("Send", "Lähetä"),
    ("Nora is working…", "Nora työskentelee…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Pyydä Nora-avustajaa lukemaan, tiivistämään, täyttämään tai merkitsemään asiakirjasi.",
    ),
    ("Nora wants to:", "Nora haluaa:"),
    ("Refuse", "Kiellä"),
    ("Read the document", "Lue asiakirja"),
    ("Run {command}", "Suorita {command}"),
    ("Run several commands ({count})", "Suorita useita komentoja ({count})"),
    ("Select “{text}”", "Valitse ”{text}”"),
    ("Type “{text}”", "Kirjoita ”{text}”"),
    ("Look at page {page}", "Katso sivua {page}"),
    ("Save the document", "Tallenna asiakirja"),
    ("Undo the last change", "Kumoa viimeisin muutos"),
    ("Assistant", "Avustaja"),
    ("Show the Nora assistant pane (experimental)", "Näytä Nora-avustajan paneeli (kokeellinen)"),
    ("Nora assistant", "Nora-avustaja"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "`{command}` on estetty: allekirjoituksesi ja nimikirjaimesi lisäät itse.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` on estetty: asiakirjan suojaus kieltää tekstin kopioimisen.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Nora-muutos on liian vanha kumottavaksi kokonaan: käytä sen sijaan editorin Kumoa-toimintoa.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Pysäytä"),
    ("Stopped.", "Pysäytetty."),
    ("Nora did not answer in time.", "Nora ei vastannut ajoissa."),
    ("Nora could not be reached. Check the connection and try again.", "Nora ei ollut tavoitettavissa. Tarkista yhteys ja yritä uudelleen."),
    ("Your session has expired. Sign in again.", "Istuntosi on vanhentunut. Kirjaudu uudelleen sisään."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Palvelin ei voinut vastata (virhe {status}). Yritä hetken kuluttua uudelleen.",
    ),
    ("Nora's answer could not be read.", "Nora-avustajan vastausta ei voitu lukea."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "Tämä välilehti oli taustalla: Nora ei voinut toimia asiakirjassa."),
    ("Resume", "Jatka"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Asiakirjassa ei tehty mitään: Nora ei ehtinyt toimia siinä ajoissa. Pyydä uudelleen, jos tarvitset sitä vielä.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Kaikkea ei tehty: osa siitä ei ehtinyt toteutua asiakirjassa ajoissa.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Kysy Noralta"),
    ("Nora, the Neoffice assistant", "Nora, Neoffice-avustaja"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Valitse merkintätyökalu tai kirjoita yläpuolelle."),
    ("Resolve", "Merkitse ratkaistuksi"),
    ("Reopen", "Avaa uudelleen"),
    ("Sort by: {sort}", "Lajittelu: {sort}"),
    ("Last Opened", "Viimeksi avattu"),
    ("Created", "Luotu"),
    ("Files you open show here.", "Avaamasi tiedostot näkyvät täällä."),
    ("Search commands", "Hae komentoja"),
    ("Search commands, tools and panels…", "Hae komentoja, työkaluja ja paneeleita…"),
    ("Commands", "Komennot"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ siirry  Enter suorita  Esc sulje"),
    ("Add tab to group", "Lisää välilehti ryhmään"),
    ("Add tab to new group", "Lisää välilehti uuteen ryhmään"),
    ("Close group", "Sulje ryhmä"),
    ("Duplicate tab", "Monista välilehti"),
    ("Files you open in PdfCraft appear here", "PdfCraftissa avaamasi tiedostot näkyvät täällä"),
    ("Group name", "Ryhmän nimi"),
    ("Move to another group", "Siirrä toiseen ryhmään"),
    ("New group", "Uusi ryhmä"),
    ("New tab in group", "Uusi välilehti ryhmässä"),
    ("Pin tab", "Kiinnitä välilehti"),
    ("Remove from group", "Poista ryhmästä"),
    ("Split view documents", "Asiakirjat jaetussa näkymässä"),
    ("Tab group", "Välilehtiryhmä"),
    ("Unpin tab", "Irrota välilehti"),
    ("{name} (pinned)", "{name} (kiinnitetty)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: napsauta tiivistääksesi, oikea napsautus muokataksesi"),
    ("{name}: Click to expand", "{name}: napsauta laajentaaksesi"),
    ("This document contains 1 interactive form field.", "Tässä asiakirjassa on 1 interaktiivinen lomakekenttä."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Koko näytön tila valikkopalkilla"),
    ("Calculating…", "Lasketaan…"),
    ("Space usage is unavailable for this file.", "Tilankäyttöä ei ole saatavilla tälle tiedostolle."),
    ("My stamps", "Omat leimat"),
    ("Show/Hide", "Näytä/piilota"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Tämä dokumentti on jaettu kanssasi vain katselua varten: voit lukea sen, etsiä siitä ja kopioida sen, mutta et muuttaa sitä.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Luo ostolasku"),
    ("Make an expense claim", "Tee kulukorvaushakemus"),
    ("File it with a customer or a project", "Arkistoi asiakkaan tai projektin alle"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Liitä painamalla Ctrl+V (⌘V Macilla): selain ei sallinut editorin lukea leikepöytää.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Kuvaa ei kopioitu: selain ei sallinut editorin kirjoittaa leikepöydälle.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "PDF-tiedostoa ei luotu: selain ei sallinut editorin lukea leikepöytää.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Valitse kopioitavaksi teksti, kuva tai kommentti"),
    ("Copying isn't available while preparing a form", "Kopiointi ei ole käytettävissä lomakkeen valmistelun aikana"),
];
