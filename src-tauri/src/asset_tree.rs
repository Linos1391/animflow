use std::{collections::BTreeMap, fs, io, ops::DerefMut, path::PathBuf};

use tauri::{Manager, Runtime};
use tauri_plugin_log::log;

use crate::{
    error::BackendError, frame_format, model::Attributes, project::Project, GlobalState, TMP_EXT,
};

#[derive(Debug)]
pub struct AssetTree {
    frames_folder: PathBuf,               // Path to the frames folders
    tree: BTreeMap<String, Vec<PathBuf>>, // Tree map with key as frame directory and value as list of path to that index
    attributes: Attributes,               // The global attributes
}
impl AssetTree {
    pub fn new(project: &Project) -> Result<Self, BackendError> {
        let frames_folder = project.get_frames_path()?;
        let mut tree: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();

        for entry in frames_folder.read_dir()? {
            let entry = entry?;
            let mut frames: Vec<PathBuf> = Vec::new();
            if entry.path().is_dir() {
                for child_entry in entry.path().read_dir()? {
                    let child_entry = child_entry?;
                    let file_path = child_entry.path();
                    if file_path.is_file()
                        && file_path.extension().is_some_and(|ext| ext.eq("webp"))
                    {
                        frames.push(file_path);
                    }
                }
            }
            frames.sort();
            tree.insert(entry.file_name().to_string_lossy().to_string(), frames);
        }
        let attributes = match Attributes::from_file(&project.get_setting_path()?) {
            Ok(attributes) => attributes,
            Err(_) => Attributes::global_default(),
        };
        Ok(Self {
            frames_folder,
            tree,
            attributes,
        })
    }

    pub fn modify_attribute(&mut self, attributes: Attributes) {
        self.attributes = attributes;
    }

    pub fn get_all(&self) -> &BTreeMap<String, Vec<PathBuf>> {
        &self.tree
    }

    pub fn get_all_frame(&self, frame_file: &str) -> Option<&Vec<PathBuf>> {
        self.tree.get(frame_file)
    }

    pub fn get_one_frame(&self, frame_file: &str, index: usize) -> Option<&PathBuf> {
        if let Some(frames) = self.get_all_frame(frame_file) {
            if let Some(chosen_frame) = frames.get(index) {
                if chosen_frame.is_file() {
                    return Some(chosen_frame);
                }
            }
        }
        None
    }

    pub fn get_frame_file(&self, frame_file: &str) -> PathBuf {
        self.frames_folder.join(frame_file)
    }

    pub fn consume_frames(&mut self, frame_file: &str, frames: &mut Vec<PathBuf>) {
        self.tree
            .entry(frame_file.to_string())
            .or_default()
            .append(frames);
    }

    pub fn get_valid_index(&self, frame_file: &str, index: Option<usize>) -> usize {
        let mut valid_index: usize = match index {
            Some(index) => index,
            None => 1,
        };

        let frame_path = self.frames_folder.join(frame_file);
        while frame_path.join(frame_format!(valid_index)).exists() {
            valid_index += 1;
        }
        valid_index
    }

    pub fn get_valid_path(&self, frame_file: &str, index: Option<usize>) -> PathBuf {
        self.frames_folder
            .join(frame_file)
            .join(frame_format!(self.get_valid_index(frame_file, index)))
    }

    pub fn get_valid_frame_file(&self, frame_file: &str) -> Result<String, BackendError> {
        log::debug!("Start: Create a valid frame file name: {}", frame_file);

        let (mut stem_name, ext) = match frame_file[1..].find('.') {
            Some(idx) => (
                frame_file[..idx + 1].to_string(),
                Some(&frame_file[idx + 2..]),
            ),
            None => (frame_file.to_string(), None),
        };

        while self
            .frames_folder
            .join(if let Some(ext) = ext {
                format!("{}.{}", stem_name, ext)
            } else {
                stem_name.clone()
            })
            .exists()
        {
            if let Some((real_name, index)) = stem_name.rsplit_once("_") {
                if let Ok(index) = index.parse::<u32>() {
                    stem_name = format!("{}_{}", real_name, index + 1);
                    continue;
                }
            }
            // Final fallback point: have never been made `_index`
            stem_name = format!("{}_1", stem_name);
        }
        let valid_frame_file = if let Some(ext) = ext {
            format!("{}.{}", stem_name, ext)
        } else {
            stem_name
        };
        log::debug!(
            "Finish: Create a valid frame file name: {}",
            valid_frame_file
        );
        Ok(valid_frame_file)
    }

    pub fn swap_frame(&mut self, frame_file: &str, a: usize, b: usize) -> Result<(), BackendError> {
        if let Some(all_frames) = self.tree.get_mut(frame_file) {
            if let Some(frame_a) = all_frames.get(a) {
                if let Some(frame_b) = all_frames.get(b) {
                    let tmp_file = frame_a.with_extension(TMP_EXT);

                    fs::rename(frame_a, &tmp_file)?;
                    if let Err(e) = fs::rename(frame_b, frame_a) {
                        // Attempt to rollback if the second rename fails
                        fs::rename(&tmp_file, frame_a).ok();
                        return Err(BackendError::from(e));
                    }
                    fs::rename(&tmp_file, frame_b)?;

                    all_frames.swap(a, b);
                    return Ok(());
                }
            }
        }
        Err(BackendError::from(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Failed to swap between frame {} and frame {}", a, b),
        )))
    }
}

#[tauri::command]
pub fn get_uploaded_assets<R: Runtime>(
    app: tauri::AppHandle<R>,
) -> Result<BTreeMap<String, Vec<PathBuf>>, BackendError> {
    if let Some(project) = app
        .state::<GlobalState>()
        .project
        .lock()
        .unwrap()
        .deref_mut()
    {
        let asset_tree = project.get_asset_tree()?;
        Ok(asset_tree.get_all().clone())
    } else {
        Err(BackendError::IoError(io::Error::new(
            io::ErrorKind::NotFound,
            "Cannot find project",
        )))
    }
}
