// //// Neoffice — added file (no upstream equivalent)
//! Polish words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora nie jest jeszcze dostępna w tej wersji"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora czeka na zakończenie bieżących czynności w dokumencie."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Odpowiedz na tę kartę w czacie Nora w Neoffice: NeoPDF jeszcze tego nie obsługuje.",
    ),
    ("There is no document open for Nora to work in.", "Nie ma otwartego dokumentu, w którym Nora może pracować."),
    ("`{command}` is refused: Nora may not run it.", "Polecenie `{command}` zostało odrzucone: Nora nie może go uruchomić."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Polecenie `{command}` nie może zostać uruchomione przez asystenta Nora w NeoPDF: działa tylko przez interfejs.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Polecenie `{command}` jest obsługiwane przez kilka narzędzi ({tools}): należy wskazać, które z nich uruchomić.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` nie jest poleceniem NeoPDF: command_list wymienia polecenia, które Nora może uruchomić.",
    ),
    (
        "`{command}` is refused: its parameters are nested too deeply.",
        "Polecenie `{command}` zostało odrzucone: jego parametry są zagnieżdżone zbyt głęboko.",
    ),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Polecenie `{command}` zostało odrzucone: przez `{key}` uzyskano by dostęp do pliku na komputerze.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Polecenie `{command}` zostało odrzucone: `{key}` jest hasłem, które podaje wyłącznie użytkownik.",
    ),
    ("The parameters of `{command}` must be an object.", "Parametry polecenia `{command}` muszą być obiektem."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora pracuje w dokumencie otwartym w tym oknie: `doc` wskazuje inny dokument.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Polecenie `{command}` zakończyło się nieoczekiwanym błędem ({error}); dokument nie został zmieniony.",
    ),
    ("Commands in one batch: {count} at most.", "Polecenia w jednej partii: co najwyżej {count}."),
    ("`{command}` failed: {error}", "Polecenie `{command}` nie powiodło się: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Wystąpienia „{text}” w dokumencie: {count} (a nie {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "W pierwszych {pages} stronach dokumentu nie ma „{text}”."),
    ("“{text}” is not in the document.", "W dokumencie nie ma „{text}”."),
    ("There is no text to type.", "Brak tekstu do wpisania."),
    ("There is no page {page}: the last page is {count}.", "Nie ma strony {page}. Ostatnia strona: {count}."),
    ("{name} was not saved: {why}", "Plik {name} nie został zapisany: {why}"),
    ("Nora has nothing left to undo.", "Nora nie ma już nic do cofnięcia."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Dokument zmienił się od ostatniej zmiany asystenta Nora: zamiast tego w edytorze należy użyć „Cofnij”.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Cofnięcie nie powiodło się na kroku {step} z {count}: {error}"),
    ("New conversation", "Nowa rozmowa"),
    ("Undo the last change Nora made to the document", "Cofnięcie ostatniej zmiany, którą Nora wprowadziła w dokumencie"),
    ("Ask Nora…", "Zapytaj asystenta Nora…"),
    ("Send", "Wyślij"),
    ("Nora is working…", "Nora pracuje…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Poproś asystenta Nora o przeczytanie, streszczenie, wypełnienie lub dodanie uwag do dokumentu.",
    ),
    ("Nora wants to:", "Nora chce:"),
    ("Refuse", "Odmów"),
    ("Read the document", "Przeczytaj dokument"),
    ("Run {command}", "Uruchom {command}"),
    ("Run several commands ({count})", "Uruchom kilka poleceń ({count})"),
    ("Select “{text}”", "Zaznacz „{text}”"),
    ("Type “{text}”", "Wpisz „{text}”"),
    ("Look at page {page}", "Zobacz stronę {page}"),
    ("Save the document", "Zapisz dokument"),
    ("Undo the last change", "Cofnij ostatnią zmianę"),
    ("Assistant", "Asystent"),
    ("Show the Nora assistant pane (experimental)", "Pokaż panel asystenta Nora (eksperymentalny)"),
    ("Nora assistant", "Asystent Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Polecenie `{command}` zostało odrzucone: dodanie podpisu i inicjałów należy wyłącznie do użytkownika.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Polecenie `{command}` zostało odrzucone: zabezpieczenia tego dokumentu zabraniają kopiowania jego tekstu.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Zmiana asystenta Nora jest zbyt stara, by cofnąć ją w całości: zamiast tego w edytorze należy użyć „Cofnij”.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Zatrzymaj"),
    ("Stopped.", "Zatrzymano."),
    ("Nora did not answer in time.", "Nora nie odpowiedziała na czas."),
    ("Nora could not be reached. Check the connection and try again.", "Nie udało się połączyć z Nora. Sprawdź połączenie i spróbuj ponownie."),
    ("Your session has expired. Sign in again.", "Sesja wygasła. Zaloguj się ponownie."),
    ("The server could not answer (error {status}). Try again in a moment.", "Serwer nie odpowiedział (błąd {status}). Spróbuj ponownie za chwilę."),
    ("Nora's answer could not be read.", "Nie udało się odczytać odpowiedzi Nora."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "Ta karta była w tle: Nora nie mogła wykonać działania w dokumencie."),
    ("Resume", "Wznów"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Nic nie zostało zrobione w dokumencie: Nora nie zdążyła tam nic wykonać. Jeśli nadal tego potrzebujesz, zapytaj ponownie.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Nie wszystko zostało wykonane: część tych działań nie mogła zostać uruchomiona w dokumencie na czas.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Zapytaj Norę"),
    ("Nora, the Neoffice assistant", "Nora, asystentka Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Wybierz narzędzie adnotacji lub wpisz komentarz powyżej."),
    ("Resolve", "Oznacz jako rozwiązane"),
    ("Reopen", "Otwórz ponownie"),
    ("Sort by: {sort}", "Sortuj według: {sort}"),
    ("Last Opened", "Ostatnio otwierane"),
    ("Created", "Utworzono"),
    ("Files you open show here.", "Tutaj pojawią się otwierane pliki."),
    ("Search commands", "Szukaj poleceń"),
    ("Search commands, tools and panels…", "Szukaj poleceń, narzędzi i paneli…"),
    ("Commands", "Polecenia"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ nawigacja  Enter uruchom  Esc zamknij"),
    ("Add tab to group", "Dodaj kartę do grupy"),
    ("Add tab to new group", "Dodaj kartę do nowej grupy"),
    ("Close group", "Zamknij grupę"),
    ("Duplicate tab", "Duplikuj kartę"),
    ("Files you open in PdfCraft appear here", "Pliki otwarte w PdfCraft pojawią się tutaj"),
    ("Group name", "Nazwa grupy"),
    ("Move to another group", "Przenieś do innej grupy"),
    ("New group", "Nowa grupa"),
    ("New tab in group", "Nowa karta w grupie"),
    ("Pin tab", "Przypnij kartę"),
    ("Remove from group", "Usuń z grupy"),
    ("Split view documents", "Dokumenty w widoku podzielonym"),
    ("Tab group", "Grupa kart"),
    ("Unpin tab", "Odepnij kartę"),
    ("{name} (pinned)", "{name} (przypięte)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: kliknij, aby zwinąć, kliknij prawym przyciskiem, aby edytować"),
    ("{name}: Click to expand", "{name}: kliknij, aby rozwinąć"),
    ("This document contains 1 interactive form field.", "Ten dokument zawiera 1 interaktywne pole formularza."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Tryb pełnoekranowy z paskiem menu"),
    ("Calculating…", "Obliczanie…"),
    ("Space usage is unavailable for this file.", "Wykorzystanie miejsca jest niedostępne dla tego pliku."),
    ("My stamps", "Moje stemple"),
    ("Show/Hide", "Pokaż/ukryj"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Ten dokument jest udostępniony tylko do odczytu: można go czytać, przeszukiwać i kopiować, ale nie można go zmieniać.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Utwórz fakturę zakupu"),
    ("Make an expense claim", "Utwórz wniosek o zwrot kosztów"),
    ("File it with a customer or a project", "Zapisz u klienta lub w projekcie"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Wklej, naciskając Ctrl+V (⌘V na Macu): przeglądarka nie pozwoliła edytorowi odczytać schowka.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Obraz nie został skopiowany: przeglądarka nie pozwoliła edytorowi zapisać do schowka.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Nie utworzono PDF-a: przeglądarka nie pozwoliła edytorowi odczytać schowka.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Zaznacz tekst, obraz lub komentarz do skopiowania"),
    ("Copying isn't available while preparing a form", "Kopiowanie jest niedostępne podczas przygotowywania formularza"),
];
