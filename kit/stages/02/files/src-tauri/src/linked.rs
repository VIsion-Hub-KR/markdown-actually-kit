use crate::{document::{FileError}, lock_error, AppState};
use std::sync::atomic::Ordering;
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

pub fn target_label(windows: &[(String, bool)]) -> Option<String> {
    windows.iter().find(|(_, focused)| *focused)
        .or_else(|| windows.iter().find(|(label, _)| label == "main"))
        .or_else(|| windows.first()).map(|(label, _)| label.clone())
}

pub fn active_label(app: &AppHandle) -> Option<String> {
    let mut windows: Vec<_> = app.webview_windows().into_iter().map(|(label, window)| (label, window.is_focused().unwrap_or(false))).collect();
    windows.sort();
    target_label(&windows)
}

pub fn request_close(app: &AppHandle, label: &str) {
    let quitting = app.state::<AppState>().quitting.lock().map(|state| state.is_some()).unwrap_or(false);
    let _ = app.emit_to(label, "close-requested", quitting);
}

fn next_quit(app: &AppHandle) {
    let state = app.state::<AppState>();
    let next = {
        let Ok(mut queue) = state.quitting.lock() else { return; };
        let Some(queue) = queue.as_mut() else { return; };
        queue.retain(|label| app.get_webview_window(label).is_some());
        queue.first().cloned()
    };
    if let Some(label) = next {
        if let Some(window) = app.get_webview_window(&label) { let _ = window.show(); let _ = window.set_focus(); }
        request_close(app, &label);
    } else { state.allow_exit.store(true, Ordering::SeqCst); app.exit(0); }
}

pub fn request_quit(app: &AppHandle) {
    let state = app.state::<AppState>();
    {
        let Ok(mut queue) = state.quitting.lock() else { return; };
        if queue.is_some() { return; }
        let mut labels: Vec<_> = app.webview_windows().into_keys().collect(); labels.sort();
        *queue = Some(labels);
    }
    next_quit(app);
}

#[tauri::command]
pub fn cancel_quit(app: AppHandle) { if let Ok(mut quitting) = app.state::<AppState>().quitting.lock() { *quitting = None; } }

// Ctrl+W / Ctrl+Q on Windows, where there is no app menu to carry them.
#[tauri::command]
pub fn window_shortcut(window: WebviewWindow, app: AppHandle, action: String) -> Result<(), FileError> {
    match action.as_str() {
        "close" => request_close(&app, window.label()),
        "quit" => request_quit(&app),
        _ => return Err(FileError::new("INVALID_ACTION", "지원하지 않는 창 명령입니다.")),
    }
    Ok(())
}

pub fn destroyed(app: &AppHandle, label: &str) {
    let state = app.state::<AppState>();
    let advance = if let Ok(mut quitting) = state.quitting.lock() {
        if let Some(queue) = quitting.as_mut() { let before = queue.len(); queue.retain(|item| item != label); queue.len() != before } else { false }
    } else { false };
    if advance { next_quit(app); }
}

#[tauri::command]
pub fn confirm_close(window: WebviewWindow, app: AppHandle, discard_approved: bool) -> Result<(), FileError> {
    let state = app.state::<AppState>();
    let _ = discard_approved; // used from stage 21: the last of several linked windows keeps its draft
    if app.webview_windows().len() <= 1 { state.allow_exit.store(true, Ordering::SeqCst); app.exit(0); return Ok(()); }
    let quitting = {
        let mut quitting = state.quitting.lock().map_err(|_| lock_error())?;
        if let Some(queue) = quitting.as_mut() { queue.retain(|label| label != window.label()); true } else { false }
    };
    window.destroy().map_err(|error| FileError::new("WINDOW_ERROR", error.to_string()))?;
    if quitting { next_quit(&app); }
    Ok(())
}
