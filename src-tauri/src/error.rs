use serde::{Serialize, Serializer};
use tauri_plugin_log::log;

fn serialize_to_string<T: ToString, S: Serializer>(val: &T, s: S) -> Result<S::Ok, S::Error> {
    let val_str: String = val.to_string();
    log::error!("{}", &val_str);
    s.serialize_str(&val_str)
}

/// Poison mutex must panic, so it will not be listed here.
#[derive(Debug, thiserror::Error, Serialize)]
#[serde(tag = "kind", content = "message")]
pub enum BackendError {
    #[error("I/O Error: {0}")]
    #[serde(rename = "I/O Error")]
    IoError(
        #[from]
        #[serde(serialize_with = "serialize_to_string")]
        std::io::Error,
    ),

    #[error("Image Error: {0}")]
    #[serde(rename = "Image Error")]
    ImageError(
        #[from]
        #[serde(serialize_with = "serialize_to_string")]
        image::ImageError,
    ),

    #[error("Ffmpeg Error: {0}")]
    #[serde(rename = "Ffmpeg Error")]
    FfmpegError(
        #[from]
        #[serde(serialize_with = "serialize_to_string")]
        anyhow::Error,
    ),

    #[error("JSON Error: {0}")]
    #[serde(rename = "JSON Error")]
    JsonError(
        #[from]
        #[serde(serialize_with = "serialize_to_string")]
        serde_json::Error,
    ),

    #[error("Tauri Error: {0}")]
    #[serde(rename = "Tauri Error")]
    TauriError(
        #[from]
        #[serde(serialize_with = "serialize_to_string")]
        tauri::Error,
    ),
}
