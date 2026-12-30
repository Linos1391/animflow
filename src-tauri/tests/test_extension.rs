use std::assert_matches;

use animflow_lib::{extension, test::TestContext};

const IMAGE_EXT: &[&str] = &[
    "gif", "ico", "jpg", "jpeg", "png", "bmp", "tiff", "tif", "tga", "pbm", "pam", "ppm", "pgm",
    "pnm", "ff", "avif", "webp", "exr", "qoi", "dds", "hdr", "pcx",
];
const VIDEO_EXT: &[&str] = &["mp4", "avi", "mkv", "mov", "flv", "webm"];

#[test]
fn test_individual_extension() {
    assert_eq!(
        extension::supported_image_extensions(),
        IMAGE_EXT.to_vec(),
        "Retrieve inaccurate image extensions"
    );
    assert_eq!(
        extension::supported_video_extensions(),
        VIDEO_EXT.to_vec(),
        "Retrieve inaccurate video extensions"
    )
}

#[test]
fn test_all_extension() {
    let test_context = TestContext::new().unwrap();
    let supported_extensions: serde_json::Value = test_context
        .get_ipc_response("supported_extensions", serde_json::json!({}))
        .unwrap()
        .deserialize()
        .unwrap();

    let mut correct_extensions = [&[extension::ANIMFLOW_EXTENSION], IMAGE_EXT, VIDEO_EXT].concat();
    correct_extensions.sort();
    assert_eq!(
        supported_extensions
            .as_array()
            .unwrap()
            .iter()
            .map(|value| value.as_str().unwrap())
            .collect::<Vec<&str>>(),
        correct_extensions,
        "Retrieve inaccurate extensions"
    )
}
