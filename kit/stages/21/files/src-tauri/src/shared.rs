use crate::document::{FileError, NativeDocument};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct SharedData {
    pub document: Option<NativeDocument>,
    pub name: String,
    pub original: String,
    pub draft: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct SharedSnapshot {
    pub id: String,
    pub version: u64,
    pub epoch: u64,
    pub editor: Option<String>,
    pub pending: Option<String>,
    pub members: Vec<String>,
    pub data: SharedData,
}

#[derive(Default)]
pub struct SharedHub {
    groups: HashMap<String, SharedSnapshot>,
    windows: HashMap<String, String>,
}

fn rejected() -> FileError {
    FileError::new("SHARED_STATE_CHANGED", "다른 창의 편집 상태가 바뀌었습니다. 현재 입력은 유지했습니다.")
}

fn validate(text: &str) -> Result<(), FileError> {
    if text.len() > 32 * 1024 * 1024 {
        return Err(FileError::new("TOO_LARGE", "32MB 이하의 문서를 열어 주세요."));
    }
    Ok(())
}

impl SharedHub {
    pub fn get(&self, window: &str) -> Option<SharedSnapshot> {
        self.windows.get(window).and_then(|id| self.groups.get(id)).cloned()
    }

    fn state(&mut self, window: &str) -> Result<&mut SharedSnapshot, FileError> {
        let id = self.windows.get(window).ok_or_else(rejected)?;
        self.groups.get_mut(id).ok_or_else(rejected)
    }

    fn writable(state: &SharedSnapshot, window: &str) -> Result<(), FileError> {
        if state.editor.as_deref().is_some_and(|owner| owner != window) { return Err(rejected()); }
        Ok(())
    }

    pub fn duplicate(&mut self, window: &str, child: &str, data: SharedData, editing: bool) -> Result<SharedSnapshot, FileError> {
        validate(&data.draft)?;
        if self.windows.contains_key(child) { return Err(rejected()); }
        let id = self.windows.get(window).cloned().unwrap_or_else(|| child.to_owned());
        if !self.groups.contains_key(&id) {
            self.groups.insert(id.clone(), SharedSnapshot { id: id.clone(), version: 0, epoch: u64::from(editing), editor: editing.then(|| window.to_owned()), pending: None, members: vec![window.to_owned()], data });
            self.windows.insert(window.to_owned(), id.clone());
        }
        let state = self.groups.get_mut(&id).ok_or_else(rejected)?;
        state.members.push(child.to_owned());
        state.version += 1;
        self.windows.insert(child.to_owned(), id);
        Ok(state.clone())
    }

    pub fn update(&mut self, window: &str, epoch: u64, draft: String) -> Result<SharedSnapshot, FileError> {
        validate(&draft)?;
        let state = self.state(window)?;
        if state.editor.as_deref() != Some(window) || state.epoch != epoch { return Err(rejected()); }
        if state.data.draft != draft { state.data.draft = draft; state.version += 1; }
        Ok(state.clone())
    }

    pub fn request(&mut self, window: &str) -> Result<SharedSnapshot, FileError> {
        let state = self.state(window)?;
        if state.editor.as_deref() == Some(window) { return Ok(state.clone()); }
        if state.editor.is_none() { state.editor = Some(window.to_owned()); state.epoch += 1; }
        else {
            if state.pending.as_deref().is_some_and(|pending| pending != window) { return Err(rejected()); }
            state.pending = Some(window.to_owned());
        }
        state.version += 1;
        Ok(state.clone())
    }

    pub fn cancel_request(&mut self, window: &str) -> Result<SharedSnapshot, FileError> {
        let state = self.state(window)?;
        if state.pending.as_deref() == Some(window) { state.pending = None; state.version += 1; }
        Ok(state.clone())
    }

    pub fn yield_editor(&mut self, window: &str, epoch: u64, draft: String) -> Result<SharedSnapshot, FileError> {
        self.update(window, epoch, draft)?;
        let state = self.state(window)?;
        if let Some(next) = state.pending.take() {
            state.editor = Some(next);
            state.epoch += 1;
            state.version += 1;
        }
        Ok(state.clone())
    }

    pub fn release(&mut self, window: &str) -> Result<SharedSnapshot, FileError> {
        let state = self.state(window)?;
        if state.editor.as_deref() == Some(window) {
            state.editor = state.pending.take();
            state.epoch += 1;
            state.version += 1;
        }
        Ok(state.clone())
    }

    pub fn commit(&mut self, window: &str, document: NativeDocument, saved_draft: &str) -> Result<SharedSnapshot, FileError> {
        let state = self.state(window)?;
        Self::writable(state, window)?;
        state.data.name = document.name.clone();
        state.data.kind = "file".into();
        state.data.original = document.content.clone();
        if state.data.draft == saved_draft { state.data.draft = document.content.clone(); }
        state.data.document = Some(document);
        state.version += 1;
        Ok(state.clone())
    }

    pub fn replace(&mut self, window: &str, version: u64, data: SharedData) -> Result<SharedSnapshot, FileError> {
        validate(&data.draft)?;
        let state = self.state(window)?;
        Self::writable(state, window)?;
        if state.version != version { return Err(rejected()); }
        state.data = data;
        state.version += 1;
        Ok(state.clone())
    }

    pub fn discard(&mut self, window: &str) -> Result<SharedSnapshot, FileError> {
        let state = self.state(window)?;
        Self::writable(state, window)?;
        state.data.draft = state.data.original.clone();
        state.version += 1;
        Ok(state.clone())
    }

    pub fn detach(&mut self, window: &str) -> Option<SharedSnapshot> {
        let id = self.windows.remove(window)?;
        let state = self.groups.get_mut(&id)?;
        state.members.retain(|member| member != window);
        if state.pending.as_deref() == Some(window) { state.pending = None; }
        if state.editor.as_deref() == Some(window) {
            state.editor = state.pending.take();
            state.epoch += 1;
        }
        if state.members.is_empty() { self.groups.remove(&id); return None; }
        state.version += 1;
        Some(state.clone())
    }
}
