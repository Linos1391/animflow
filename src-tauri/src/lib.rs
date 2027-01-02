pub mod asset_tree;
pub mod blockly;
pub mod convert;
pub mod error;
pub mod extension;
pub mod model;
pub mod project;

#[cfg(any(test, feature = "test"))]
pub mod test;

use std::sync::Mutex;

use tauri::Runtime;

#[macro_export]
macro_rules! frame_format {
    ($index:expr) => {
        format!("{:06}.webp", $index)
    };
}
pub const TMP_EXT: &str = "tmp";

#[derive(Debug, Default)]
pub struct GlobalState {
    pub project: Mutex<Option<project::Project>>,
}

pub fn get_invoke_handler<R: Runtime>() -> impl Fn(tauri::ipc::Invoke<R>) -> bool + 'static {
    tauri::generate_handler![
        asset_tree::get_uploaded_assets,
        project::get_projects,
        project::get_valid_project,
        project::open_project,
        project::create_project,
        project::close_project,
        project::rename_project,
        project::duplicate_project,
        project::remove_project,
        extension::supported_extensions,
        blockly::update_workspace_json,
        blockly::load_workspace_json,
        convert::upload_files_with_paths,
        convert::upload_files_with_dialog
    ]
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .level(tauri_plugin_log::log::LevelFilter::Debug)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepSome(3))
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .manage(GlobalState::default())
        .invoke_handler(get_invoke_handler())
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
