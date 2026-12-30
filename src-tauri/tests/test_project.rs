use std::{assert_matches, fs};

use animflow_lib::{
    frame_format,
    test::{TestContext, TEST_FRAME_FILE, TEST_PROJECT},
    GlobalState,
};
use tauri::Manager;

#[test]
fn test_get_project() {
    let test_context = TestContext::new().unwrap();
    let project = test_context.create_separate_project(None).unwrap();
    let test_frame_path = project.get_frames_path().unwrap().join(TEST_FRAME_FILE);

    // A file somehow made into app directory. (they should all be projects dir)
    fs::File::create_new(
        project
            .get_project_path()
            .to_path_buf()
            .with_extension("file"),
    )
    .unwrap();

    // a project with no frames
    fs::create_dir_all(&test_frame_path).unwrap();
    let empty_project: serde_json::Value = test_context
        .get_ipc_response("get_projects", serde_json::json!({}))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        empty_project,
        serde_json::json!({
            TEST_PROJECT: serde_json::Value::Null
        }),
    );

    // a normal project with frames and thumbnail accorded to it
    for index in 1..5 {
        fs::File::create_new(test_frame_path.join(frame_format!(index))).unwrap();
    }
    let valid_project: serde_json::Value = test_context
        .get_ipc_response("get_projects", serde_json::json!({}))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        valid_project,
        serde_json::json!({
            TEST_PROJECT: test_frame_path.join(frame_format!(1))
        }),
    );

    test_context.clean_up().unwrap();
}

#[test]
fn test_get_valid_project() {
    let test_context = TestContext::new().unwrap();

    // a normal project with no duplicate yet
    let normal_project_name = "normal project";
    test_context.create_separate_project(Some(normal_project_name));
    let normal_project: serde_json::Value = test_context
        .get_ipc_response(
            "get_valid_project",
            serde_json::json!({"projectName": normal_project_name}),
        )
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        normal_project,
        serde_json::Value::String(format!("{}_1", normal_project_name))
    );

    // duplicated project, have index 1
    let duplicated_project_name = format!("{}_1", TEST_PROJECT);
    test_context.create_separate_project(Some(&duplicated_project_name));
    let duplicated_project: serde_json::Value = test_context
        .get_ipc_response(
            "get_valid_project",
            serde_json::json!({"projectName": duplicated_project_name}),
        )
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        duplicated_project,
        serde_json::Value::String(format!("{}_2", TEST_PROJECT))
    );

    // project with snake case name
    let snake_case_project_name = format!("{}_new", TEST_PROJECT);
    test_context.create_separate_project(Some(&snake_case_project_name));
    let snake_case_project: serde_json::Value = test_context
        .get_ipc_response(
            "get_valid_project",
            serde_json::json!({"projectName": &snake_case_project_name}),
        )
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        snake_case_project,
        serde_json::Value::String(format!("{}_1", snake_case_project_name))
    );

    // project ends that name with `_`
    let strange_project_name = format!("{}_", TEST_PROJECT);
    test_context.create_separate_project(Some(&strange_project_name));
    let strange_project: serde_json::Value = test_context
        .get_ipc_response(
            "get_valid_project",
            serde_json::json!({"projectName": &strange_project_name}),
        )
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        strange_project,
        serde_json::Value::String(format!("{}_1", strange_project_name))
    );

    test_context.clean_up().unwrap();
}

#[test]
fn test_project_manipulation() {
    let test_context = TestContext::new().unwrap();
    let global_state = test_context.get_app().state::<GlobalState>();
    let test_app_path = test_context.get_app_path().unwrap().join("animflow");
    let test_project_path = test_app_path.join(TEST_PROJECT);

    // create a valid project
    test_context
        .get_ipc_response(
            "create_project",
            serde_json::json!({"projectName": TEST_PROJECT}),
        )
        .unwrap();
    assert_eq!(
        global_state
            .project
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .get_project_path(),
        test_project_path
    );
    assert!(test_project_path.is_dir());

    // create an invalid project (already exist)
    let create_project_error = test_context
        .get_ipc_response(
            "create_project",
            serde_json::json!({"projectName": TEST_PROJECT}),
        )
        .err()
        .unwrap();
    assert_matches!(
        create_project_error,
        serde_json::Value::Object(error)
            if error["kind"] == "I/O Error" && error["message"] == "Project is invalid",
    );

    // close project
    test_context
        .get_ipc_response("close_project", serde_json::json!({}))
        .unwrap();
    assert!(global_state.project.lock().unwrap().is_none());

    // open a valid project
    test_context
        .get_ipc_response(
            "open_project",
            serde_json::json!({"projectName": TEST_PROJECT}),
        )
        .unwrap();
    assert_eq!(
        global_state
            .project
            .lock()
            .unwrap()
            .as_ref()
            .unwrap()
            .get_project_path(),
        test_project_path
    );

    // duplicate project
    test_context
        .get_ipc_response(
            "duplicate_project",
            serde_json::json!({"projectName": TEST_PROJECT}),
        )
        .unwrap();
    assert!(test_project_path.is_dir());
    assert!(test_app_path.join(format!("{}_1", TEST_PROJECT)).is_dir());

    // remove project
    test_context
        .get_ipc_response(
            "remove_project",
            serde_json::json!({"projectName": TEST_PROJECT}),
        )
        .unwrap();
    assert!(!test_project_path.exists());

    // open an invalid project (doesn't exist)
    let open_project_error = test_context
        .get_ipc_response(
            "open_project",
            serde_json::json!({"projectName": TEST_PROJECT}),
        )
        .err()
        .unwrap();
    assert_matches!(
        open_project_error,
        serde_json::Value::Object(error)
            if error["kind"] == "I/O Error" && error["message"] == "Project is invalid",
    );

    // rename project to different name
    test_context
        .get_ipc_response(
            "rename_project",
            serde_json::json!({
                "projectName": format!("{}_1", TEST_PROJECT),
                "destName": format!("{}_2", TEST_PROJECT)
            }),
        )
        .unwrap();
    assert!(!test_app_path.join(format!("{}_1", TEST_PROJECT)).exists());
    assert!(test_app_path.join(format!("{}_2", TEST_PROJECT)).is_dir());

    // close project with no project state.
    test_context
        .get_ipc_response("close_project", serde_json::json!({}))
        .unwrap();
    let close_project_error = test_context
        .get_ipc_response("close_project", serde_json::json!({}))
        .err()
        .unwrap();
    assert_matches!(
        close_project_error,
        serde_json::Value::Object(error)
            if error["kind"] == "I/O Error" && error["message"] == "Cannot find project",
    );

    test_context.clean_up().unwrap();
}
