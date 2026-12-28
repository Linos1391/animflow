use crate::{
    animflow::{
        extension::{self, supported_extensions},
        popup::{get_window, window_popup, PredefinedWindowsKey},
        AnimflowAttributes, AnimflowFrame, BackendError,
    },
    AnimflowState,
};
use ffmpeg_sidecar::{
    command::{ffmpeg_is_installed, FfmpegCommand},
    download::{auto_download_with_progress, FfmpegDownloadProgressEvent},
    event::FfmpegEvent,
};

use image::{
    codecs::{gif::GifDecoder, webp::WebPDecoder},
    AnimationDecoder, ImageFormat, ImageReader,
};
use std::{fs::File, io::BufReader, path::Path};
use tauri::{AppHandle, Manager, Runtime, State};
use tauri_plugin_dialog::DialogExt;

//FIXME - Important: Change all state to unwrap for safely panics.

async fn upload_image(
    path: &Path,
) -> Result<(Vec<AnimflowFrame>, AnimflowAttributes), BackendError> {
    fn append_frames<I>(
        uploaded_frames: I,
        frames: &mut Vec<AnimflowFrame>,
        attributes: &mut AnimflowAttributes,
    ) -> Result<(), BackendError>
    where
        I: IntoIterator<Item = image::ImageResult<image::Frame>>,
    {
        let uploaded_frames: Vec<_> = uploaded_frames.into_iter().collect();
        let total_count: u64 = uploaded_frames.len() as u64;
        let mut total_duration: u64 = 0;

        for frame in uploaded_frames {
            let frame: image::Frame = frame?;
            frames.push(AnimflowFrame::new(frame.buffer().to_vec()));
            total_duration += frame.delay().numer_denom_ms().0 as u64;
        }

        if total_count > 0 && attributes.delay.unwrap_or_default() == 0 {
            attributes.delay = Some((total_duration / total_count) as u16);
        }

        Ok(())
    }

    let img_file: File = File::open(&path)?;
    let img_reader: BufReader<File> = BufReader::new(img_file);
    let img_format: Option<ImageFormat> = image::ImageReader::open(&path)?.format();

    let mut frames: Vec<AnimflowFrame> = Vec::new();
    let mut attributes: AnimflowAttributes = AnimflowAttributes::default();

    match img_format {
        Some(ImageFormat::Gif) => {
            let decoder: GifDecoder<BufReader<File>> = GifDecoder::new(img_reader)?;
            append_frames(decoder.into_frames(), &mut frames, &mut attributes)?;
        }
        Some(ImageFormat::WebP) => {
            let decoder = WebPDecoder::new(img_reader)?;
            append_frames(decoder.into_frames(), &mut frames, &mut attributes)?;
        }
        _ => {
            frames.push(AnimflowFrame::new(
                ImageReader::open(path)?.decode()?.to_rgba8().to_vec(),
            ));
        }
    }

    Ok((frames, attributes))
}

async fn upload_video<R: Runtime>(
    app: &AppHandle<R>,
    path: &Path,
) -> Result<(Vec<AnimflowFrame>, AnimflowAttributes), BackendError> {
    if !ffmpeg_is_installed() {
        // Manage auto downloading.
        window_popup(app, get_window(PredefinedWindowsKey::FfmpegDownload)).await?;

        std::env::set_var("KEEP_ONLY_FFMPEG", "1"); // Skips ffplay & ffprobe
        auto_download_with_progress(|event: FfmpegDownloadProgressEvent| match event {
            FfmpegDownloadProgressEvent::Starting => {}
            FfmpegDownloadProgressEvent::Downloading {
                total_bytes,
                downloaded_bytes,
            } => {}
            FfmpegDownloadProgressEvent::UnpackingArchive => {}
            FfmpegDownloadProgressEvent::Done => {}
        }); // TODO
    }

    let event_iter = FfmpegCommand::new()
        .input(path)
        .args(["-pix_fmt", "rgba"])
        .rawvideo()
        .spawn()?
        .iter()?;

    let mut total_duration: f64 = 0.0;
    let mut frames: Vec<AnimflowFrame> = Vec::new();
    for event in event_iter {
        match event {
            FfmpegEvent::ParsedDuration(duration) => {
                total_duration += duration.duration;
            }
            FfmpegEvent::OutputFrame(frame) => {
                frames.push(AnimflowFrame::new(frame.data));
            }
            _ => {}
        }
    }

    let mut attributes = AnimflowAttributes::default();
    attributes.delay = Some((total_duration / (frames.iter().count() as f64)) as u16);

    Ok((frames, attributes))
}

async fn upload_file<R: Runtime>(
    app: &AppHandle<R>,
    state: &State<'_, AnimflowState>,
    file_path: &str,
) -> Result<(), BackendError> {
    let path: &Path = Path::new(file_path);

    let file_ext: &str = &path
        .extension()
        .and_then(|ext: &std::ffi::OsStr| ext.to_str())
        .unwrap();

    let mut upload_frames: Vec<AnimflowFrame> = Vec::new();
    let mut upload_attributes: AnimflowAttributes = AnimflowAttributes::default();
    if extension::supported_image_extensions()?.contains(&file_ext) {
        // Image Conversion.
        (upload_frames, upload_attributes) = upload_image(path).await?;
    } else if extension::supported_video_extensions()?.contains(&file_ext) {
        // Video Conversion.
        (upload_frames, upload_attributes) = upload_video(app, path).await?;
    } else if file_ext == extension::ANIMFLOW_EXTENSION {
        // Animflow File Conversion.
    }

    if !upload_frames.is_empty() {
        let mut frames: std::sync::MutexGuard<'_, Vec<AnimflowFrame>> =
            state.frames.lock().map_err(|_| BackendError::StateLock)?;
        frames.extend(upload_frames);
    }

    let mut attributes: std::sync::MutexGuard<'_, AnimflowAttributes> = state
        .attributes
        .lock()
        .map_err(|_| BackendError::StateLock)?;
    if *attributes != upload_attributes {
        // TODO - On screen check
    }

    Ok(())
}

#[tauri::command]
pub async fn upload_files<R: Runtime>(
    app: AppHandle<R>,
    state: State<'_, AnimflowState>,
) -> Result<(), BackendError> {
    if let Some(file_paths) = app
        .dialog()
        .file()
        .add_filter("Animflow Upload", &supported_extensions()?)
        .blocking_pick_files()
    {
        for file_path in file_paths
            .iter()
            .filter_map(|path| path.as_path().and_then(|path| path.to_str()))
        {
            //TODO
            // upload_file(&app, &state, file_path);

            println!("{}", file_path)
        }
    }
    Ok(())
}
