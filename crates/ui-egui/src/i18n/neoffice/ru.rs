// //// Neoffice — added file (no upstream equivalent)
//! Russian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora пока недоступна в этой версии"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora ждёт, пока вы закончите то, что делаете в документе."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Ответьте на эту карточку в чате Nora в Neoffice: NeoPDF пока не умеет её обрабатывать.",
    ),
    ("There is no document open for Nora to work in.", "Нет открытого документа, с которым может работать Nora."),
    ("`{command}` is refused: Nora may not run it.", "Команда `{command}` отклонена: Nora не вправе её выполнять."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Команда `{command}` не может быть выполнена Nora в NeoPDF: она работает только через интерфейс.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Команда `{command}` обрабатывается несколькими инструментами ({tools}): укажите, какой из них запустить.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "Команды `{command}` нет в NeoPDF: command_list перечисляет команды, которые Nora может выполнить.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "Команда `{command}` отклонена: её параметры вложены слишком глубоко."),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Команда `{command}` отклонена: через `{key}` был бы получен доступ к файлу на компьютере.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Команда `{command}` отклонена: `{key}` — это пароль, который вводите только вы.",
    ),
    ("The parameters of `{command}` must be an object.", "Параметры команды `{command}` должны быть объектом."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora работает с документом, открытым в этом окне: `doc` указывает на другой документ.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Команда `{command}` завершилась с неожиданной ошибкой ({error}); документ не был изменён.",
    ),
    ("Commands in one batch: {count} at most.", "Команд в одном пакете: не более {count}."),
    ("`{command}` failed: {error}", "Команда `{command}` не выполнена: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Вхождения «{text}» в документе: {count} (а не {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "В первых {pages} страницах документа нет «{text}»."),
    ("“{text}” is not in the document.", "В документе нет «{text}»."),
    ("There is no text to type.", "Нет текста для ввода."),
    ("There is no page {page}: the last page is {count}.", "Страницы {page} нет. Последняя страница: {count}."),
    ("{name} was not saved: {why}", "Файл {name} не сохранён: {why}"),
    ("Nora has nothing left to undo.", "У Nora больше нечего отменять."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Документ изменился после последнего изменения Nora: используйте вместо этого «Отменить» в редакторе.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Отмена не удалась на шаге {step} из {count}: {error}"),
    ("New conversation", "Новый диалог"),
    ("Undo the last change Nora made to the document", "Отменить последнее изменение, сделанное Nora в документе"),
    ("Ask Nora…", "Спросите Nora…"),
    ("Send", "Отправить"),
    ("Nora is working…", "Nora работает…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Попросите Nora прочитать, кратко изложить, заполнить или пометить ваш документ.",
    ),
    ("Nora wants to:", "Nora хочет:"),
    ("Refuse", "Отказать"),
    ("Read the document", "Прочитать документ"),
    ("Run {command}", "Выполнить {command}"),
    ("Run several commands ({count})", "Выполнить несколько команд ({count})"),
    ("Select “{text}”", "Выбрать «{text}»"),
    ("Type “{text}”", "Ввести «{text}»"),
    ("Look at page {page}", "Посмотреть страницу {page}"),
    ("Save the document", "Сохранить документ"),
    ("Undo the last change", "Отменить последнее изменение"),
    ("Assistant", "Помощник"),
    ("Show the Nora assistant pane (experimental)", "Показать панель помощника Nora (экспериментально)"),
    ("Nora assistant", "Помощник Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Команда `{command}` отклонена: свою подпись и свои инициалы можете добавить только вы сами.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Команда `{command}` отклонена: настройки безопасности этого документа запрещают копирование его текста.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Изменение Nora слишком давнее, чтобы отменить его целиком: используйте вместо этого «Отменить» в редакторе.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Остановить"),
    ("Stopped.", "Остановлено."),
    ("Nora did not answer in time.", "Nora не ответила вовремя."),
    ("Nora could not be reached. Check the connection and try again.", "Не удалось связаться с Nora. Проверьте подключение и повторите попытку."),
    ("Your session has expired. Sign in again.", "Ваш сеанс истёк. Войдите снова."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Сервер не смог ответить (ошибка {status}). Повторите попытку через некоторое время.",
    ),
    ("Nora's answer could not be read.", "Не удалось прочитать ответ Nora."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    (
        "This tab was in the background: Nora could not act in the document.",
        "Вкладка была в фоновом режиме: Nora не смогла выполнить действие в документе.",
    ),
    ("Resume", "Возобновить"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "В документе ничего не сделано: Nora не успела в нём действовать. Повторите запрос, если он всё ещё нужен.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Выполнено не всё: часть действий не успела выполниться в документе.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Спросить Nora"),
    ("Nora, the Neoffice assistant", "Nora, ассистентка Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Выберите инструмент для аннотаций или введите текст выше."),
    ("Resolve", "Отметить решённым"),
    ("Reopen", "Открыть снова"),
    ("Sort by: {sort}", "Сортировка: {sort}"),
    ("Last Opened", "Последнее открытие"),
    ("Created", "Создан"),
    ("Files you open show here.", "Здесь появятся открытые файлы."),
    ("Search commands", "Поиск команд"),
    ("Search commands, tools and panels…", "Поиск команд, инструментов и панелей…"),
    ("Commands", "Команды"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ перейти  Enter выполнить  Esc закрыть"),
    ("Add tab to group", "Добавить вкладку в группу"),
    ("Add tab to new group", "Добавить вкладку в новую группу"),
    ("Close group", "Закрыть группу"),
    ("Duplicate tab", "Дублировать вкладку"),
    ("Files you open in PdfCraft appear here", "Файлы, которые вы открываете в PdfCraft, появятся здесь"),
    ("Group name", "Название группы"),
    ("Move to another group", "Переместить в другую группу"),
    ("New group", "Новая группа"),
    ("New tab in group", "Новая вкладка в группе"),
    ("Pin tab", "Закрепить вкладку"),
    ("Remove from group", "Удалить из группы"),
    ("Split view documents", "Документы в разделённом просмотре"),
    ("Tab group", "Группа вкладок"),
    ("Unpin tab", "Открепить вкладку"),
    ("{name} (pinned)", "{name} (закреплено)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: щёлкните, чтобы свернуть, или правой кнопкой мыши, чтобы изменить"),
    ("{name}: Click to expand", "{name}: щёлкните, чтобы развернуть"),
    ("This document contains 1 interactive form field.", "Этот документ содержит одно интерактивное поле формы."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Полноэкранный режим с панелью меню"),
    ("Calculating…", "Вычисление…"),
    ("Space usage is unavailable for this file.", "Использование места недоступно для этого файла."),
    ("My stamps", "Мои штампы"),
    ("Show/Hide", "Показать/скрыть"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Этот документ открыт вам только для просмотра: вы можете читать его, искать в нём и копировать, но не изменять.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Создать счёт на покупку"),
    ("Make an expense claim", "Создать авансовый отчёт"),
    ("File it with a customer or a project", "Прикрепить к клиенту или проекту"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Вставьте с помощью Ctrl+V (⌘V на Mac): браузер не разрешил редактору читать буфер обмена.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Изображение не было скопировано: браузер не разрешил редактору записывать в буфер обмена.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "PDF не был создан: браузер не разрешил редактору читать буфер обмена.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Выберите текст, изображение или комментарий, чтобы скопировать"),
    ("Copying isn't available while preparing a form", "Копирование недоступно во время подготовки формы"),
];
