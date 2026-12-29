use std::{
    collections::BTreeMap,
    ffi::OsString,
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::log;

use crate::{error::BackendError, GlobalState};

// __CONSTANT_FIELDS__

macro_rules! frame_format {
    ($index:expr) => {
        format!("{:06}.webp", $index)
    };
}
macro_rules! project_error_format {
    ($project_path:expr) => {
        format!("Project is invalid: {}", $project_path.display())
    };
}

const APP_DIR: &str = "animflow";
const FRAMES_DIR: &str = "frames";
const WORKSPACE_FILE: &str = "workspace.json";
const TMP_EXT: &str = "tmp";

// __MAIN_PROJECT_MODEL__

#[derive(Debug, PartialEq, Eq)]
pub struct Frame {
    frame_file: String,
    index: usize, // Frame index (index starts at 1, so 0 is an empty frame)
    x: String,    // For both simple (`0`) and dynamic locating (`{x}-10`)
    y: String,
    customize: Option<Attributes>,
}
impl Frame {
    /// Create new frame if the index is valid.
    pub fn new(project: &Project, frame_file: &str, index: Option<usize>) -> Option<Self> {
        if let Ok(frames_path) = project.get_frames_path() {
            let frame_path = frames_path.join(frame_file);
            fs::create_dir(&frame_path).ok();

            let chosen_index = match index {
                Some(index) => index,
                None => match Self::get_valid_index(project, frame_file, None) {
                    Ok(index) => index,
                    Err(_) => return None,
                },
            };

            Some(Self {
                frame_file: frame_file.to_string(),
                index: chosen_index,
                x: "0".to_string(),
                y: "0".to_string(),
                customize: None,
            })
        } else {
            None
        }
    }

    pub fn get_valid_index(
        project: &Project,
        frame_file: &str,
        index: Option<usize>,
    ) -> Result<usize, BackendError> {
        let mut valid_index: usize = match index {
            Some(index) => index,
            None => 1,
        };

        let frame_path = project.get_frames_path()?.join(frame_file);
        while frame_path.join(frame_format!(valid_index)).exists() {
            valid_index += 1;
        }
        Ok(valid_index)
    }

    pub fn get_index_path(&self, project: &Project) -> Result<PathBuf, BackendError> {
        let index_path = project
            .get_frames_path()?
            .join(&self.frame_file)
            .join(self.index.to_string());
        if index_path.is_file() {
            Ok(index_path)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                format!("The frame {} of {} not found", self.index, self.frame_file),
            )))
        }
    }

    pub fn swap_frame(project: &Project, a: &mut Self, b: &mut Self) -> Result<(), BackendError> {
        let file_a = a.get_index_path(project)?;
        let file_b = b.get_index_path(project)?;

        // Create a temporary path in the same directory so rename stays on the same filesystem
        let tmp_file = file_a.with_extension(TMP_EXT);

        fs::rename(&file_a, &tmp_file)?;
        if let Err(e) = fs::rename(&file_b, &file_a) {
            // Attempt to rollback if the second rename fails
            fs::rename(&tmp_file, &file_a).ok();
            return Err(BackendError::from(e));
        }
        fs::rename(&tmp_file, &file_b)?;

        let temp_index = a.index;
        a.index = b.index;
        b.index = temp_index;

        Ok(())
    }

    pub fn get_frame_path(&self, project: &Project) -> Option<PathBuf> {
        log::debug!("Start: Receive frame with index {}", self.index);
        match project.get_frames_path() {
            Ok(frames_path) => {
                if self.index > 0 {
                    let index_path: PathBuf = frames_path.join(frame_format!(self.index));
                    if index_path.exists() {
                        log::debug!(
                            "Finish: Receive frame with index {}: {}",
                            self.index,
                            index_path.display()
                        );
                        return Some(index_path);
                    }
                }
            }
            _ => {}
        }
        log::debug!("Fail: Receive frame with index {}", self.index);
        None
    }
    pub fn get_frame(
        &self,
        project: &Project,
    ) -> Option<(&usize, &str, &str, Option<&Attributes>)> {
        // Debug log is already in `get_frame_path`
        if self.get_frame_path(project).is_some() {
            Some((&self.index, &self.x, &self.y, self.customize.as_ref()))
        } else {
            None
        }
    }
}

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Attributes {
    pub delay: Option<u16>,
}

#[derive(Debug)]
pub struct Project {
    project_path: PathBuf,
}
impl Project {
    fn _app_path<R: Runtime>(app: &AppHandle<R>) -> Result<PathBuf, BackendError> {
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
        &self.project_path
    }

    pub fn _frames_path(parent_path: &Path) -> PathBuf {
        parent_path.join(FRAMES_DIR)
    }
    /// Return a valid frames path.
    pub fn get_frames_path(&self) -> Result<PathBuf, BackendError> {
        log::debug!("Obtain frames directory path");
        let frames_path = Self::_frames_path(&self.project_path);
        match fs::create_dir(&frames_path) {
            Ok(()) => Ok(frames_path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists && frames_path.is_dir() => {
                Ok(frames_path)
            }
            Err(e) => Err(BackendError::IoError(e)),
        }
    }

    fn _workspace_path(parent_path: &Path) -> PathBuf {
        parent_path.join(WORKSPACE_FILE)
    }
    /// Return a valid workspace path.
    pub fn get_workspace_path(&self) -> Result<PathBuf, BackendError> {
        log::debug!("Obtain workspace file path");
        let workspace_path = Self::_workspace_path(&self.project_path);
        match fs::File::create_new(&workspace_path) {
            Ok(_) => Ok(workspace_path),
            Err(e) if e.kind() == ErrorKind::AlreadyExists && workspace_path.is_file() => {
                Ok(workspace_path)
            }
            Err(e) => Err(BackendError::IoError(e)),
        }
    }

    /// Open a project directory and check whether it is valid.
    pub fn open<R: Runtime>(app: &AppHandle<R>, project_name: &str) -> Result<Self, BackendError> {
        log::debug!("Start: Open existed project {}", project_name);
        let project_path: &Path = &Project::_app_path(app)?.join(project_name);

        if project_path.is_dir() {
            let project = Self {
                project_path: project_path.to_path_buf(),
            };
            Self::_remove_tmp(project_path)?;

            project.get_frames_path()?;
            project.get_workspace_path()?;

            log::debug!("Finish: Open existed project {}", project_name);
            log::info!("Open project {}", project_name);
            Ok(project)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotADirectory,
                project_error_format!(project_path),
            )))
        }
    }

    /// Create a new project directory
    pub fn create<R: Runtime>(
        app: &AppHandle<R>,
        project_name: &str,
    ) -> Result<Self, BackendError> {
        log::debug!("Start: Create new project {}", project_name);
        let project_path: &Path = &Project::_app_path(app)?.join(project_name);

        if !project_path.exists() {
            let project = Self {
                project_path: project_path.to_path_buf(),
            };

            fs::create_dir(project_path)?;

            project.get_frames_path()?;
            project.get_workspace_path()?;

            log::debug!("Finish: Create new project {}", project_name);
            log::info!("Created project {}", project_name);
            Ok(project)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::AlreadyExists,
                project_error_format!(project_path),
            )))
        }
    }
}

#[tauri::command]
pub fn get_projects<R: Runtime>(
    app: AppHandle<R>,
) -> Result<BTreeMap<String, Option<OsString>>, BackendError> {
    let app_path = &Project::_app_path(&app)?;

    let mut projects: BTreeMap<String, Option<OsString>> = BTreeMap::new();
    for entry in app_path.read_dir()? {
        let entry = entry?;
        if entry.file_type()?.is_dir() {
            if let Some(project) = entry.file_name().to_str() {
                let mut thumbnail_path: Option<OsString> = None;
                for child_entry in Project::_frames_path(&entry.path()).read_dir()? {
                    let child_entry = child_entry?;
                    let thumbnail = child_entry.path().join(frame_format!(1));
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
    let app_path = &Project::_app_path(&app)?;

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
    *app.state::<GlobalState>().project.lock().unwrap() = Some(Project::open(&app, project_name)?);
    Ok(())
}

#[tauri::command]
pub async fn create_project<R: Runtime>(
    app: AppHandle<R>,
    project_name: &str,
) -> Result<(), BackendError> {
    *app.state::<GlobalState>().project.lock().unwrap() =
        Some(Project::create(&app, project_name)?);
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
    if let Some(project_name) = project.project_path.file_name() {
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
    let app_path = &Project::_app_path(&app)?;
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
    let app_path = &Project::_app_path(&app)?;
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
    fs::remove_dir_all(&Project::_app_path(&app)?.join(project_name))?;
    log::debug!("Finish: Remove project {}", project_name);
    log::info!("Removed project {} completely", project_name);
    Ok(())
}
