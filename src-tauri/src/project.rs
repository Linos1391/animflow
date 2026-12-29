use std::{collections::BTreeMap, ffi::OsString, fs, io, path::Path};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::log;

use crate::{error::BackendError, model, GlobalState};

#[tauri::command]
pub fn get_projects<R: Runtime>(
    app: AppHandle<R>,
) -> Result<BTreeMap<String, Option<OsString>>, BackendError> {
    let app_path = &model::Project::get_app_path(&app)?;

    let mut projects: BTreeMap<String, Option<OsString>> = BTreeMap::new();
    for entry in app_path.read_dir()? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Some(project) = entry.file_name().to_str() {
                let mut thumbnail_path: Option<OsString> = None;
                for child_entry in model::Project::_frames_path(&entry.path()).read_dir()? {
                    let child_entry = child_entry?;
                    let thumbnail = child_entry.path().join(model::frame_format!(1));
                    if child_entry.file_type()?.is_dir() && thumbnail.is_file() {
                        thumbnail_path = Some(thumbnail.into_os_string());
                        break;
                    }
                }
                projects.insert(project.to_string(), thumbnail_path);
            }
        }
    }

    Ok(projects)
}

#[tauri::command]
pub fn get_valid_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<String, BackendError> {
    log::debug!("Start: Create a valid project name: {}", project_name);
    let app_path = &model::Project::get_app_path(&app)?;

    let mut valid_project = project_name.to_string();
    while app_path.join(&valid_project).exists() {
        if let Some((real_name, index)) = valid_project.rsplit_once("_") {
            if let Ok(index) = index.parse::<u32>() {
                valid_project = format!("{}_{}", real_name, index + 1);
                continue;
            }
        }
        // Final fallback point: have never been made `_index`
        valid_project = format!("{}_1", valid_project);
    }
    log::debug!("Finish: Create a valid project name: {}", valid_project);
    Ok(valid_project)
}

#[tauri::command]
pub async fn open_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    *app.state::<GlobalState>().project.lock().unwrap() =
        Some(model::Project::open(&app, project_name)?);
    Ok(())
}

#[tauri::command]
pub async fn create_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    *app.state::<GlobalState>().project.lock().unwrap() =
        Some(model::Project::create(&app, project_name)?);
    Ok(())
}

#[tauri::command]
pub async fn close_project<R: Runtime>(app: AppHandle<R>) -> Result<(), BackendError> {
    log::debug!("Start: Close project");
    let project = app
        .state::<GlobalState>()
        .project
        .lock()
        .unwrap()
        .take()
        .ok_or_else(|| {
            BackendError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                "Cannot find project",
            ))
        })?;

    log::debug!("Finish: Close project");
    if let Some(project_name) = project.get_project_path().file_name() {
        log::info!("Close project {}", project_name.display());
    } else {
        log::warn!("Something went wrong with project path.")
    }
    Ok(())
}

#[tauri::command]
pub async fn rename_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
    dest_name: &str,
) -> Result<(), BackendError> {
    log::debug!("Start: Rename project {}", project_name);
    let app_path = &model::Project::get_app_path(&app)?;
    let dest_name = get_valid_project(app, dest_name)?;
    fs::rename(app_path.join(project_name), app_path.join(&dest_name))?;
    log::debug!("Finish: Rename project {}: {}", project_name, &dest_name);
    log::info!("Renamed project {} into {}", project_name, dest_name);
    Ok(())
}

fn _copy_dir(src: impl AsRef<Path>, dst: impl AsRef<Path>) -> io::Result<()> {
    fs::create_dir_all(&dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let dest_path = dst.as_ref().join(entry.file_name());
        if entry.file_type()?.is_dir() {
            _copy_dir(entry.path(), dest_path)?;
        } else {
            fs::copy(entry.path(), dest_path)?;
        }
    }
    Ok(())
}

#[tauri::command]
pub async fn duplicate_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    log::debug!("Start: Duplicate project {}", project_name);
    let app_path = &model::Project::get_app_path(&app)?;
    let dest_name = get_valid_project(app, project_name)?;
    _copy_dir(app_path.join(project_name), app_path.join(&dest_name))?;
    log::debug!("Finish: Duplicate project {}: {}", project_name, &dest_name);
    log::info!("Duplicated project {} as {}", project_name, dest_name);
    Ok(())
}

#[tauri::command]
pub async fn remove_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    log::debug!("Start: Remove project {}", project_name);
    fs::remove_dir_all(&model::Project::get_app_path(&app)?.join(project_name))?;
    log::debug!("Finish: Remove project {}", project_name);
    log::info!("Removed project {} completely", project_name);
    Ok(())
}
