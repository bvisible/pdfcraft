// //// Neoffice — added file (no upstream equivalent)
//! Kazakh words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora бұл нұсқада әлі қолжетімді емес"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora құжатта атқарып жатқан ісіңізді аяқтауыңызды күтуде."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Бұл карточкаға Neoffice ішіндегі Nora чатында жауап беріңіз: NeoPDF әлі оны өңдей алмайды.",
    ),
    ("There is no document open for Nora to work in.", "Nora жұмыс істей алатын ашық құжат жоқ."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` бас тартылды: Nora оны орындауға құқылы емес."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "`{command}` командасын Nora NeoPDF-те орындай алмайды: ол тек интерфейс арқылы жұмыс істейді.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` командасын бірнеше құрал өңдейді ({tools}): орындалатын құралды көрсетіңіз.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` NeoPDF-тің командасы емес: command_list Nora орындай алатын командаларды тізімдейді.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` бас тартылды: оның параметрлері тым терең ұяланған."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "`{command}` бас тартылды: `{key}` компьютердегі файлға жетер еді."),
    ("`{command}` is refused: `{key}` is a password, which only you enter.", "`{command}` бас тартылды: `{key}` — тек сіз енгізетін құпия сөз."),
    ("The parameters of `{command}` must be an object.", "`{command}` командасының параметрлері объект болуы керек."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora осы терезедегі ашық құжатпен жұмыс істейді: `doc` басқа құжатты көрсетеді.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` күтпеген қатеге ұшырады ({error}); құжат өзгертілмеген.",
    ),
    ("Commands in one batch: {count} at most.", "Бір топтамадағы командалар: ең көбі {count}."),
    ("`{command}` failed: {error}", "`{command}` орындалмады: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Құжаттағы «{text}» кездесулері: {count} ({occurrence} емес)."),
    ("“{text}” is not in the first {pages} pages of the document.", "«{text}» құжаттың алғашқы {pages} бетінде жоқ."),
    ("“{text}” is not in the document.", "«{text}» құжатта жоқ."),
    ("There is no text to type.", "Енгізетін мәтін жоқ."),
    ("There is no page {page}: the last page is {count}.", "Бет {page} жоқ. Соңғы бет: {count}."),
    ("{name} was not saved: {why}", "{name} сақталмады: {why}"),
    ("Nora has nothing left to undo.", "Nora-да болдырмайтын ештеңе қалмады."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Nora-ның соңғы өзгерісінен бері құжат өзгерді: оның орнына редактордағы «Болдырмау» түймесін пайдаланыңыз.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Болдырмау {step}-қадамда сәтсіз аяқталды (барлығы {count}): {error}"),
    ("New conversation", "Жаңа әңгіме"),
    ("Undo the last change Nora made to the document", "Nora құжатқа енгізген соңғы өзгерісті болдырмау"),
    ("Ask Nora…", "Nora-дан сұраңыз…"),
    ("Send", "Жіберу"),
    ("Nora is working…", "Nora жұмыс істеп жатыр…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Nora-дан құжатыңызды оқуды, қысқаша мазмұндауды, толтыруды немесе түсініктеме қосуды сұраңыз.",
    ),
    ("Nora wants to:", "Nora келесіні жасағысы келеді:"),
    ("Refuse", "Бас тарту"),
    ("Read the document", "Құжатты оқу"),
    ("Run {command}", "{command} орындау"),
    ("Run several commands ({count})", "Бірнеше команданы орындау ({count})"),
    ("Select “{text}”", "«{text}» таңдау"),
    ("Type “{text}”", "«{text}» енгізу"),
    ("Look at page {page}", "{page}-бетті қарау"),
    ("Save the document", "Құжатты сақтау"),
    ("Undo the last change", "Соңғы өзгерісті болдырмау"),
    ("Assistant", "Көмекші"),
    ("Show the Nora assistant pane (experimental)", "Nora көмекшісі панелін көрсету (эксперименттік)"),
    ("Nora assistant", "Nora көмекшісі"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "`{command}` бас тартылды: қолтаңбаны да, бас әріптерді де тек өзіңіз қоса аласыз.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` бас тартылды: бұл құжаттың қауіпсіздік параметрлері оның мәтінін көшіруге тыйым салады.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Nora-ның өзгерісі тым ескі, оны түгел болдырмау мүмкін емес: оның орнына редактордағы «Болдырмау» түймесін пайдаланыңыз.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Тоқтату"),
    ("Stopped.", "Тоқтатылды."),
    ("Nora did not answer in time.", "Nora уақытында жауап бермеді."),
    ("Nora could not be reached. Check the connection and try again.", "Nora-ға қосылу мүмкін болмады. Байланысты тексеріп, қайта әрекет етіңіз."),
    ("Your session has expired. Sign in again.", "Сеанс мерзімі өтті. Қайта кіріңіз."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Сервер жауап бере алмады (қате {status}). Біраз уақыттан кейін қайта әрекет етіңіз.",
    ),
    ("Nora's answer could not be read.", "Nora-ның жауабын оқу мүмкін болмады."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "Бұл қойынды фонда болды: Nora құжатта әрекет ете алмады."),
    ("Resume", "Жалғастыру"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Құжатта ештеңе орындалмады: Nora уақтылы әрекет ете алмады. Әлі қажет болса, қайта сұраңыз.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Бәрі орындалмады: оның бір бөлігі уақтылы құжатта іске қосыла алмады.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Nora-дан сұрау"),
    ("Nora, the Neoffice assistant", "Nora, Neoffice көмекшісі"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Түсіндірме құралын таңдаңыз немесе жоғарыда теріңіз."),
    ("Resolve", "Шешілді деп белгілеу"),
    ("Reopen", "Қайта ашу"),
    ("Sort by: {sort}", "Сұрыптау: {sort}"),
    ("Last Opened", "Соңғы ашылған"),
    ("Created", "Жасалған"),
    ("Files you open show here.", "Ашқан файлдарыңыз осында көрсетіледі."),
    ("Search commands", "Командаларды іздеу"),
    ("Search commands, tools and panels…", "Командаларды, құралдар мен панельдерді іздеу…"),
    ("Commands", "Командалар"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ жылжыту  Enter орындау  Esc жабу"),
    ("Add tab to group", "Топқа қойынды қосу"),
    ("Add tab to new group", "Жаңа топқа қойынды қосу"),
    ("Close group", "Топты жабу"),
    ("Duplicate tab", "Қойындыны көшіру"),
    ("Files you open in PdfCraft appear here", "PdfCraft-та ашқан файлдарыңыз осында шығады"),
    ("Group name", "Топ атауы"),
    ("Move to another group", "Басқа топқа жылжыту"),
    ("New group", "Жаңа топ"),
    ("New tab in group", "Топтағы жаңа қойынды"),
    ("Pin tab", "Қойындыны бекіту"),
    ("Remove from group", "Топтан алып тастау"),
    ("Split view documents", "Екіге бөлінген көрініс құжаттары"),
    ("Tab group", "Қойындылар тобы"),
    ("Unpin tab", "Қойындыны бекітпеу"),
    ("{name} (pinned)", "{name} (бекітілген)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: жию үшін басыңыз, өңдеу үшін оң жақ түймешікпен басыңыз"),
    ("{name}: Click to expand", "{name}: жаю үшін басыңыз"),
    ("This document contains 1 interactive form field.", "Бұл құжатта 1 интерактивті пішін өрісі бар."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Мәзір жолағы бар толық экран режимі"),
    ("Calculating…", "Есептелуде…"),
    ("Space usage is unavailable for this file.", "Бұл файл үшін кеңістікті пайдалану деректері қолжетімсіз."),
    ("My stamps", "Менің мөрлерім"),
    ("Show/Hide", "Көрсету/жасыру"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Бұл құжат сізбен тек көру үшін ортақталған: оны оқуға, ішінен іздеуге және көшіруге болады, бірақ өзгертуге болмайды.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Сатып алу шотын жасау"),
    ("Make an expense claim", "Шығын шотын жасау"),
    ("File it with a customer or a project", "Клиентке немесе жобаға тіркеу"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Ctrl+V (Mac-та ⌘V) арқылы қойыңыз: браузер редакторға алмасу буферін оқуға рұқсат бермеді.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Сурет көшірілмеді: браузер редакторға алмасу буферіне жазуға рұқсат бермеді.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "PDF жасалмады: браузер редакторға алмасу буферін оқуға рұқсат бермеді.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Көшіру үшін мәтінді, суретті немесе пікірді таңдаңыз"),
    ("Copying isn't available while preparing a form", "Форманы дайындау кезінде көшіруге болмайды"),
];
