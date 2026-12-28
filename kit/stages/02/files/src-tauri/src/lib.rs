mod document;
mod linked;
#[cfg(any(windows, test))]
mod windows_webview;

use document::{DocumentStore, FileError, NativeDocument};
use std::{
path::{Path},
    sync::{
        atomic::{AtomicBool, Ordering},
        Mutex,
    },
};
#[cfg(target_os = "macos")]
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem, Submenu};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;

#[derive(Default)]
struct AppState {
    documents: Mutex<DocumentStore>,
    quitting: Mutex<Option<Vec<String>>>,
    allow_exit: AtomicBool,
}

fn lock_error() -> FileError {
    FileError::new(
        "STATE_ERROR",
        "파일 상태를 확인하지 못했습니다. 앱을 다시 열어 주세요.",
    )
}

#[tauri::command]
async fn pick_and_open(app: AppHandle) -> Result<Option<NativeDocument>, FileError> {
    tauri::async_runtime::spawn_blocking(move || {
        let selected = app
            .dialog()
            .file()
            .set_title("마크다운 파일 열기")
            .add_filter("Markdown", &["md", "markdown"])
            .blocking_pick_file();
        let Some(selected) = selected else {
            return Ok(None);
        };
        let path = selected
            .into_path()
            .map_err(|_| FileError::new("INVALID_PATH", "로컬 파일을 선택해 주세요."))?;
        let state = app.state::<AppState>();
        let result = state
            .documents
            .lock()
            .map_err(|_| lock_error())?
            .open(&path)?;
        Ok(Some(result))
    })
    .await
    .map_err(|_| lock_error())?
}

#[tauri::command]
async fn open_path(app: AppHandle, path: String) -> Result<NativeDocument, FileError> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let result = state
            .documents
            .lock()
            .map_err(|_| lock_error())?
            .open(Path::new(&path));
        result
    })
    .await
    .map_err(|_| lock_error())?
}

#[tauri::command]
async fn save_document(
    app: AppHandle,
    path: String,
    expected_revision: String,
    content: String,
) -> Result<NativeDocument, FileError> {
    tauri::async_runtime::spawn_blocking(move || {
        let state = app.state::<AppState>();
        let result = state.documents.lock().map_err(|_| lock_error())?.save(
            Path::new(&path),
            &expected_revision,
            &content,
        );
        result
    })
    .await
    .map_err(|_| lock_error())?
}

#[tauri::command]
async fn save_document_as(
    app: AppHandle,
    content: String,
    default_path: Option<String>,
) -> Result<Option<NativeDocument>, FileError> {
    tauri::async_runtime::spawn_blocking(move || {
        let mut dialog = app
            .dialog()
            .file()
            .set_title("마크다운 저장")
            .add_filter("Markdown", &["md", "markdown"])
            .set_file_name("제목 없음.md");
        if let Some(default) = default_path.as_deref() {
            let path = Path::new(default);
            if let Some(parent) = path.parent().filter(|p| p.is_dir()) {
                dialog = dialog.set_directory(parent);
            }
            if let Some(name) = path.file_name().and_then(|s| s.to_str()) {
                dialog = dialog.set_file_name(name);
            }
        }
        let Some(selected) = dialog.blocking_save_file() else {
            return Ok(None);
        };
        let mut path = selected
            .into_path()
            .map_err(|_| FileError::new("INVALID_PATH", "로컬 저장 폴더를 선택해 주세요."))?;
        let appended_extension = path.extension().is_none();
        if appended_extension {
            path.set_extension("md");
        }
        // If we supplied the extension ourselves, the native panel may not have
        // checked that final name. Require an explicit replacement confirmation.
        if appended_extension && path.exists() {
            let approved = app
                .dialog()
                .message("같은 이름의 .md 파일이 있습니다. 이 파일을 덮어쓸까요?")
                .title("파일 교체 확인")
                .kind(tauri_plugin_dialog::MessageDialogKind::Warning)
                .buttons(tauri_plugin_dialog::MessageDialogButtons::OkCancelCustom(
                    "덮어쓰기".into(),
                    "취소".into(),
                ))
                .blocking_show();
            if !approved {
                return Ok(None);
            }
        }
        // The native Save dialog obtains user confirmation for replacing an existing
        // destination. Snapshot its bytes immediately; atomic save checks them again.
        let expected = document::existing_revision(&path)?;
        let state = app.state::<AppState>();
        let saved = state.documents.lock().map_err(|_| lock_error())?.save_as(
            &path,
            &content,
            default_path.as_deref().map(Path::new),
            expected.as_deref(),
        )?;
        Ok(Some(saved))
    })
    .await
    .map_err(|_| lock_error())?
}

#[cfg(target_os = "macos")]
fn build_menu(app: &AppHandle) -> tauri::Result<Menu<tauri::Wry>> {
    let application = Submenu::with_items(
        app,
        "마크다움",
        true,
        &[
            &PredefinedMenuItem::about(app, Some("마크다움에 관하여"), None)?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::services(app, Some("서비스"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::hide(app, Some("마크다움 가리기"))?,
            &PredefinedMenuItem::hide_others(app, Some("기타 가리기"))?,
            &PredefinedMenuItem::show_all(app, Some("모두 보기"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "quit", "마크다움 종료", true, Some("CmdOrCtrl+Q"))?,
        ],
    )?;
    let file = Submenu::with_items(
        app,
        "파일",
        true,
        &[
            &MenuItem::with_id(app, "new", "새 문서", true, Some("CmdOrCtrl+N"))?,
            &MenuItem::with_id(app, "open", "열기…", true, Some("CmdOrCtrl+O"))?,
            &MenuItem::with_id(app, "reload", "새로고침", true, Some("CmdOrCtrl+R"))?,
            &MenuItem::with_id(app, "duplicate", "같은 문서 새 창", true, None::<&str>)?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "save", "저장", true, Some("CmdOrCtrl+S"))?,
            &MenuItem::with_id(
                app,
                "save-as",
                "다른 이름으로 저장…",
                true,
                Some("CmdOrCtrl+Shift+S"),
            )?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "close", "닫기", true, Some("CmdOrCtrl+W"))?,
        ],
    )?;
    let edit = Submenu::with_items(
        app,
        "편집",
        true,
        &[
            &PredefinedMenuItem::undo(app, Some("실행 취소"))?,
            &PredefinedMenuItem::redo(app, Some("다시 실행"))?,
            &PredefinedMenuItem::separator(app)?,
            &PredefinedMenuItem::cut(app, Some("오려두기"))?,
            &PredefinedMenuItem::copy(app, Some("복사하기"))?,
            &PredefinedMenuItem::paste(app, Some("붙여넣기"))?,
            &PredefinedMenuItem::select_all(app, Some("모두 선택"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "find", "문서에서 찾기…", true, Some("CmdOrCtrl+F"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(
                app,
                "toggle-edit",
                "편집/완료 전환",
                true,
                Some("CmdOrCtrl+Enter"),
            )?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "보기",
        true,
        &[
            &MenuItem::with_id(app, "sidebar", "사이드바", true, Some("CmdOrCtrl+Backslash"))?,
            &PredefinedMenuItem::separator(app)?,
            &MenuItem::with_id(app, "zoom-in", "확대", true, Some("CmdOrCtrl+="))?,
            &MenuItem::with_id(app, "zoom-out", "축소", true, Some("CmdOrCtrl+-"))?,
            &MenuItem::with_id(app, "zoom-reset", "원래 크기 (100%)", true, Some("CmdOrCtrl+0"))?,
        ],
    )?;
    let window = Submenu::with_items(
        app,
        "윈도우",
        true,
        &[
            &PredefinedMenuItem::minimize(app, Some("최소화"))?,
            &PredefinedMenuItem::maximize(app, Some("확대/축소"))?,
            &PredefinedMenuItem::fullscreen(app, Some("전체 화면 시작"))?,
        ],
    )?;
    Menu::with_items(app, &[&application, &file, &edit, &view, &window])
}

pub fn run() {
    let builder = tauri::Builder::default();
    let app = builder
        .manage(AppState::default())
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            pick_and_open,
            open_path,
            save_document,
            save_document_as,
            linked::confirm_close,
            linked::cancel_quit,
            linked::window_shortcut,
        ])
        .setup(|app| {
            // Windows keeps the Mac look: no in-window menu bar; the frontend handles shortcuts.
            #[cfg(target_os = "macos")]
            app.set_menu(build_menu(app.handle())?)?;
            #[cfg(windows)]
            if let Some(window) = app.get_webview_window("main") {
                windows_webview::prepare_webview(&window);
            }
            Ok(())
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "quit" => linked::request_quit(app),
            "close" => { if let Some(label) = linked::active_label(app) { linked::request_close(app, &label); } },
            action @ ("new" | "open" | "reload" | "duplicate" | "find" | "save" | "save-as" | "toggle-edit" | "sidebar" | "zoom-in" | "zoom-out" | "zoom-reset") => {
                if let Some(label) = linked::active_label(app) { let _ = app.emit_to(&label, "menu-action", action); }
            }
            _ => {}
        })
        .on_window_event(|window, event| match event {
            tauri::WindowEvent::CloseRequested { api, .. } => {
                api.prevent_close();
                linked::request_close(window.app_handle(), window.label());
            }
            tauri::WindowEvent::Destroyed => linked::destroyed(window.app_handle(), window.label()),
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("마크다움 앱을 초기화하지 못했습니다");
    app.run(|app, event| match event {
        tauri::RunEvent::ExitRequested { api, .. } => {
            if !app.state::<AppState>().allow_exit.load(Ordering::SeqCst) {
                api.prevent_exit();
                linked::request_quit(app);
            }
        }
        _ => {}
    });
}
