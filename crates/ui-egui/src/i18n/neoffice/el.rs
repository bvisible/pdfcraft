// //// Neoffice — added file (no upstream equivalent)
//! Greek words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Ο βοηθός Nora δεν είναι ακόμη διαθέσιμος σε αυτήν την έκδοση"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Ο βοηθός Nora περιμένει να ολοκληρώσετε αυτό που κάνετε στο έγγραφο."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "Απαντήστε σε αυτή την κάρτα στη συνομιλία της Nora στο Neoffice: το NeoPDF δεν μπορεί ακόμη να την επεξεργαστεί.",
    ),
    ("There is no document open for Nora to work in.", "Δεν υπάρχει ανοιχτό έγγραφο στο οποίο να μπορεί να εργαστεί ο βοηθός Nora."),
    ("`{command}` is refused: Nora may not run it.", "Η εντολή `{command}` απορρίπτεται: ο βοηθός Nora δεν έχει δικαίωμα να την εκτελέσει."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "Η εντολή `{command}` δεν μπορεί να εκτελεστεί από τον βοηθό Nora στο NeoPDF: λειτουργεί μόνο μέσω της διεπαφής.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "Η εντολή `{command}` υπάρχει σε πολλά εργαλεία ({tools}): επιλέξτε ποιο εργαλείο να εκτελεστεί.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}` δεν είναι εντολή του NeoPDF: το command_list εμφανίζει τις εντολές που μπορεί να εκτελέσει ο βοηθός Nora.",
    ),
    (
        "`{command}` is refused: its parameters are nested too deeply.",
        "Η εντολή `{command}` απορρίπτεται: οι παράμετροί της είναι εμφωλευμένες υπερβολικά βαθιά.",
    ),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "Η εντολή `{command}` απορρίπτεται: το `{key}` θα έφτανε σε ένα αρχείο του υπολογιστή.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "Η εντολή `{command}` απορρίπτεται: το `{key}` είναι κωδικός πρόσβασης, τον οποίο εισάγετε μόνο εσείς.",
    ),
    ("The parameters of `{command}` must be an object.", "Οι παράμετροι της εντολής `{command}` πρέπει να είναι ένα αντικείμενο."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Ο βοηθός Nora εργάζεται στο έγγραφο που είναι ανοιχτό σε αυτό το παράθυρο: το `doc` αναφέρεται σε άλλο έγγραφο.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "Η εντολή `{command}` απέτυχε απροσδόκητα ({error}). Το έγγραφο δεν άλλαξε.",
    ),
    ("Commands in one batch: {count} at most.", "Εντολές σε μία παρτίδα: το πολύ {count}."),
    ("`{command}` failed: {error}", "Η εντολή `{command}` απέτυχε: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "Εμφανίσεις «{text}» στο έγγραφο: {count} (και όχι {occurrence})."),
    ("“{text}” is not in the first {pages} pages of the document.", "«{text}» δεν υπάρχει στις πρώτες {pages} σελίδες του εγγράφου."),
    ("“{text}” is not in the document.", "«{text}» δεν υπάρχει στο έγγραφο."),
    ("There is no text to type.", "Δεν υπάρχει κείμενο για πληκτρολόγηση."),
    ("There is no page {page}: the last page is {count}.", "Δεν υπάρχει η σελίδα {page}: η τελευταία είναι η σελίδα {count}."),
    ("{name} was not saved: {why}", "Το αρχείο {name} δεν αποθηκεύτηκε: {why}"),
    ("Nora has nothing left to undo.", "Ο βοηθός Nora δεν έχει πλέον τίποτα να αναιρέσει."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Το έγγραφο έχει αλλάξει μετά την τελευταία αλλαγή του βοηθού Nora: χρησιμοποιήστε αντί αυτού την Αναίρεση του επεξεργαστή.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "Η αναίρεση απέτυχε στο βήμα {step} από {count}: {error}"),
    ("New conversation", "Νέα συνομιλία"),
    ("Undo the last change Nora made to the document", "Αναίρεση της τελευταίας αλλαγής που έκανε ο βοηθός Nora στο έγγραφο"),
    ("Ask Nora…", "Ρωτήστε τον βοηθό Nora…"),
    ("Send", "Αποστολή"),
    ("Nora is working…", "Ο βοηθός Nora εργάζεται…"),
    (
        "Ask Nora to read, summarize, fill in or annotate your document.",
        "Ζητήστε από τον βοηθό Nora να διαβάσει, να συνοψίσει, να συμπληρώσει ή να προσθέσει σημειώσεις στο έγγραφό σας.",
    ),
    ("Nora wants to:", "Ο βοηθός Nora θέλει να:"),
    ("Refuse", "Άρνηση"),
    ("Read the document", "Ανάγνωση του εγγράφου"),
    ("Run {command}", "Εκτέλεση {command}"),
    ("Run several commands ({count})", "Εκτέλεση πολλών εντολών ({count})"),
    ("Select “{text}”", "Επιλογή «{text}»"),
    ("Type “{text}”", "Πληκτρολόγηση «{text}»"),
    ("Look at page {page}", "Προβολή της σελίδας {page}"),
    ("Save the document", "Αποθήκευση του εγγράφου"),
    ("Undo the last change", "Αναίρεση της τελευταίας αλλαγής"),
    ("Assistant", "Βοηθός"),
    ("Show the Nora assistant pane (experimental)", "Εμφάνιση του πίνακα του βοηθού Nora (πειραματικό)"),
    ("Nora assistant", "Βοηθός Nora"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "Η εντολή `{command}` απορρίπτεται: μόνο εσείς μπορείτε να προσθέσετε την υπογραφή και τη μονογραφή σας.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "Η εντολή `{command}` απορρίπτεται: οι ρυθμίσεις ασφαλείας του εγγράφου απαγορεύουν την αντιγραφή του κειμένου του.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Η αλλαγή του βοηθού Nora είναι πολύ παλιά για να αναιρεθεί ολόκληρη: χρησιμοποιήστε αντί αυτού την Αναίρεση του επεξεργαστή.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "Διακοπή"),
    ("Stopped.", "Διακόπηκε."),
    ("Nora did not answer in time.", "Ο βοηθός Nora δεν απάντησε εγκαίρως."),
    (
        "Nora could not be reached. Check the connection and try again.",
        "Δεν ήταν δυνατή η σύνδεση με τον βοηθό Nora. Ελέγξτε τη σύνδεση και δοκιμάστε ξανά.",
    ),
    ("Your session has expired. Sign in again.", "Η συνεδρία σας έληξε. Συνδεθείτε ξανά."),
    (
        "The server could not answer (error {status}). Try again in a moment.",
        "Ο διακομιστής δεν μπόρεσε να απαντήσει (σφάλμα {status}). Δοκιμάστε ξανά σε λίγο.",
    ),
    ("Nora's answer could not be read.", "Η απάντηση του βοηθού Nora δεν μπόρεσε να διαβαστεί."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    (
        "This tab was in the background: Nora could not act in the document.",
        "Αυτή η καρτέλα ήταν σε δεύτερο πλάνο: ο βοηθός Nora δεν μπόρεσε να ενεργήσει στο έγγραφο.",
    ),
    ("Resume", "Επανάληψη"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "Δεν έγινε τίποτα στο έγγραφο: ο βοηθός Nora δεν μπόρεσε να ενεργήσει σε αυτό έγκαιρα. Ζητήστε ξανά, αν το χρειάζεστε ακόμη.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "Δεν έγιναν όλα: ένα μέρος δεν μπόρεσε να εκτελεστεί στο έγγραφο έγκαιρα.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Ρωτήστε τη Nora"),
    ("Nora, the Neoffice assistant", "Nora, η βοηθός του Neoffice"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "Επιλέξτε ένα εργαλείο σχολιασμού ή γράψτε παραπάνω."),
    ("Resolve", "Επίλυση"),
    ("Reopen", "Επανάνοιγμα"),
    ("Sort by: {sort}", "Ταξινόμηση κατά: {sort}"),
    ("Last Opened", "Τελευταίο άνοιγμα"),
    ("Created", "Δημιουργήθηκε"),
    ("Files you open show here.", "Εδώ εμφανίζονται τα αρχεία που ανοίγετε."),
    ("Search commands", "Αναζήτηση εντολών"),
    ("Search commands, tools and panels…", "Αναζήτηση εντολών, εργαλείων και πάνελ…"),
    ("Commands", "Εντολές"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ πλοήγηση  Enter εκτέλεση  Esc κλείσιμο"),
    ("Add tab to group", "Προσθήκη καρτέλας στην ομάδα"),
    ("Add tab to new group", "Προσθήκη καρτέλας σε νέα ομάδα"),
    ("Close group", "Κλείσιμο ομάδας"),
    ("Duplicate tab", "Διπλότυπο καρτέλας"),
    ("Files you open in PdfCraft appear here", "Τα αρχεία που ανοίγετε στο PdfCraft εμφανίζονται εδώ"),
    ("Group name", "Όνομα ομάδας"),
    ("Move to another group", "Μετακίνηση σε άλλη ομάδα"),
    ("New group", "Νέα ομάδα"),
    ("New tab in group", "Νέα καρτέλα στην ομάδα"),
    ("Pin tab", "Καρφίτσωμα καρτέλας"),
    ("Remove from group", "Αφαίρεση από την ομάδα"),
    ("Split view documents", "Έγγραφα σε διαιρεμένη προβολή"),
    ("Tab group", "Ομάδα καρτελών"),
    ("Unpin tab", "Ξεκαρφίτσωμα καρτέλας"),
    ("{name} (pinned)", "{name} (καρφιτσωμένο)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: Κλικ για σύμπτυξη, δεξί κλικ για επεξεργασία"),
    ("{name}: Click to expand", "{name}: Κλικ για ανάπτυξη"),
    ("This document contains 1 interactive form field.", "Το έγγραφο περιέχει 1 διαδραστικό πεδίο φόρμας."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "Λειτουργία πλήρους οθόνης με γραμμή μενού"),
    ("Calculating…", "Γίνεται υπολογισμός…"),
    ("Space usage is unavailable for this file.", "Η χρήση χώρου δεν είναι διαθέσιμη για αυτό το αρχείο."),
    ("My stamps", "Οι σφραγίδες μου"),
    ("Show/Hide", "Εμφάνιση/Απόκρυψη"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "Αυτό το έγγραφο κοινοποιείται σε εσάς μόνο για προβολή: μπορείτε να το διαβάσετε, να αναζητήσετε μέσα σε αυτό και να το αντιγράψετε, αλλά όχι να το αλλάξετε.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "Δημιουργία τιμολογίου αγοράς"),
    ("Make an expense claim", "Υποβολή εξόδων"),
    ("File it with a customer or a project", "Αρχειοθέτηση σε πελάτη ή έργο"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Επικολλήστε με Ctrl+V (⌘V σε Mac): το πρόγραμμα περιήγησης δεν επέτρεψε στον επεξεργαστή να διαβάσει το πρόχειρο.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "Η εικόνα δεν αντιγράφηκε: το πρόγραμμα περιήγησης δεν επέτρεψε στον επεξεργαστή να γράψει στο πρόχειρο.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "Δεν δημιουργήθηκε PDF: το πρόγραμμα περιήγησης δεν επέτρεψε στον επεξεργαστή να διαβάσει το πρόχειρο.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "Επιλέξτε κείμενο, εικόνα ή σχόλιο για αντιγραφή"),
    ("Copying isn't available while preparing a form", "Η αντιγραφή δεν είναι διαθέσιμη κατά την προετοιμασία φόρμας"),
];
