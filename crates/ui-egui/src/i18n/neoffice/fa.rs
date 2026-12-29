// //// Neoffice — added file (no upstream equivalent)
//! Persian words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora در این نسخه هنوز در دسترس نیست"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora منتظر است تا کاری را که در سند انجام می‌دهید به پایان برسانید."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "به این کارت در گفتگوی Nora در Neoffice پاسخ دهید: NeoPDF هنوز از آن پشتیبانی نمی‌کند.",
    ),
    ("There is no document open for Nora to work in.", "هیچ سندی برای کار Nora باز نیست."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` رد شد: Nora اجازه‌ی اجرای آن را ندارد."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Nora نمی‌تواند `{command}` را در NeoPDF اجرا کند: این دستور فقط از طریق رابط کاربری کار می‌کند.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` در چند ابزار موجود است ({tools}): ابزاری را که باید اجرا شود مشخص کنید.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` از دستورهای NeoPDF نیست: command_list دستورهایی را فهرست می‌کند که Nora می‌تواند اجرا کند.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` رد شد: پارامترهای آن بیش از حد تودرتو هستند."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "`{command}` رد شد: `{key}` به فایلی از رایانه دسترسی پیدا می‌کند."),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "`{command}` رد شد: `{key}` یک گذرواژه است که فقط خودِ شما آن را وارد می‌کنید.",
    ),
    ("The parameters of `{command}` must be an object.", "پارامترهای `{command}` باید یک شیء باشند."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora در سندی کار می‌کند که در این پنجره باز است: `doc` سند دیگری را مشخص می‌کند.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` به‌طور غیرمنتظره با خطا مواجه شد ({error})؛ سند تغییری نکرد.",
    ),
    ("Commands in one batch: {count} at most.", "حداکثر تعداد دستورها در یک دسته: {count}."),
    ("`{command}` failed: {error}", "`{command}` ناموفق بود: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "تعداد دفعات “{text}” در سند: {count} (نه {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "“{text}” در {pages} صفحه‌ی اول سند وجود ندارد."),
    ("“{text}” is not in the document.", "“{text}” در سند وجود ندارد."),
    ("There is no text to type.", "متنی برای تایپ وجود ندارد."),
    ("There is no page {page}: the last page is {count}.", "صفحه‌ی {page} وجود ندارد: آخرین صفحه {count} است."),
    ("{name} was not saved: {why}", "{name} ذخیره نشد: {why}"),
    ("Nora has nothing left to undo.", "Nora کاری برای واگرد ندارد."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "از آخرین تغییر Nora، سند تغییر کرده است: به‌جای آن از «واگرد» در ویرایشگر استفاده کنید.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "واگرد در مرحله‌ی {step} از {count} ناموفق بود: {error}"),
    ("New conversation", "گفتگوی جدید"),
    ("Undo the last change Nora made to the document", "واگرد آخرین تغییری که Nora در سند ایجاد کرد"),
    ("Ask Nora…", "از Nora بپرسید…"),
    ("Send", "ارسال"),
    ("Nora is working…", "Nora در حال کار است…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "از Nora بخواهید سندتان را بخواند، خلاصه کند، فیلدهایش را پر کند یا حاشیه‌نویسی کند.",
    ),
    ("Nora wants to:", "Nora می‌خواهد:"),
    ("Refuse", "رد کردن"),
    ("Read the document", "خواندن سند"),
    ("Run {command}", "اجرای {command}"),
    ("Run several commands ({count})", "اجرای چند دستور ({count})"),
    ("Select “{text}”", "انتخاب “{text}”"),
    ("Type “{text}”", "تایپ “{text}”"),
    ("Look at page {page}", "مشاهده‌ی صفحه‌ی {page}"),
    ("Save the document", "ذخیره‌ی سند"),
    ("Undo the last change", "واگرد آخرین تغییر"),
    ("Assistant", "دستیار"),
    ("Show the Nora assistant pane (experimental)", "نمایش پنل دستیار Nora (آزمایشی)"),
    ("Nora assistant", "دستیار Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    ("`{command}` is refused: your signature and initials are yours to add.", "`{command}` رد شد: افزودن امضا و حروف اول نام به عهده‌ی خودِ شماست."),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` رد شد: تنظیمات امنیتی این سند کپی کردن متن آن را ممنوع کرده است.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "تغییر Nora آن‌قدر قدیمی است که نمی‌توان یک‌جا به عقب برگرداند: به‌جای آن از «واگرد» در ویرایشگر استفاده کنید.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "توقف"),
    ("Stopped.", "متوقف شد."),
    ("Nora did not answer in time.", "Nora در مهلت مقرر پاسخ نداد."),
    ("Nora could not be reached. Check the connection and try again.", "امکان اتصال به Nora وجود نداشت. اتصال را بررسی کنید و دوباره تلاش کنید."),
    ("Your session has expired. Sign in again.", "نشست شما منقضی شده است. دوباره وارد شوید."),
    ("The server could not answer (error {status}). Try again in a moment.", "سرور پاسخ نداد (خطای {status}). لحظه‌ای دیگر دوباره تلاش کنید."),
    ("Nora's answer could not be read.", "پاسخ Nora خوانده نشد."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "این برگه در پس‌زمینه بود: Nora نتوانست در سند عمل کند."),
    ("Resume", "ادامه"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "هیچ کاری در سند انجام نشد: Nora به‌موقع نتوانست در آن عمل کند. اگر هنوز به آن نیاز دارید، دوباره درخواست کنید.",
    ),
    ("Not all of this was done: part of it could not run in the document in time.", "همه‌ی این کارها انجام نشد: بخشی از آن به‌موقع در سند اجرا نشد."),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "از Nora بپرسید"),
    ("Nora, the Neoffice assistant", "Nora، دستیار Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "یک ابزار حاشیه‌نویسی انتخاب کنید یا بالا تایپ کنید."),
    ("Resolve", "حل کردن"),
    ("Reopen", "بازگشایی دوباره"),
    ("Sort by: {sort}", "مرتب‌سازی بر اساس: {sort}"),
    ("Last Opened", "آخرین باز شده"),
    ("Created", "ایجادشده"),
    ("Files you open show here.", "فایل‌هایی که باز می‌کنید اینجا نمایش داده می‌شوند."),
    ("Search commands", "جستجوی فرمان‌ها"),
    ("Search commands, tools and panels…", "جستجوی فرمان‌ها، ابزارها و پنل‌ها…"),
    ("Commands", "فرمان‌ها"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ جابه‌جایی  Enter اجرا  Esc بستن"),
    ("Add tab to group", "افزودن برگه به گروه"),
    ("Add tab to new group", "افزودن برگه به گروه جدید"),
    ("Close group", "بستن گروه"),
    ("Duplicate tab", "تکثیر برگه"),
    ("Files you open in PdfCraft appear here", "فایل‌هایی که در PdfCraft باز می‌کنید اینجا نمایش داده می‌شوند"),
    ("Group name", "نام گروه"),
    ("Move to another group", "انتقال به گروه دیگر"),
    ("New group", "گروه جدید"),
    ("New tab in group", "برگه جدید در گروه"),
    ("Pin tab", "سنجاق کردن برگه"),
    ("Remove from group", "حذف از گروه"),
    ("Split view documents", "اسناد در نمای تقسیم‌شده"),
    ("Tab group", "گروه برگه‌ها"),
    ("Unpin tab", "لغو سنجاق برگه"),
    ("{name} (pinned)", "{name} (سنجاق‌شده)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: برای جمع کردن کلیک کنید، برای ویرایش راست‌کلیک کنید"),
    ("{name}: Click to expand", "{name}: برای باز کردن کلیک کنید"),
    ("This document contains 1 interactive form field.", "این سند شامل ۱ فیلد فرم تعاملی است."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "حالت تمام‌صفحه با نوار منو"),
    ("Calculating…", "در حال محاسبه…"),
    ("Space usage is unavailable for this file.", "میزان فضای مصرفی برای این فایل در دسترس نیست."),
    ("My stamps", "مهرهای من"),
    ("Show/Hide", "نمایش/پنهان‌سازی"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "این سند فقط برای مشاهده با شما به اشتراک گذاشته شده است: می‌توانید آن را بخوانید، در آن جستجو کنید و آن را کپی کنید، اما نمی‌توانید تغییرش دهید.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "ایجاد فاکتور خرید"),
    ("Make an expense claim", "ثبت هزینه‌ها"),
    ("File it with a customer or a project", "بایگانی نزد مشتری یا پروژه"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "با Ctrl+V (⌘V در Mac) جای‌گذاری کنید: مرورگر اجازه نداد ویرایشگر حافظهٔ موقت را بخواند.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "تصویر کپی نشد: مرورگر اجازه نداد ویرایشگر در حافظهٔ موقت بنویسد.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "هیچ PDF ساخته نشد: مرورگر اجازه نداد ویرایشگر حافظهٔ موقت را بخواند.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "متن، تصویر یا نظری را برای کپی کردن انتخاب کنید"),
    ("Copying isn't available while preparing a form", "کپی کردن هنگام آماده‌سازی فرم در دسترس نیست"),
];
