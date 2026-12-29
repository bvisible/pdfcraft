// //// Neoffice — added file (no upstream equivalent)
//! Ukrainian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora ще недоступна в цій версії"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora чекає, поки ви завершите те, що робите в документі."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Відповідайте на цю картку в чаті Nora у Neoffice: NeoPDF поки що не вміє її обробляти.",
    ),
    ("There is no document open for Nora to work in.", "Немає відкритого документа, з яким може працювати Nora."),
    ("`{command}` is refused: Nora may not run it.", "Команда `{command}` відхилена: Nora не має права її виконувати."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Команда `{command}` не може бути виконана Nora в NeoPDF: вона працює лише через інтерфейс.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Команда `{command}` обробляється кількома інструментами ({tools}): вкажіть, який із них запустити.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "Команди `{command}` немає в NeoPDF: command_list перелічує команди, які Nora може виконати.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "Команда `{command}` відхилена: її параметри вкладені занадто глибоко."),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Команда `{command}` відхилена: через `{key}` було б отримано доступ до файлу на комп’ютері.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Команда `{command}` відхилена: `{key}` — це пароль, який вводите лише ви.",
    ),
    ("The parameters of `{command}` must be an object.", "Параметри команди `{command}` мають бути об’єктом."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora працює з документом, відкритим у цьому вікні: `doc` вказує на інший документ.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Команда `{command}` несподівано завершилася помилкою ({error}); документ не змінено.",
    ),
    ("Commands in one batch: {count} at most.", "Команд в одному пакеті: не більше {count}."),
    ("`{command}` failed: {error}", "Команду `{command}` не виконано: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Входження «{text}» у документі: {count} (а не {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "У перших {pages} сторінках документа немає «{text}»."),
    ("“{text}” is not in the document.", "У документі немає «{text}»."),
    ("There is no text to type.", "Немає тексту для введення."),
    ("There is no page {page}: the last page is {count}.", "Сторінки {page} немає. Остання сторінка: {count}."),
    ("{name} was not saved: {why}", "Файл {name} не збережено: {why}"),
    ("Nora has nothing left to undo.", "У Nora більше нічого скасовувати."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Документ змінився після останньої зміни Nora: натомість скористайтеся «Скасувати» в редакторі.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Скасування не вдалося на кроці {step} із {count}: {error}"),
    ("New conversation", "Новий діалог"),
    ("Undo the last change Nora made to the document", "Скасувати останню зміну, зроблену Nora у документі"),
    ("Ask Nora…", "Запитайте Nora…"),
    ("Send", "Надіслати"),
    ("Nora is working…", "Nora працює…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Попросіть Nora прочитати, підсумувати, заповнити або позначити ваш документ.",
    ),
    ("Nora wants to:", "Nora хоче:"),
    ("Refuse", "Відмовити"),
    ("Read the document", "Прочитати документ"),
    ("Run {command}", "Виконати {command}"),
    ("Run several commands ({count})", "Виконати кілька команд ({count})"),
    ("Select “{text}”", "Вибрати «{text}»"),
    ("Type “{text}”", "Ввести «{text}»"),
    ("Look at page {page}", "Переглянути сторінку {page}"),
    ("Save the document", "Зберегти документ"),
    ("Undo the last change", "Скасувати останню зміну"),
    ("Assistant", "Помічник"),
    ("Show the Nora assistant pane (experimental)", "Показати панель помічника Nora (експериментально)"),
    ("Nora assistant", "Помічник Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Команда `{command}` відхилена: свій підпис і свої ініціали можете додати лише ви самі.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Команда `{command}` відхилена: налаштування захисту цього документа забороняють копіювання його тексту.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Зміна Nora надто давня, щоб скасувати її цілком: натомість скористайтеся «Скасувати» в редакторі.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Зупинити"),
    ("Stopped.", "Зупинено."),
    ("Nora did not answer in time.", "Nora не відповіла вчасно."),
    ("Nora could not be reached. Check the connection and try again.", "Не вдалося з’єднатися з Nora. Перевірте з’єднання та спробуйте ще раз."),
    ("Your session has expired. Sign in again.", "Ваш сеанс завершився. Увійдіть знову."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Сервер не зміг відповісти (помилка {status}). Спробуйте ще раз трохи пізніше.",
    ),
    ("Nora's answer could not be read.", "Не вдалося прочитати відповідь Nora."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    (
        "This tab was in the background: Nora could not act in the document.",
        "Ця вкладка була у фоновому режимі: Nora не змогла виконати дію в документі.",
    ),
    ("Resume", "Відновити"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "У документі нічого не зроблено: Nora не змогла виконати дії вчасно. Попросіть ще раз, якщо це все ще потрібно.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Виконано не все: частину не вдалося запустити в документі вчасно.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Запитати Nora"),
    ("Nora, the Neoffice assistant", "Nora, асистентка Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Виберіть інструмент анотування або введіть текст вище."),
    ("Resolve", "Позначити як вирішене"),
    ("Reopen", "Відкрити знову"),
    ("Sort by: {sort}", "Сортувати за: {sort}"),
    ("Last Opened", "Останнє відкриття"),
    ("Created", "Створено"),
    ("Files you open show here.", "Тут відображаються відкриті файли."),
    ("Search commands", "Пошук команд"),
    ("Search commands, tools and panels…", "Пошук команд, інструментів і панелей…"),
    ("Commands", "Команди"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ перейти  Enter виконати  Esc закрити"),
    ("Add tab to group", "Додати вкладку до групи"),
    ("Add tab to new group", "Додати вкладку до нової групи"),
    ("Close group", "Закрити групу"),
    ("Duplicate tab", "Дублювати вкладку"),
    ("Files you open in PdfCraft appear here", "Файли, відкриті в PdfCraft, з'являються тут"),
    ("Group name", "Назва групи"),
    ("Move to another group", "Перемістити до іншої групи"),
    ("New group", "Нова група"),
    ("New tab in group", "Нова вкладка в групі"),
    ("Pin tab", "Закріпити вкладку"),
    ("Remove from group", "Вилучити з групи"),
    ("Split view documents", "Документи в розділеному вигляді"),
    ("Tab group", "Група вкладок"),
    ("Unpin tab", "Відкріпити вкладку"),
    ("{name} (pinned)", "{name} (закріплено)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: клацніть, щоб згорнути, або клацніть правою кнопкою, щоб змінити"),
    ("{name}: Click to expand", "{name}: клацніть, щоб розгорнути"),
    ("This document contains 1 interactive form field.", "Цей документ містить одне інтерактивне поле форми."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Повноекранний режим із панеллю меню"),
    ("Calculating…", "Обчислення…"),
    ("Space usage is unavailable for this file.", "Використання місця недоступне для цього файлу."),
    ("My stamps", "Мої штампи"),
    ("Show/Hide", "Показати/приховати"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Цей документ відкрито вам лише для перегляду: ви можете читати його, шукати в ньому та копіювати, але не змінювати.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Створити рахунок на купівлю"),
    ("Make an expense claim", "Створити авансовий звіт"),
    ("File it with a customer or a project", "Прикріпити до клієнта або проєкту"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Вставте за допомогою Ctrl+V (⌘V на Mac): браузер не дозволив редактору читати буфер обміну.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Зображення не скопійовано: браузер не дозволив редактору записувати в буфер обміну.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "PDF не створено: браузер не дозволив редактору читати буфер обміну.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Виберіть текст, зображення або коментар, щоб скопіювати"),
    ("Copying isn't available while preparing a form", "Копіювання недоступне, поки готується форма"),
];
