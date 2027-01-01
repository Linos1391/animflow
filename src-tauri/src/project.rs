use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::log;

use crate::{asset_tree::AssetTree, error::BackendError, frame_format, GlobalState, TMP_EXT};

const APP_DIR: &str = "animflow";
const FRAMES_DIR: &str = "frames";
const SETTING_FILE: &str = "setting.json";
const WORKSPACE_FILE: &str = "workspace.json";

#[derive(Debug)]
pub struct Project {
    path: PathBuf,
    asset_tree: Option<AssetTree>,
}
impl Project {
    pub fn get_app_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, BackendError> {
        let app_path = app.path().app_local_data_dir()?.join(APP_DIR);
        fs::create_dir(&app_path).ok();
        Ok(app_path)
    }

    /// Remove all tmp files and folders. This is for during crash and `tmp` are not cleaned.
    fn _remove_tmp(path: &Path) -> Result<(), BackendError> {
        for entry in fs::read_dir(path)? {
            let child_path = entry?.path();
            if child_path
                .extension()
                .is_some_and(|extension| extension == TMP_EXT)
            {
                if child_path.is_dir() {
                    fs::remove_dir_all(&child_path)?;
                } else {
                    fs::remove_file(&child_path)?;
                }
                log::debug!("Deleted tmp file: {}", child_path.display());
                continue;
            }

            // Recursive if there are folder remained.
            if child_path.is_dir() {
                Self::_remove_tmp(&child_path)?;
            }
        }
        Ok(())
    }

    /// Crash protection ahh technique.
    pub fn write_with_tmp<C: AsRef<[u8]>>(path: &Path, content: C) -> Result<(), BackendError> {
        // Crash protection ahh technique.
        let path_display = path.display();
        log::debug!("Start: Write to file {}", path_display);

        let tmp_path = path.with_added_extension(format!(".{}", TMP_EXT));
        fs::write(&tmp_path, content)?;
        fs::rename(tmp_path, path)?;

        log::debug!("Finish: Write to file {}", path_display);
        Ok(())
    }

    pub fn get_project_path(&self) -> &Path {
        &self.path
    }

    fn _frames_path(parent_path: &Path) -> PathBuf {
        parent_path.join(FRAMES_DIR)
    }
    /// Return a valid frames path.
    pub fn get_frames_path(&self) -> Result<PathBuf, BackendError> {
        log::debug!("Obtain frames directory path");
        let frames_path = Self::_frames_path(self.get_project_path());
        if !frames_path.is_dir() {
            fs::create_dir(&frames_path)?;
        }
        Ok(frames_path)
    }

    fn _workspace_path(parent_path: &Path) -> PathBuf {
        parent_path.join(WORKSPACE_FILE)
    }
    /// Return a valid workspace path.
    pub fn get_workspace_path(&self) -> Result<PathBuf, BackendError> {
        log::debug!("Obtain workspace file path");
        let workspace_path = Self::_workspace_path(self.get_project_path());
        if !workspace_path.is_file() {
            fs::write(
                &workspace_path,
                serde_json::to_string_pretty(&serde_json::json!({}))?,
            )?;
        };
        Ok(workspace_path)
    }

    fn _setting_path(parent_path: &Path) -> PathBuf {
        parent_path.join(SETTING_FILE)
    }
    /// Return a valid workspace path.
    pub fn get_setting_path(&self) -> Result<PathBuf, BackendError> {
        log::debug!("Obtain workspace file path");
        let setting_path = Self::_setting_path(self.get_project_path());
        if !setting_path.is_file() {
            fs::write(
                &setting_path,
                serde_json::to_string_pretty(&serde_json::json!({}))?,
            )?;
        };
        Ok(setting_path)
    }

    pub fn get_asset_tree(&mut self) -> Result<&mut AssetTree, BackendError> {
        if let Some(asset_tree) = self.asset_tree.as_mut() {
            Ok(asset_tree)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                "Cannot find asset tree",
            )))
        }
    }

    /// Open a project directory and check whether it is valid.
    pub fn open<R: Runtime>(app: &AppHandle<R>, project_name: &str) -> Result<Self, BackendError> {
        log::debug!("Start: Open existed project {}", project_name);
        let project_path: &Path = &Project::get_app_path(app)?.join(project_name);

        if project_path.is_dir() {
            let mut project = Self {
                path: project_path.to_path_buf(),
                asset_tree: None,
            };
            Self::_remove_tmp(project_path)?;

            // create asset tree also create frames fir and setting file.
            project.get_workspace_path()?;
            project.asset_tree = Some(AssetTree::new(&project)?);

            log::debug!("Finish: Open existed project {}", project_name);
            log::info!("Open project {}", project_name);
            Ok(project)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotADirectory,
                "Project is invalid",
            )))
        }
    }

    /// Create a new project directory
    pub fn create<R: Runtime>(
        app: &AppHandle<R>,
        project_name: &str,
    ) -> Result<Self, BackendError> {
        log::debug!("Start: Create new project {}", project_name);
        let project_path: &Path = &Project::get_app_path(app)?.join(project_name);

        if !project_path.exists() {
            let mut project = Self {
                path: project_path.to_path_buf(),
                asset_tree: None,
            };

            fs::create_dir(project_path)?;

            // create asset tree also create frames fir and setting file.
            project.get_workspace_path()?;
            project.asset_tree = Some(AssetTree::new(&project)?);

            log::debug!("Finish: Create new project {}", project_name);
            log::info!("Created project {}", project_name);
            Ok(project)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::AlreadyExists,
                "Project is invalid",
            )))
        }
    }
}

#[tauri::command]
pub fn get_projects<R: Runtime>(
    app: AppHandle<R>,
) -> Result<BTreeMap<String, Option<String>>, BackendError> {
    let app_path = &Project::get_app_path(&app)?;

    let mut projects: BTreeMap<String, Option<String>> = BTreeMap::new();
    for entry in app_path.read_dir()? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            let mut thumbnail_path: Option<String> = None;
            for child_entry in Project::_frames_path(&entry.path()).read_dir()? {
                let child_entry = child_entry?;
                let thumbnail = child_entry.path().join(frame_format!(1));
                if child_entry.file_type()?.is_dir() && thumbnail.is_file() {
                    thumbnail_path = Some(thumbnail.into_os_string().to_string_lossy().to_string());
                    break;
                }
            }
            projects.insert(
                entry.file_name().to_string_lossy().to_string(),
                thumbnail_path,
            );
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
    let app_path = &Project::get_app_path(&app)?;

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
pub fn open_project<R: Runtime>(app: AppHandle<R>, project_name: &str) -> Result<(), BackendError> {
    *app.state::<GlobalState>().project.lock().unwrap() = Some(Project::open(&app, project_name)?);
    Ok(())
}

#[tauri::command]
pub fn create_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    *app.state::<GlobalState>().project.lock().unwrap() =
        Some(Project::create(&app, project_name)?);
    Ok(())
}

#[tauri::command]
pub fn close_project<R: Runtime>(app: AppHandle<R>) -> Result<(), BackendError> {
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
pub fn rename_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
    dest_name: &str,
) -> Result<(), BackendError> {
    log::debug!("Start: Rename project {}", project_name);
    let app_path = &Project::get_app_path(&app)?;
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
pub fn duplicate_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    log::debug!("Start: Duplicate project {}", project_name);
    let app_path = &Project::get_app_path(&app)?;
    let dest_name = get_valid_project(app, project_name)?;
    _copy_dir(app_path.join(project_name), app_path.join(&dest_name))?;
    log::debug!("Finish: Duplicate project {}: {}", project_name, &dest_name);
    log::info!("Duplicated project {} as {}", project_name, dest_name);
    Ok(())
}

#[tauri::command]
pub fn remove_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    log::debug!("Start: Remove project {}", project_name);
    fs::remove_dir_all(&Project::get_app_path(&app)?.join(project_name))?;
    log::debug!("Finish: Remove project {}", project_name);
    log::info!("Removed project {} completely", project_name);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::Project;
    use crate::{
        frame_format,
        test::{TestContext, TEST_FRAME_FILE},
        TMP_EXT,
    };

    #[test]
    fn test_project_remove_tmp() {
        let test_context = TestContext::new().unwrap();
        let project = test_context.create_separate_project(None).unwrap();
        let test_frame_path = project.get_frames_path().unwrap().join(TEST_FRAME_FILE);

        let tmp_dir = test_frame_path.with_added_extension(TMP_EXT);
        let tmp_file = test_frame_path
            .join(frame_format!(1))
            .with_added_extension(TMP_EXT);

        fs::create_dir_all(test_frame_path).unwrap();
        fs::create_dir_all(&tmp_dir).unwrap();
        fs::File::create_new(&tmp_file).unwrap();

        Project::_remove_tmp(project.get_project_path()).unwrap();
        assert_eq!(tmp_dir.exists(), false);
        assert_eq!(tmp_file.exists(), false);
        test_context.clean_up().unwrap();
    }
}
