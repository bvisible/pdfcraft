// //// Neoffice — added file (no upstream equivalent)
//! Korean words of the Nora assistant pane, its switch in Preferences and its command: English source, then translation
//! (written by a language model for the fork, not separately native-reviewed). Read by `super::plain`.

pub(super) const ROWS: &[(&str, &str)] = &[
    // the Nora assistant pane (nora_pane.rs), its switch in Preferences and its command `ui.nora`.
    ("Nora isn't available in this version yet", "Nora는 아직 이 버전에서 사용할 수 없습니다"),
    ("Nora is waiting for you to finish what you are doing in the document.", "Nora는 문서에서 하고 계신 작업이 끝나기를 기다리고 있습니다."),
    (
        "Answer this card in Nora's chat in Neoffice: NeoPDF does not take it yet.",
        "이 카드에는 Neoffice의 Nora 채팅에서 응답해 주세요. NeoPDF는 아직 이 응답을 처리할 수 없습니다.",
    ),
    ("There is no document open for Nora to work in.", "Nora가 작업할 수 있는 열린 문서가 없습니다."),
    ("`{command}` is refused: Nora may not run it.", "`{command}` 명령은 거부되었습니다: Nora는 이 명령을 실행할 수 없습니다."),
    (
        "`{command}` can't be run by Nora in NeoPDF: it works only through the interface.",
        "`{command}` 명령은 NeoPDF에서 Nora가 실행할 수 없습니다. 인터페이스를 통해서만 작동합니다.",
    ),
    (
        "`{command}` is played by several tools ({tools}): name the one to run.",
        "`{command}` 명령은 여러 도구({tools})에서 제공됩니다. 실행할 도구를 지정하세요.",
    ),
    (
        "`{command}` is not a command of NeoPDF: command_list lists the ones Nora can run.",
        "`{command}`은(는) NeoPDF의 명령이 아닙니다. command_list에 Nora가 실행할 수 있는 명령이 나열되어 있습니다.",
    ),
    ("`{command}` is refused: its parameters are nested too deeply.", "`{command}` 명령은 거부되었습니다: 매개변수가 너무 깊게 중첩되어 있습니다."),
    (
        "`{command}` is refused: `{key}` would reach a file of the computer.",
        "`{command}` 명령은 거부되었습니다: `{key}`가 컴퓨터의 파일에 접근하게 됩니다.",
    ),
    (
        "`{command}` is refused: `{key}` is a password, which only you enter.",
        "`{command}` 명령은 거부되었습니다: `{key}`는 암호이므로 사용자만 입력합니다.",
    ),
    ("The parameters of `{command}` must be an object.", "`{command}`의 매개변수는 객체여야 합니다."),
    (
        "Nora works in the document open in this window: `doc` names another one.",
        "Nora는 이 창에 열린 문서에서 작업합니다. `doc`은(는) 다른 문서를 가리킵니다.",
    ),
    (
        "`{command}` failed unexpectedly ({error}); the document was not changed.",
        "`{command}` 명령이 예기치 않게 실패했습니다({error}). 문서는 변경되지 않았습니다.",
    ),
    ("Commands in one batch: {count} at most.", "한 번에 실행하는 명령: 최대 {count}개."),
    ("`{command}` failed: {error}", "`{command}` 명령이 실패했습니다: {error}"),
    ("Occurrences of “{text}” in the document: {count} (not {occurrence}).", "문서에서 “{text}”의 출현 횟수: {count}회 ({occurrence}회가 아님)."),
    ("“{text}” is not in the first {pages} pages of the document.", "“{text}”이(가) 문서의 처음 {pages}페이지에 없습니다."),
    ("“{text}” is not in the document.", "“{text}”이(가) 문서에 없습니다."),
    ("There is no text to type.", "입력할 텍스트가 없습니다."),
    ("There is no page {page}: the last page is {count}.", "{page}페이지는 없습니다. 마지막 페이지는 {count}페이지입니다."),
    ("{name} was not saved: {why}", "{name}이(가) 저장되지 않았습니다: {why}"),
    ("Nora has nothing left to undo.", "Nora가 실행 취소할 항목이 더 없습니다."),
    (
        "The document has changed since Nora's last change: use Undo in the editor instead.",
        "Nora의 마지막 변경 이후 문서가 바뀌었습니다. 대신 편집기의 실행 취소를 사용하세요.",
    ),
    ("Undo failed at step {step} of {count}: {error}", "{count}단계 중 {step}단계에서 실행 취소가 실패했습니다: {error}"),
    ("New conversation", "새 대화"),
    ("Undo the last change Nora made to the document", "문서에서 Nora가 한 마지막 변경을 실행 취소"),
    ("Ask Nora…", "Nora에게 질문…"),
    ("Send", "보내기"),
    ("Nora is working…", "Nora가 작업 중…"),
    ("Ask Nora to read, summarize, fill in or annotate your document.", "Nora에게 문서를 읽고, 요약하고, 채우거나 주석을 달아 달라고 요청하세요."),
    ("Nora wants to:", "Nora가 다음을 원합니다:"),
    ("Refuse", "거부"),
    ("Read the document", "문서 읽기"),
    ("Run {command}", "{command} 실행"),
    ("Run several commands ({count})", "여러 명령 실행 ({count})"),
    ("Select “{text}”", "“{text}” 선택"),
    ("Type “{text}”", "“{text}” 입력"),
    ("Look at page {page}", "{page}페이지 보기"),
    ("Save the document", "문서 저장"),
    ("Undo the last change", "마지막 변경 실행 취소"),
    ("Assistant", "어시스턴트"),
    ("Show the Nora assistant pane (experimental)", "Nora 어시스턴트 패널 표시 (실험적)"),
    ("Nora assistant", "Nora 어시스턴트"),
    // the Nora assistant pane (nora_pane.rs): what it refuses, and its Undo of an old change.
    (
        "`{command}` is refused: your signature and initials are yours to add.",
        "`{command}` 명령은 거부되었습니다: 서명과 이니셜은 사용자만 추가할 수 있습니다.",
    ),
    (
        "`{command}` is refused: this document's security forbids copying its text.",
        "`{command}` 명령은 거부되었습니다: 이 문서의 보안 설정이 텍스트 복사를 금지합니다.",
    ),
    (
        "Nora's change is too old to be taken back whole: use Undo in the editor instead.",
        "Nora의 변경 사항이 너무 오래되어 전체를 되돌릴 수 없습니다. 대신 편집기의 실행 취소를 사용하세요.",
    ),
    // the Nora assistant pane (nora_pane.rs): its Stop button, and its words for a failure of the connection to Nora (craft-libs adbcef6).
    ("Stop", "중지"),
    ("Stopped.", "중지되었습니다."),
    ("Nora did not answer in time.", "Nora가 제시간에 응답하지 않았습니다."),
    ("Nora could not be reached. Check the connection and try again.", "Nora에 연결할 수 없습니다. 연결을 확인하고 다시 시도하세요."),
    ("Your session has expired. Sign in again.", "세션이 만료되었습니다. 다시 로그인하세요."),
    ("The server could not answer (error {status}). Try again in a moment.", "서버가 응답하지 못했습니다(오류 {status}). 잠시 후 다시 시도하세요."),
    ("Nora's answer could not be read.", "Nora의 응답을 읽을 수 없습니다."),
    // the Nora assistant pane (nora_pane.rs): a request a tab in the background kept from acting, and a reply that could not act in time (craft-libs 620d408).
    ("This tab was in the background: Nora could not act in the document.", "이 탭은 백그라운드에 있어서 Nora가 문서에서 작업할 수 없었습니다."),
    ("Resume", "재개"),
    (
        "Nothing was done in the document: Nora could not act in it in time. Ask again if you still need it.",
        "문서에서 아무 작업도 실행되지 않았습니다. Nora가 제때 작업할 수 없었습니다. 여전히 필요하면 다시 요청하세요.",
    ),
    (
        "Not all of this was done: part of it could not run in the document in time.",
        "모든 작업이 실행된 것은 아닙니다. 일부는 제때 문서에서 실행되지 못했습니다.",
    ),
    // the Nora assistant pane (nora_pane.rs): Nora's button in the top bar, which opens and closes it (craft-libs launcher).
    ("Ask Nora", "Nora에게 문의"),
    ("Nora, the Neoffice assistant", "Nora, Neoffice 어시스턴트"),
    // upstream's words that craft-i18n has no row for (the tester of 01.12): the comments panel, the start screen, the command
    // palette (craft-libs' word sets, read from the catalogs `with_our_rows` feeds), the document tabs and their groups, and the
    // form notice of a single field. Haiku, 01.12.2026.
    ("Pick an annotation tool, or type above.", "주석 도구를 선택하거나 위에 입력하세요."),
    ("Resolve", "해결됨으로 표시"),
    ("Reopen", "다시 열기"),
    ("Sort by: {sort}", "정렬 기준: {sort}"),
    ("Last Opened", "마지막으로 연 날짜"),
    ("Created", "생성 날짜"),
    ("Files you open show here.", "열어 본 파일이 여기에 표시됩니다."),
    ("Search commands", "명령 검색"),
    ("Search commands, tools and panels…", "명령, 도구, 패널 검색…"),
    ("Commands", "명령"),
    ("↑↓ navigate  Enter run  Esc close", "↑↓ 이동  Enter 실행  Esc 닫기"),
    ("Add tab to group", "그룹에 탭 추가"),
    ("Add tab to new group", "새 그룹에 탭 추가"),
    ("Close group", "그룹 닫기"),
    ("Duplicate tab", "탭 복제"),
    ("Files you open in PdfCraft appear here", "PdfCraft에서 연 파일이 여기에 표시됩니다"),
    ("Group name", "그룹 이름"),
    ("Move to another group", "다른 그룹으로 이동"),
    ("New group", "새 그룹"),
    ("New tab in group", "그룹에 새 탭"),
    ("Pin tab", "탭 고정"),
    ("Remove from group", "그룹에서 제거"),
    ("Split view documents", "분할 보기 문서"),
    ("Tab group", "탭 그룹"),
    ("Unpin tab", "탭 고정 해제"),
    ("{name} (pinned)", "{name} (고정됨)"),
    ("{name}: Click to collapse, right-click to edit", "{name}: 클릭하여 접기, 마우스 오른쪽 버튼을 클릭하여 편집"),
    ("{name}: Click to expand", "{name}: 클릭하여 펼치기"),
    ("This document contains 1 interactive form field.", "이 문서에는 대화형 양식 필드가 1개 있습니다."),
    // upstream's words of 0.23.2 (the View menu, the space audit, the stamps' category) that craft-i18n has no row for, or not in
    // every language. Haiku, 24.12.2026.
    ("Full screen mode with menu bar", "메뉴 막대가 있는 전체 화면 모드"),
    ("Calculating…", "계산 중…"),
    ("Space usage is unavailable for this file.", "이 파일의 공간 사용량을 표시할 수 없습니다."),
    ("My stamps", "내 스탬프"),
    ("Show/Hide", "표시/숨기기"),
    // a file its page gives to be read only (host_guard.rs). Haiku, 26.12.2026.
    (
        "This document is shared with you to view: you can read, search and copy it, not change it.",
        "이 문서는 보기 전용으로 공유되었습니다: 읽고, 검색하고, 복사할 수 있지만 변경할 수는 없습니다.",
    ),
    // Nora's ready requests on a file of the Drive (nora_pane.rs). Haiku, 26.12.2026.
    ("Create the purchase invoice", "매입 송장 만들기"),
    ("Make an expense claim", "경비 청구 만들기"),
    ("File it with a customer or a project", "고객 또는 프로젝트에 보관"),
    // a menu's Paste the browser refused (browser_paste.rs).
    (
        "Paste with Ctrl+V (⌘V on a Mac): the browser did not let the editor read the clipboard.",
        "Ctrl+V(Mac에서는 ⌘V)로 붙여넣으세요: 브라우저가 편집기에서 클립보드를 읽도록 허용하지 않았습니다.",
    ),
    // a picture the browser did not take (browser_copy.rs), a new PDF it did not let read the clipboard (browser_paste.rs).
    (
        "The image was not copied: the browser did not let the editor write to the clipboard.",
        "이미지가 복사되지 않았습니다: 브라우저가 편집기에서 클립보드에 쓰도록 허용하지 않았습니다.",
    ),
    (
        "No PDF was created: the browser did not let the editor read the clipboard.",
        "PDF가 만들어지지 않았습니다: 브라우저가 편집기에서 클립보드를 읽도록 허용하지 않았습니다.",
    ),
    // Copy with nothing to copy: upstream's words (commands.rs, #8557), which its catalogs do not translate yet. Haiku, 29.12.2026.
    ("Select text, a picture or a comment to copy", "복사할 텍스트, 이미지 또는 댓글을 선택하십시오"),
    ("Copying isn't available while preparing a form", "양식을 준비하는 동안에는 복사할 수 없습니다"),
];
