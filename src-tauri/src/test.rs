use std::{fs, path::PathBuf};
use tauri::{
    test::{mock_builder, mock_context, noop_assets, MockRuntime},
    App, Manager,
};

use crate::{model::Project, project::get_valid_project, GlobalState};

const TEST_IDENTIFIER: &str = "com.linos1391.test_animflow";
const TEST_PROJECT: &str = "__test_project";

pub struct TestContext {
    app: App<MockRuntime>,
}
impl TestContext {
    pub fn new() -> Result<Self, tauri::Error> {
        let mut context = mock_context(noop_assets());
        context.config_mut().identifier = TEST_IDENTIFIER.to_string();

        let test_app = Self {
            app: mock_builder()
                .plugin(tauri_plugin_log::Builder::new().skip_logger().build())
                .manage(GlobalState::default())
                .build(context)?,
        };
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
    pub fn create_separate_project(&self) -> Option<Project> {
        let valid_project = get_valid_project(self.app.handle().to_owned(), TEST_PROJECT)
            .expect("Unable to get valid project name");
        Project::create(self.app.handle(), &valid_project).ok()
    }
    pub fn create_project(&self) {
        *self.app.state::<GlobalState>().project.lock().unwrap() = self.create_separate_project();
    }
    pub fn clean_up(&self) -> Result<(), tauri::Error> {
        fs::remove_dir_all(self.get_app_path()?)?;
        Ok(())
    }
}
