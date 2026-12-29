// //// Neoffice — added file (no upstream equivalent)
//! Central Kurdish words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora لەم وەشانەدا هێشتا بەردەست نییە"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora چاوەڕێی تەواوبوونی ئەو کارەیە کە لە بەڵگەنامەدا ئەنجامی دەدەیت."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "وەڵامی ئەم کارتە بدەنەوە لە چاتی Nora لە Neoffice: NeoPDF هێشتا ناتوانێت وەری بگرێت.",
    ),
    ("There is no document open for Nora to work in.", "هیچ بەڵگەنامەیەکی کراوە نییە کە Nora تێیدا کار بکات."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` ڕەتکراوەتەوە: Nora مۆڵەتی جێبەجێکردنی نییە."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "`{command}` لە NeoPDF لەلایەن Nora جێبەجێ ناکرێت: تەنها لە ڕووکارەوە کار دەکات.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` لەلایەن چەند ئامرازێکەوە ({tools}) پێشکەش کراوە: ئەوەی جێبەجێی دەکرێت دیاری بکە.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` فەرمانێکی NeoPDF نییە: command_list ئەو فەرمانانە دەخاتەڕوو کە Nora دەتوانێت جێبەجێیان بکات.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` ڕەتکراوەتەوە: پارامیتەرەکانی زۆر قووڵ هەڵچنراون."),
    ("`{command}` is refused: `{key}` would reach a file of the computer.", "`{command}` ڕەتکراوەتەوە: `{key}` دەگاتە فایلێک لەسەر کۆمپیوتەرەکە."),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "`{command}` ڕەتکراوەتەوە: `{key}` وشەی نهێنییە و تەنها تۆ داخڵی دەکەیت.",
    ),
    ("The parameters of `{command}` must be an object.", "پارامیتەرەکانی `{command}` دەبێت ئۆبجێکت بن."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora لە بەڵگەنامەی کراوەی ئەم پەنجەرەیەدا کار دەکات: `doc` ناوی بەڵگەنامەیەکی تر دەهێنێت.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` بە شێوەیەکی چاوەڕواننەکراو شکستی هێنا ({error})؛ بەڵگەنامەکە نەگۆڕدرا.",
    ),
    ("Commands in one batch: {count} at most.", "فەرمانەکان لە یەک دەستەدا: زۆرترین {count}."),
    ("`{command}` failed: {error}", "`{command}` شکستی هێنا: {error}"),
    (
        "Occurrences of “{text}” in the document: {count} (not {occurrence}).",
        "ژمارەی دووبارەبوونەوەی «{text}» لە بەڵگەنامەکەدا: {count} (نەک {occurrence}).",
    ),
    ("“{text}” is not in the first {pages} pages of the document.", "«{text}» لە {pages} پەڕەی یەکەمی بەڵگەنامەکەدا نییە."),
    ("“{text}” is not in the document.", "«{text}» لە بەڵگەنامەکەدا نییە."),
    ("There is no text to type.", "هیچ دەقێک نییە بۆ تایپکردن."),
    ("There is no page {page}: the last page is {count}.", "پەڕەی {page} نییە: دوایین پەڕە پەڕەی {count}ە."),
    ("{name} was not saved: {why}", "{name} پاشەکەوت نەکرا: {why}"),
    ("Nora has nothing left to undo.", "Nora هیچ شتێکی نەماوە بۆ پاشگەزبوونەوە."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "بەڵگەنامەکە لە دوایین گۆڕانکاری Nora گۆڕاوە: لە جیاتی ئەوە پاشگەزبوونەوە بەکاربهێنە لە دەستکاریکەر.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "پاشگەزبوونەوە لە هەنگاوی {step} لە {count} شکستی هێنا: {error}"),
    ("New conversation", "گفتوگۆی نوێ"),
    ("Undo the last change Nora made to the document", "پاشگەزبوونەوەی دوایین گۆڕانکاری کە Nora لە بەڵگەنامەکەدا کردی"),
    ("Ask Nora…", "پرسیار لە Nora…"),
    ("Send", "ناردن"),
    ("Nora is working…", "Nora کار دەکات…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "داوا لە Nora بکە بەڵگەنامەکەت بخوێنێتەوە، کورتەی بکات، پڕی بکاتەوە یان تێبینی بۆ بنووسێت.",
    ),
    ("Nora wants to:", "Nora دەیەوێت:"),
    ("Refuse", "ڕەتکردنەوە"),
    ("Read the document", "خوێندنەوەی بەڵگەنامە"),
    ("Run {command}", "جێبەجێکردنی {command}"),
    ("Run several commands ({count})", "چەند فەرمان جێبەجێ بکە ({count})"),
    ("Select “{text}”", "هەڵبژاردنی «{text}»"),
    ("Type “{text}”", "تایپکردنی «{text}»"),
    ("Look at page {page}", "سەیرکردنی پەڕەی {page}"),
    ("Save the document", "پاشەکەوتکردنی بەڵگەنامە"),
    ("Undo the last change", "پاشگەزبوونەوەی دوایین گۆڕانکاری"),
    ("Assistant", "یاریدەدەر"),
    ("Show the Nora assistant pane (experimental)", "پانێڵی یاریدەدەری Nora نیشان بدە (ئەزموونی)"),
    ("Nora assistant", "یاریدەدەری Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    ("`{command}` is refused: your signature and initials are yours to add.", "`{command}` ڕەتکراوەتەوە: واژۆ و سەرەتاکانت تەنها تۆ زیاد دەکەیت."),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` ڕەتکراوەتەوە: پاراستنی ئەم بەڵگەنامەیە ڕێگە نادات دەقەکەی کۆپی بکرێت.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "گۆڕانکارییەکەی Nora زۆر کۆنە کە بە تەواوی پاشگەزبکرێتەوە: لە جیاتی ئەوە پاشگەزبوونەوە بەکاربهێنە لە دەستکاریکەر.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "وەستاندن"),
    ("Stopped.", "وەستا."),
    ("Nora did not answer in time.", "Nora لە کاتی خۆیدا وەڵامی نەدایەوە."),
    ("Nora could not be reached. Check the connection and try again.", "پەیوەندی بە Nora نەکرا. پەیوەندییەکە بپشکنە و دووبارە هەوڵ بدەوە."),
    ("Your session has expired. Sign in again.", "ماوەی دانیشتنەکەت تەواو بووە. جارێکی تر بچۆ ژوورەوە."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "سێرڤەر وەڵامی نەدایەوە (هەڵە {status}). چەند ساتێکی تر دووبارە هەوڵ بدەوە.",
    ),
    ("Nora's answer could not be read.", "وەڵامی Nora نەخوێندرایەوە."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "ئەم بازدەرە لە پاشبنەمادا بوو: Nora نەیتوانی کار لە بەڵگەنامەکە بکات."),
    ("Resume", "درێژەپێدان"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "هیچ کارێک لە بەڵگەنامەکەدا ئەنجام نەدرا: Nora نەیتوانی لە کاتی خۆیدا کار تێیدا بکات. ئەگەر هێشتا پێویستت پێیەتی، دووبارە داوا بکە.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "هەموو ئەمە ئەنجام نەدرا: بەشێک لێی لە کاتی خۆیدا لە بەڵگەنامەکە نەیتوانی جێبەجێ بکرێت.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "پرسیار لە Nora"),
    ("Nora, the Neoffice assistant", "Nora، یاریدەدەری Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "ئامرازێکی نیشانەکردن هەڵبژێرە، یان لە سەرەوە بنووسە."),
    ("Resolve", "چارەسەرکردن"),
    ("Reopen", "دووبارە کردنەوە"),
    ("Sort by: {sort}", "ڕیزکردن بەپێی: {sort}"),
    ("Last Opened", "دواین کردنەوە"),
    ("Created", "دروستکراو"),
    ("Files you open show here.", "ئەو پەڕگانەی دەیکەیتەوە لێرە پیشان دەدرێن."),
    ("Search commands", "گەڕان بۆ فەرمانەکان"),
    ("Search commands, tools and panels…", "گەڕان بۆ فەرمانەکان، ئامرازەکان و پانێلەکان…"),
    ("Commands", "فەرمانەکان"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ گەڕان  Enter جێبەجێکردن  Esc داخستن"),
    ("Add tab to group", "زیادکردنی تابلۆ بۆ گرووپ"),
    ("Add tab to new group", "زیادکردنی تابلۆ بۆ گرووپێکی نوێ"),
    ("Close group", "داخستنی گرووپ"),
    ("Duplicate tab", "لەبەرگرتنەوەی تابلۆ"),
    ("Files you open in PdfCraft appear here", "ئەو پەڕگانەی لە PdfCraft دەیکەیتەوە لێرە دەردەکەون"),
    ("Group name", "ناوی گرووپ"),
    ("Move to another group", "گواستنەوە بۆ گرووپێکی تر"),
    ("New group", "گرووپی نوێ"),
    ("New tab in group", "تابلۆی نوێ لە گرووپدا"),
    ("Pin tab", "جێگیرکردنی تابلۆ"),
    ("Remove from group", "لابردن لە گرووپ"),
    ("Split view documents", "بەڵگەنامەکان لە دیدی دابەشکراودا"),
    ("Tab group", "گرووپی تابلۆکان"),
    ("Unpin tab", "لابردنی جێگیرکردنی تابلۆ"),
    ("{name} (pinned)", "{name} (جێگیرکراو)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: کلیک بکە بۆ کۆکردنەوە، کلیکی ڕاست بۆ دەستکاری"),
    ("{name}: Click to expand", "{name}: کلیک بکە بۆ فراوانکردن"),
    ("This document contains 1 interactive form field.", "ئەم بەڵگەنامەیە 1 خانەی فۆڕمی کارلێکی تێدایە."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "دۆخی شاشەی پڕ لەگەڵ بارەی لیست"),
    ("Calculating…", "حیساب دەکرێت…"),
    ("Space usage is unavailable for this file.", "بەکارهێنانی بۆشایی بۆ ئەم فایلە بەردەست نییە."),
    ("My stamps", "مۆرەکانی من"),
    ("Show/Hide", "پیشاندان/شاردنەوە"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "ئەم بەڵگەنامەیە تەنها بۆ بینین لەگەڵ تۆدا هاوبەش کراوە: دەتوانیت بیخوێنیتەوە، تێیدا بگەڕێیت و کۆپی بکەیت، بەڵام ناتوانیت بیگۆڕیت.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "دروستکردنی پسوولەی کڕین"),
    ("Make an expense claim", "دروستکردنی داواکاری خەرجی"),
    ("File it with a customer or a project", "خستنەناو لای کڕیارێک یان پرۆژەیەک"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "لکاندن بکە بە Ctrl+V (⌘V لەسەر Mac): وێبگەڕ ڕێگەی نەدا دەستکاریکەر کلیپبۆرد بخوێنێتەوە.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "وێنەکە کۆپی نەکرا: وێبگەڕ ڕێگەی نەدا دەستکاریکەر بنووسێت بۆ کلیپبۆرد.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "هیچ فایلێکی PDF دروست نەکرا: وێبگەڕ ڕێگەی نەدا دەستکاریکەر کلیپبۆرد بخوێنێتەوە.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "دەق، وێنە یان لێدوانێک هەڵبژێرە بۆ کۆپیکردن"),
    ("Copying isn't available while preparing a form", "کۆپیکردن لە کاتی ئامادەکردنی فۆرمدا بەردەست نییە"),
];
