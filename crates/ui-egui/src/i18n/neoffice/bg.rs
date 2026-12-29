// //// Neoffice — added file (no upstream equivalent)
//! Bulgarian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora все още не е налична в тази версия"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora чака да завършите това, което правите в документа."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Отговорете на тази карта в чата на Nora в Neoffice: NeoPDF все още не може да я обработи.",
    ),
    ("There is no document open for Nora to work in.", "Няма отворен документ, в който Nora да работи."),
    ("`{command}` is refused: Nora may not run it.", "Командата `{command}` е отхвърлена: Nora не може да я изпълни."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Командата `{command}` не може да бъде изпълнена от Nora в NeoPDF: работи само през интерфейса.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Командата `{command}` се обработва от няколко инструмента ({tools}): посочете кой да се изпълни.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` не е команда на NeoPDF: command_list изброява командите, които Nora може да изпълни.",
    ),
    (
        "`{command}` is refused: its parameters are nested too deeply.",
        "Командата `{command}` е отхвърлена: нейните параметри са вложени твърде дълбоко.",
    ),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Командата `{command}` е отхвърлена: през `{key}` би се стигнало до файл на компютъра.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Командата `{command}` е отхвърлена: `{key}` е парола, която въвеждате само вие.",
    ),
    ("The parameters of `{command}` must be an object.", "Параметрите на командата `{command}` трябва да бъдат обект."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora работи в документа, отворен в този прозорец: `doc` посочва друг документ.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Командата `{command}` неочаквано се провали ({error}); документът не беше променен.",
    ),
    ("Commands in one batch: {count} at most.", "Команди в една партида: най-много {count}."),
    ("`{command}` failed: {error}", "Командата `{command}` не успя: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Срещания на „{text}“ в документа: {count} (а не {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "В първите {pages} страници на документа няма „{text}“."),
    ("“{text}” is not in the document.", "В документа няма „{text}“."),
    ("There is no text to type.", "Няма текст за въвеждане."),
    ("There is no page {page}: the last page is {count}.", "Няма страница {page}. Последна страница: {count}."),
    ("{name} was not saved: {why}", "Файлът {name} не беше запазен: {why}"),
    ("Nora has nothing left to undo.", "Nora няма какво повече да отмени."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Документът се е променил след последната промяна на Nora: вместо това използвайте „Отмени“ в редактора.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Отмяната не успя на стъпка {step} от {count}: {error}"),
    ("New conversation", "Нов разговор"),
    ("Undo the last change Nora made to the document", "Отмени последната промяна, направена от Nora в документа"),
    ("Ask Nora…", "Питайте Nora…"),
    ("Send", "Изпрати"),
    ("Nora is working…", "Nora работи…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Помолете Nora да прочете, обобщи, попълни или добави бележки към вашия документ.",
    ),
    ("Nora wants to:", "Nora иска да:"),
    ("Refuse", "Откажи"),
    ("Read the document", "Прочети документа"),
    ("Run {command}", "Изпълни {command}"),
    ("Run several commands ({count})", "Изпълни няколко команди ({count})"),
    ("Select “{text}”", "Избери „{text}“"),
    ("Type “{text}”", "Въведи „{text}“"),
    ("Look at page {page}", "Виж страница {page}"),
    ("Save the document", "Запиши документа"),
    ("Undo the last change", "Отмени последната промяна"),
    ("Assistant", "Асистент"),
    ("Show the Nora assistant pane (experimental)", "Показване на панела на асистента Nora (експериментално)"),
    ("Nora assistant", "Асистент Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Командата `{command}` е отхвърлена: само вие можете да добавите своя подпис и своите инициали.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Командата `{command}` е отхвърлена: настройките за защита на този документ забраняват копирането на текста му.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Промяната на Nora е твърде стара, за да бъде отменена изцяло: вместо това използвайте „Отмени“ в редактора.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Спри"),
    ("Stopped.", "Спряно."),
    ("Nora did not answer in time.", "Nora не отговори навреме."),
    ("Nora could not be reached. Check the connection and try again.", "Не можа да се свърже с Nora. Проверете връзката и опитайте отново."),
    ("Your session has expired. Sign in again.", "Сесията ви изтече. Влезте отново."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Сървърът не можа да отговори (грешка {status}). Опитайте отново след малко.",
    ),
    ("Nora's answer could not be read.", "Отговорът на Nora не можа да бъде прочетен."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    (
        "This tab was in the background: Nora could not act in the document.",
        "Този раздел беше във фонов режим: Nora не можа да извърши действие в документа.",
    ),
    ("Resume", "Възобнови"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "В документа не е извършено нищо: Nora не можа да действа в него навреме. Попитайте отново, ако все още ви трябва.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Не всичко беше извършено: част от него не можа да се изпълни в документа навреме.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Попитайте Nora"),
    ("Nora, the Neoffice assistant", "Nora, асистентката на Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Изберете инструмент за анотация или въведете текст по-горе."),
    ("Resolve", "Приключи"),
    ("Reopen", "Отвори отново"),
    ("Sort by: {sort}", "Сортиране по: {sort}"),
    ("Last Opened", "Последно отворен"),
    ("Created", "Създаден"),
    ("Files you open show here.", "Файловете, които отваряте, се показват тук."),
    ("Search commands", "Търсене на команди"),
    ("Search commands, tools and panels…", "Търсене на команди, инструменти и панели…"),
    ("Commands", "Команди"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ навигация  Enter изпълни  Esc затвори"),
    ("Add tab to group", "Добавяне на раздел към група"),
    ("Add tab to new group", "Добавяне на раздел към нова група"),
    ("Close group", "Затваряне на група"),
    ("Duplicate tab", "Дублиране на раздел"),
    ("Files you open in PdfCraft appear here", "Файловете, които отваряте в PdfCraft, се появяват тук"),
    ("Group name", "Име на групата"),
    ("Move to another group", "Преместване в друга група"),
    ("New group", "Нова група"),
    ("New tab in group", "Нов раздел в групата"),
    ("Pin tab", "Закачане на раздел"),
    ("Remove from group", "Премахване от групата"),
    ("Split view documents", "Документи в разделен изглед"),
    ("Tab group", "Група от раздели"),
    ("Unpin tab", "Откачане на раздел"),
    ("{name} (pinned)", "{name} (закачен)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: щракнете за свиване, с десен бутон за редактиране"),
    ("{name}: Click to expand", "{name}: щракнете за разгъване"),
    ("This document contains 1 interactive form field.", "Този документ съдържа 1 интерактивно поле на формуляр."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Цял екран с лентата с менюто"),
    ("Calculating…", "Изчисляване…"),
    ("Space usage is unavailable for this file.", "Използването на мястото не е налично за този файл."),
    ("My stamps", "Моите печати"),
    ("Show/Hide", "Показване/скриване"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Този документ е споделен с вас само за преглед: можете да го четете, търсите в него и копирате, но не и да го променяте.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Създаване на фактура за покупка"),
    ("Make an expense claim", "Създаване на разходна декларация"),
    ("File it with a customer or a project", "Прикачване към клиент или проект"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Поставете с Ctrl+V (⌘V на Mac): браузърът не позволи на редактора да чете клипборда.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Изображението не беше копирано: браузърът не позволи на редактора да записва в клипборда.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Не беше създаден PDF: браузърът не позволи на редактора да чете клипборда.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Изберете текст, изображение или коментар за копиране"),
    ("Copying isn't available while preparing a form", "Копирането не е налично, докато се подготвя формуляр"),
];
