use animflow_lib::extension;

const IMAGE_EXT: &[&str] = &[
    "gif", "ico", "jpg", "jpeg", "png", "bmp", "tiff", "tif", "tga", "pbm", "pam", "ppm", "pgm",
    "pnm", "ff", "avif", "webp", "exr", "qoi", "dds", "hdr", "pcx",
];
const VIDEO_EXT: &[&str] = &["mp4", "avi", "mkv", "mov", "flv", "webm"];

#[test]
fn test_image_extension() {
    let supported_extensions = extension::supported_image_extensions();
    assert_eq!(
        supported_extensions,
        IMAGE_EXT.to_vec(),
        "Retrieve inaccurate image extensions"
    )
}

#[test]
fn test_video_extension() {
    let supported_extensions = extension::supported_video_extensions();
    assert_eq!(
        supported_extensions,
        VIDEO_EXT.to_vec(),
        "Retrieve inaccurate video extensions"
    )
}

#[test]
fn test_all_extension() {
    let supported_extensions =
        extension::supported_extensions().expect("Cannot retrieve supported all extensions");
    let mut correct_extensions = [&[extension::ANIMFLOW_EXTENSION], IMAGE_EXT, VIDEO_EXT].concat();
    correct_extensions.sort();
    assert_eq!(
        supported_extensions, correct_extensions,
        "Retrieve inaccurate extensions"
    )
}
