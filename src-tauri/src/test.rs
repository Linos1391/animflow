use std::{fs, path::PathBuf};
use tauri::{
    ipc::InvokeBody,
    test::{get_ipc_response, mock_builder, mock_context, noop_assets, MockRuntime, INVOKE_KEY},
    webview::InvokeRequest,
    App, Manager, WebviewWindow,
};

use crate::{get_invoke_handler, model, project, GlobalState};

pub const TEST_IDENTIFIER: &str = "com.linos1391.test_animflow";
pub const TEST_PROJECT: &str = "__test_project";
pub const TEST_FRAME_FILE: &str = "__test_frame_file";

pub struct TestContext {
    app: App<MockRuntime>,
    webview: WebviewWindow<MockRuntime>,
}
impl TestContext {
    pub fn new() -> Result<Self, tauri::Error> {
        let mut context = mock_context(noop_assets());
        context.config_mut().identifier = TEST_IDENTIFIER.to_string();

        let app: App<MockRuntime> = mock_builder()
            .plugin(tauri_plugin_log::Builder::new().skip_logger().build())
            .manage(GlobalState::default())
            .invoke_handler(get_invoke_handler())
            .build(context)?;
        let webview: WebviewWindow<MockRuntime> =
            tauri::WebviewWindowBuilder::new(&app, "main", Default::default()).build()?;
        let test_app: TestContext = Self { app, webview };

        test_app.clean_up().ok();
        fs::create_dir_all(test_app.get_app_path()?).ok();

        Ok(test_app)
    }
    pub fn get_app(&self) -> &App<MockRuntime> {
        &self.app
    }
    pub fn get_app_path(&self) -> tauri::Result<PathBuf> {
        self.app.path().app_local_data_dir()
    }
    pub fn create_separate_project(&self, custom_name: Option<&str>) -> Option<model::Project> {
        let valid_project = project::get_valid_project(
            self.app.handle().to_owned(),
            custom_name.unwrap_or(TEST_PROJECT),
        )
        .expect("Unable to get valid project name");
        model::Project::create(self.app.handle(), &valid_project).ok()
    }
    pub fn create_project(&self) {
        *self.app.state::<GlobalState>().project.lock().unwrap() = self.create_separate_project(None);
    }
    pub fn clean_up(&self) -> Result<(), tauri::Error> {
        fs::remove_dir_all(self.get_app_path()?)?;
        Ok(())
    }
    pub fn get_ipc_response(
        &self,
        cmd: &str,
        args: serde_json::Value,
    ) -> Result<tauri::ipc::InvokeResponseBody, serde_json::Value> {
        get_ipc_response(
            &self.webview,
            InvokeRequest {
                cmd: cmd.into(),
                callback: tauri::ipc::CallbackFn(0),
                error: tauri::ipc::CallbackFn(1),
                url: self.webview.url().unwrap(),
                body: InvokeBody::Json(args),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            },
        )
    }
}
