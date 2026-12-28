use image::ImageFormat;

use tauri_plugin_log::log;

use crate::error::BackendError;

pub const ANIMFLOW_EXTENSION: &str = "anf";

pub fn supported_image_extensions<'a>() -> Vec<&'a str> {
    let extensions = ImageFormat::all()
        .flat_map(|format: ImageFormat| {
            format.extensions_str().iter().map(|ext: &&str| ext as &str)
        })
        .collect();

    log::debug!("Retrieved supported image extensions");
    extensions
}

pub fn supported_video_extensions<'a>() -> Vec<&'a str> {
    // `-demuxers`, `-muxers` ?
    // ERROR: Cannot separately extract extension (there is h264, etc. in the list)
    let extensions = vec!["mp4", "avi", "mkv", "mov", "flv", "webm"];

    log::debug!("Retrieved supported video extensions");
    extensions
}

#[tauri::command]
pub fn supported_extensions<'a>() -> Result<Vec<&'a str>, BackendError> {
    log::debug!("Start: Retrieve supported extensions");
    let mut extensions: Vec<&str> = supported_image_extensions();
    extensions.extend(supported_video_extensions());
    extensions.push(ANIMFLOW_EXTENSION);
    extensions.sort_unstable();
    extensions.dedup();
    log::debug!("finish: Retrieve supported extensions");
    log::info!("Retrieved supported extensions successfully");
    Ok(extensions)
}
