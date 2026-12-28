use animflow_lib::error::BackendError;
use std::{assert_matches, io};

#[test]
fn test_io_error() {
    let error = io::Error::new(io::ErrorKind::NotFound, "your gf");
    let backend_error = BackendError::from(error);
    assert_matches!(
        backend_error,
        BackendError::IoError(_),
        "I/O error isn't safely converted"
    );
}

#[test]
fn test_image_error() {
    let error = image::ImageError::Limits(image::error::LimitError::from_kind(
        image::error::LimitErrorKind::InsufficientMemory,
    ));
    let backend_error = BackendError::from(error);
    assert_matches!(
        backend_error,
        BackendError::ImageError(_),
        "Image error isn't safely converted"
    );
}

#[test]
fn test_ffmpeg_error() {
    let error = anyhow::anyhow!("ffmpeg failed mommy");
    let backend_error = BackendError::from(error);
    assert_matches!(
        backend_error,
        BackendError::FfmpegError(_),
        "Ffmpeg error isn't safely converted"
    );
}

#[test]
fn test_json_error() {
    let error =
        serde_json::from_str::<serde_json::Value>("{").expect_err("Cannot create Json error");
    let backend_error = BackendError::from(error);
    assert_matches!(
        backend_error,
        BackendError::JsonError(_),
        "Json error isn't safely converted"
    );
}

#[test]
fn test_tauri_error() {
    let error = tauri::Error::from(tauri::Error::InvokeKey);
    let backend_error = BackendError::from(error);
    assert_matches!(
        backend_error,
        BackendError::TauriError(_),
        "Tauri error isn't safely converted"
    );
}

#[test]
fn test_serialize() {
    let error = tauri::Error::from(tauri::Error::InvokeKey);
    let backend_error = BackendError::from(error);
    let serialized = serde_json::to_string(&backend_error).expect("BackendError should serialize");

    assert_eq!(
        serialized,
        "{\"kind\":\"Tauri Error\",\"message\":\"bad __TAURI_INVOKE_KEY__ value received in ipc message\"}"
    );
}
