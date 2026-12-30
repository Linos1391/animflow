use std::{
    fs, io,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_log::log;

use crate::error::BackendError;

// __CONSTANT_FIELDS__

#[macro_export]
macro_rules! frame_format {
    ($index:expr) => {
        format!("{:06}.webp", $index)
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
    /// Create new frame if the index is valid. Put index as None for auto-select.
    pub fn new(project: &Project, frame_file: &str, index: Option<usize>) -> Option<Self> {
        if let Ok(frames_path) = project.get_frames_path() {
            let frame_path = frames_path.join(frame_file);
            fs::create_dir(&frame_path).ok();

            let chosen_index = match index {
                Some(index) => {
                    if index > 0 {
                        index
                    } else {
                        return None;
                    }
                }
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

    pub fn get_frame(
        &self,
        project: &Project,
    ) -> Result<(&usize, &str, &str, Option<&Attributes>), BackendError> {
        self.get_frame_path(project)?;
        Ok((&self.index, &self.x, &self.y, self.customize.as_ref()))
    }

    pub fn get_frame_path(&self, project: &Project) -> Result<PathBuf, BackendError> {
        let index_path = project
            .get_frames_path()?
            .join(&self.frame_file)
            .join(frame_format!(self.index));
        if index_path.is_file() {
            Ok(index_path)
        } else {
            Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                format!("The frame {} of {} not found", self.index, self.frame_file),
            )))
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

    pub fn swap_frame(project: &Project, a: &mut Self, b: &mut Self) -> Result<(), BackendError> {
        let file_a = a.get_frame_path(project)?;
        let file_b = b.get_frame_path(project)?;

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
        &self.project_path
    }

    pub fn _frames_path(parent_path: &Path) -> PathBuf {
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

    /// Open a project directory and check whether it is valid.
    pub fn open<R: Runtime>(app: &AppHandle<R>, project_name: &str) -> Result<Self, BackendError> {
        log::debug!("Start: Open existed project {}", project_name);
        let project_path: &Path = &Project::get_app_path(app)?.join(project_name);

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
                "Project is invalid",
            )))
        }
    }
}

// FIXME - A lot should be dropped after converter.rs is implemented.
#[cfg(test)]
mod tests {
    use std::{
        assert_matches, fs,
        io::{self, Write},
    };

    use super::{Frame, Project};
    use crate::{
        error::BackendError,
        model::TMP_EXT,
        test::{TestContext, TEST_FRAME_FILE},
    };

    #[test]
    fn test_frame_new() {
        let test_context = TestContext::new().unwrap();
        let project = test_context.create_separate_project().unwrap();

        // make frame with auto-select
        assert_matches!(
            Frame::new(&project, TEST_FRAME_FILE, None).unwrap(),
            Frame {
                ref frame_file,
                index: 1,
                ref x,
                ref y,
                customize: None,
            } if frame_file == TEST_FRAME_FILE && x == "0" && y == "0",
            "Failed to make frame with auto-select"
        );
        // make frame with a chosen index
        assert_matches!(Frame::new(&project, TEST_FRAME_FILE, Some(10)).unwrap(),
            Frame {
                ref frame_file,
                index: 10,
                ref x,
                ref y,
                customize: None,
            } if frame_file == TEST_FRAME_FILE && x == "0" && y == "0",
            "Failed to make frame with a provided index"
        );
        // make frame with a chosen invalid index
        assert_eq!(
            Frame::new(&project, TEST_FRAME_FILE, Some(0)),
            None,
            "App neglects when making frame with an invalid provided index"
        );
        // make frame while there is no frames path existed.
        test_context.clean_up().unwrap();
        assert_eq!(
            Frame::new(&project, TEST_FRAME_FILE, None),
            None,
            "App neglects when making frame with no frames path exists"
        );
    }

    #[test]
    fn test_frame_get_valid_index() {
        let test_context = TestContext::new().unwrap();
        let project = test_context.create_separate_project().unwrap();

        // start from default (which is 1)
        assert_eq!(
            Frame::get_valid_index(&project, TEST_FRAME_FILE, None).unwrap(),
            1,
            "Failed to get valid index with no starting index provided"
        );
        // start from 1, skip through 1->4 and we got 5.
        let test_frame_path = project.get_frames_path().unwrap().join(TEST_FRAME_FILE);
        fs::create_dir_all(&test_frame_path).unwrap();
        for index in 1..5 {
            fs::File::create_new(test_frame_path.join(frame_format!(index))).unwrap();
        }
        assert_eq!(
            Frame::get_valid_index(&project, TEST_FRAME_FILE, Some(1)).unwrap(),
            5,
            "Failed to get valid index with an index provided"
        );
        test_context.clean_up().unwrap();
    }

    #[test]
    fn test_frame_getter() {
        let test_context = TestContext::new().unwrap();
        let project = test_context.create_separate_project().unwrap();

        const TEST_INDEX: usize = 1;
        // get when frame not existed. Should throw error
        let frame = Frame::new(&project, TEST_FRAME_FILE, Some(TEST_INDEX)).unwrap();
        assert_matches!(
            frame.get_frame(&project),
            Err(BackendError::IoError(error))
            if error.kind() == io::ErrorKind::NotFound
                && error.to_string() == format!("The frame {} of {} not found", TEST_INDEX, TEST_FRAME_FILE),
            "App neglects when frame doesn't exist"
        );
        // get when frame is exist. Should provide all items.
        let test_frame_path = project.get_frames_path().unwrap().join(TEST_FRAME_FILE);
        fs::create_dir_all(&test_frame_path).unwrap();
        fs::File::create_new(test_frame_path.join(frame_format!(TEST_INDEX))).unwrap();
        assert_matches!(
            frame.get_frame(&project).unwrap(),
            (&TEST_INDEX, "0", "0", None),
            "Failed to get frame's items"
        );
        test_context.clean_up().unwrap();
    }

    #[test]
    fn test_frame_swap() {
        let test_context = TestContext::new().unwrap();
        let project = test_context.create_separate_project().unwrap();

        const TEST_INDEX: &[usize] = &[1, 2];

        let test_frame_path = project.get_frames_path().unwrap().join(TEST_FRAME_FILE);
        fs::create_dir_all(&test_frame_path).unwrap();
        for index in 1..=2 {
            fs::File::create_new(test_frame_path.join(frame_format!(index)))
                .unwrap()
                .write(&TEST_INDEX[index - 1].to_le_bytes())
                .unwrap();
        }

        let mut frame_a = Frame::new(&project, TEST_FRAME_FILE, Some(TEST_INDEX[0])).unwrap();
        let mut frame_b = Frame::new(&project, TEST_FRAME_FILE, Some(TEST_INDEX[1])).unwrap();
        Frame::swap_frame(&project, &mut frame_a, &mut frame_b).unwrap();

        assert_eq!(
            frame_a.index, TEST_INDEX[1],
            "frame A index in memory is wrong"
        );
        assert_eq!(
            frame_b.index, TEST_INDEX[0],
            "frame B index in memory is wrong"
        );
        assert_eq!(
            fs::read(test_frame_path.join(frame_format!(TEST_INDEX[0]))).unwrap(),
            TEST_INDEX[1].to_le_bytes().to_vec(),
            "frame A index in folder is wrong"
        );
        assert_eq!(
            fs::read(test_frame_path.join(frame_format!(TEST_INDEX[1]))).unwrap(),
            TEST_INDEX[0].to_le_bytes().to_vec(),
            "frame B index in folder is wrong"
        );
        test_context.clean_up().unwrap();
    }

    #[test]
    fn test_project_remove_tmp() {
        let test_context = TestContext::new().unwrap();
        let project = test_context.create_separate_project().unwrap();
        let test_frame_path = project.get_frames_path().unwrap().join(TEST_FRAME_FILE);

        let tmp_dir = test_frame_path.with_added_extension(TMP_EXT);
        let tmp_file = test_frame_path
            .join(frame_format!(1))
            .with_added_extension(TMP_EXT);

        fs::create_dir_all(test_frame_path).unwrap();
        fs::create_dir_all(&tmp_dir).unwrap();
        fs::File::create_new(&tmp_file).unwrap();

        Project::_remove_tmp(project.get_project_path()).unwrap();
        assert_eq!(tmp_dir.exists(), false, "Failed to remove tmp directory");
        assert_eq!(tmp_file.exists(), false, "Failed to remove tmp file");
        test_context.clean_up().unwrap();
    }
}
