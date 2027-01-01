use crate::{asset_tree::AssetTree, error::BackendError, extension, GlobalState};
use ffmpeg_sidecar::{
    command::{ffmpeg_is_installed, FfmpegCommand},
    download::{auto_download_with_progress, FfmpegDownloadProgressEvent},
    event::FfmpegEvent,
};

use image::{
    codecs::{gif::GifDecoder, webp::WebPDecoder},
    AnimationDecoder,
    DynamicImage::{ImageRgb8, ImageRgba8},
    ImageBuffer, ImageFormat, ImageReader, Rgb,
};
use std::{
    fs::{self, File},
    io::{self, BufReader},
    ops::DerefMut,
    path::{Path, PathBuf},
};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_log::log;

fn get_frame_file(asset_tree: &AssetTree, input_path: &Path) -> Result<String, BackendError> {
    match input_path.file_name() {
        Some(frame_file) => {
            let frame_file = asset_tree.get_valid_frame_file(&frame_file.to_string_lossy().to_string())?;
            fs::create_dir(asset_tree.get_frame_file(&frame_file))?; //TODO - maybe a _index?
            Ok(frame_file)
        }
        None => Err(BackendError::IoError(io::Error::new(
            io::ErrorKind::InvalidFilename,
            "Failed to retrieve file's name",
        ))),
    }
}

fn upload_image(asset_tree: &mut AssetTree, input_path: &Path) -> Result<(), BackendError> {
    log::debug!("Start: Upload image file");
    let frame_file = get_frame_file(asset_tree, input_path)?;

    let img_file: File = File::open(&input_path)?;
    let img_reader: BufReader<File> = BufReader::new(img_file);
    let img_format: Option<ImageFormat> = image::ImageReader::open(&input_path)?.format();

    let mut frames: Vec<PathBuf> = Vec::new();
    match img_format {
        Some(ImageFormat::Gif) => {
            let decoder: GifDecoder<BufReader<File>> = GifDecoder::new(img_reader)?;
            for frame in decoder.into_frames().collect_frames()? {
                let valid_path = asset_tree.get_valid_path(&frame_file, None);
                ImageRgba8(frame.into_buffer()).save(&valid_path)?;
                frames.push(valid_path);
            }
        }
        Some(ImageFormat::WebP) => {
            let decoder = WebPDecoder::new(img_reader)?;
            for frame in decoder.into_frames().collect_frames()? {
                let valid_path = asset_tree.get_valid_path(&frame_file, None);
                ImageRgba8(frame.into_buffer()).save(&valid_path)?;
                frames.push(valid_path);
            }
        }
        _ => {
            let valid_path = asset_tree.get_valid_path(&frame_file, None);
            ImageReader::open(input_path)?
                .decode()?
                .to_rgba8()
                .save(&valid_path)?;
            frames.push(valid_path);
        }
    }
    log::debug!(
        "Finish: Upload image file: {} frames retrieved",
        frames.len()
    );
    asset_tree.consume_frames(&frame_file, &mut frames);
    Ok(())
}

fn upload_video<R: Runtime>(
    app: &AppHandle<R>,
    asset_tree: &mut AssetTree,
    input_path: &Path,
) -> Result<(), BackendError> {
    log::debug!("Start: Upload video file");
    let frame_file = get_frame_file(asset_tree, input_path)?;

    // TODO
    // if !ffmpeg_is_installed() {
    //     // Manage auto downloading.
    //     app.emit(event, payload);

    //     std::env::set_var("KEEP_ONLY_FFMPEG", "1"); // Skips ffplay & ffprobe
    //     auto_download_with_progress(|event: FfmpegDownloadProgressEvent| match event {
    //         FfmpegDownloadProgressEvent::Starting => {}
    //         FfmpegDownloadProgressEvent::Downloading {
    //             total_bytes,
    //             downloaded_bytes,
    //         } => {}
    //         FfmpegDownloadProgressEvent::UnpackingArchive => {}
    //         FfmpegDownloadProgressEvent::Done => {}
    //     });
    // }

    let frame_iter = FfmpegCommand::new()
        .input(input_path)
        .rawvideo()
        .spawn()?
        .iter()?;

    let mut frames: Vec<PathBuf> = Vec::new();

    for frame in frame_iter.filter_frames() {
        if let Some(img_buffer) =
            ImageBuffer::<Rgb<u8>, _>::from_raw(frame.width, frame.height, frame.data)
        {
            let valid_path = asset_tree.get_valid_path(&frame_file, None);
            ImageRgb8(img_buffer).to_rgba8().save(&valid_path)?;
            frames.push(valid_path);
        } else {
            return Err(BackendError::FfmpegError(anyhow::anyhow!(
                "Unable to read frame buffer"
            )));
        }
    }
    log::debug!(
        "Finish: Upload video file: {} frames retrieved",
        frames.len()
    );
    asset_tree.consume_frames(&frame_file, &mut frames);
    Ok(())
}

fn upload_file<R: Runtime>(app: &AppHandle<R>, input_path: &Path) -> Result<(), BackendError> {
    let global_state = app.state::<GlobalState>();
    let mut project = global_state.project.lock().unwrap();
    let asset_tree = match project.deref_mut() {
        Some(project) => project.get_asset_tree()?,
        None => {
            // Usually happen when user drops files before choosing project.
            return Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                "Please choose a project first",
            )))
        }
    };

    let file_ext: &str = match &input_path
        .extension()
        .and_then(|ext: &std::ffi::OsStr| ext.to_str())
    {
        Some(ext) => ext,
        None => {
            return Err(BackendError::IoError(io::Error::new(
                io::ErrorKind::NotFound,
                "Failed to retrieve extension",
            )))
        }
    };

    if extension::supported_image_extensions().contains(&file_ext) {
        upload_image(asset_tree, input_path)?;
    } else if extension::supported_video_extensions().contains(&file_ext) {
        upload_video(app, asset_tree, input_path)?;
    // } else if file_ext == extension::ANIMFLOW_EXTENSION {
    //     // Animflow File Conversion.
    //     // TODO
    // }
    } else {
        return Err(BackendError::IoError(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("Extension '{}' is not supported", file_ext),
        )));
    }
    log::info!("Uploaded file {} successfully", input_path.display());
    Ok(())
}

#[tauri::command]
pub fn upload_files_with_paths<R: Runtime>(
    app: AppHandle<R>,
    files_path: Vec<String>,
) -> Result<(), BackendError> {
    for file_path in files_path {
        upload_file(&app, Path::new(&file_path))?;
    }
    Ok(())
}

#[tauri::command]
pub async fn upload_files_with_dialog<R: Runtime>(app: AppHandle<R>) -> Result<(), BackendError> {
    if let Some(file_paths) = app
        .dialog()
        .file()
        .add_filter("Animflow Upload", &extension::supported_extensions()?)
        .blocking_pick_files()
    {
        for file_path in file_paths
            .iter()
            .filter_map(|path| path.as_path().and_then(|path| path.to_str()))
        {
            upload_file(&app, Path::new(file_path))?;
        }
    }
    Ok(())
}
