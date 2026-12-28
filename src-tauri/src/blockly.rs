use std::{
    fs,
    io,
};

use tauri::{AppHandle, Runtime, State};

use crate::{error::BackendError, model::Project, GlobalState};

#[tauri::command]
pub async fn update_workspace_json<R: Runtime>(
    _app: AppHandle<R>, // to get the state
    state: State<'_, GlobalState>,
    json_data: serde_json::Value,
) -> Result<(), BackendError> {
    // `write_with_tmp` had log, no need to implement here
    if let Some(project) = state.project.lock().unwrap().as_ref() {
        Project::write_with_tmp(
            &project.get_workspace_path()?,
            serde_json::to_string_pretty(&json_data)?,
        )?;
        Ok(())
    } else {
        Err(BackendError::IoError(io::Error::new(
            io::ErrorKind::NotFound,
            "Cannot find project",
        )))
    }
}

#[tauri::command]
pub async fn load_workspace_json<R: Runtime>(
    _app: AppHandle<R>, // to get the state
    state: State<'_, GlobalState>,
) -> Result<serde_json::Value, BackendError> {
    // `write_with_tmp` had log, no need to implement here
    if let Some(project) = state.project.lock().unwrap().as_ref() {
        let raw_data = fs::read_to_string(&project.get_workspace_path()?)?;
        Ok(match serde_json::from_str(&raw_data) {
            Ok(json_data) => json_data,
            Err(_) => serde_json::Value::Null
        })
    } else {
        Err(BackendError::IoError(io::Error::new(
            io::ErrorKind::NotFound,
            "Cannot find project",
        )))
    }
}
