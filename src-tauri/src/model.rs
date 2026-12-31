use std::{fs, path::Path};

use crate::error::BackendError;

const DEFAULT_FPS: u8 = 12;
const DEFAULT_TRANSPARENT: bool = false;

const JSON_KEY_FPS: &str = "fps";
const JSON_KEY_TRANSPARENT: &str = "transparent";

#[derive(Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Attributes {
    fps: Option<u8>,
    transparent: Option<bool>,
}
impl Attributes {
    pub fn new(fps: Option<u8>, transparent: Option<bool>) -> Self {
        Self { fps, transparent }
    }
    pub fn global_default() -> Self {
        Self {
            fps: Some(DEFAULT_FPS),
            transparent: Some(DEFAULT_TRANSPARENT),
        }
    }
    pub fn from_file(file_path: &Path) -> Result<Self, BackendError> {
        let json_data = serde_json::from_slice::<serde_json::Value>(&fs::read(file_path)?)?;

        if let Some(attributes_map) = json_data.as_object() {
            let fps_value: Option<u8> = {
                if let Some(fps_json) = attributes_map.get(JSON_KEY_FPS) {
                    if let Some(fps_u64) = fps_json.as_u64() {
                        Some(fps_u64 as u8)
                    } else {
                        None
                    }
                } else {
                    None
                }
            };
            let transparent_value: Option<bool> = {
                if let Some(transparent_json) = attributes_map.get(JSON_KEY_TRANSPARENT) {
                    transparent_json.as_bool()
                } else {
                    None
                }
            };

            Ok(Self {
                fps: fps_value,
                transparent: transparent_value,
            })
        } else {
            Ok(Self::default())
        }
    }
    pub fn to_file(&self, file_path: &Path) -> Result<(), BackendError> {
        fs::write(file_path, serde_json::to_string_pretty(&self)?)?;
        Ok(())
    }
}
