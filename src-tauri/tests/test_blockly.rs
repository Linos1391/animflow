use std::{assert_matches, fs};

use animflow_lib::{test::TestContext, GlobalState};
use tauri::Manager;

#[tokio::test]
async fn test_update_workspace() {
    let test_context = TestContext::new().unwrap();
    let app = test_context.get_app();

    test_context.create_project();
    let workspace_path = app
        .state::<GlobalState>()
        .project
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .get_workspace_path()
        .unwrap();
    let json_data = serde_json::json!({"test": "something"});

    // when project exists.
    test_context
        .get_ipc_response(
            "update_workspace_json",
            serde_json::json!({
                "jsonData": json_data.clone()
            }),
        )
        .unwrap();
    let file_json_data =
        serde_json::from_str::<serde_json::Value>(&fs::read_to_string(workspace_path).unwrap())
            .unwrap();
    assert_eq!(file_json_data, json_data, "Updated wrong json data");

    // when it doesn't on real path.
    test_context.clean_up().unwrap();
    let no_directory_error = test_context
        .get_ipc_response(
            "update_workspace_json",
            serde_json::json!({
                "jsonData": json_data.clone()
            }),
        )
        .err();
    assert_matches!(
        no_directory_error,
        Some(serde_json::Value::Object(error))
            if error["kind"] == "I/O Error",
        "App neglects when project directory is wiped out"
    );

    // when it doesn't in global state
    *test_context
        .get_app()
        .state::<GlobalState>()
        .project
        .lock()
        .unwrap() = None;
    let no_state_error = test_context
        .get_ipc_response(
            "update_workspace_json",
            serde_json::json!({
                "jsonData": json_data.clone()
            }),
        )
        .err();
    assert_matches!(
        no_state_error,
        Some(serde_json::Value::Object(error))
            if error["kind"] == "I/O Error" && error["message"] == "Cannot find project",
        "App neglects unset project state"
    );
}

#[tokio::test]
async fn test_load_workspace() {
    let test_context = TestContext::new().unwrap();
    let app = test_context.get_app();

    test_context.create_project();
    let workspace_path = app
        .state::<GlobalState>()
        .project
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .get_workspace_path()
        .unwrap();
    let json_data = serde_json::json!({"test": "something"});

    // when workspace exists.
    fs::write(
        &workspace_path,
        serde_json::to_string_pretty(&json_data).unwrap(),
    )
    .unwrap();
    let file_json_data: serde_json::Value = test_context
        .get_ipc_response("load_workspace_json", serde_json::json!({}))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(file_json_data, json_data, "Loaded wrong json data");

    // when workspace is not in JSON.
    fs::write(&workspace_path, "Not JSON").unwrap();
    let not_json_data: serde_json::Value = test_context
        .get_ipc_response("load_workspace_json", serde_json::json!({}))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        not_json_data,
        serde_json::Value::Null,
        "App neglects when json file is not in json"
    );

    let file_json_data: serde_json::Value = test_context
        .get_ipc_response("load_workspace_json", serde_json::json!({}))
        .unwrap()
        .deserialize()
        .unwrap();
    assert_eq!(
        file_json_data,
        serde_json::Value::Null,
        "App neglects when json doesn't exist"
    );

    // when it doesn't on real path.
    test_context.clean_up().unwrap();
    let no_directory_error = test_context
        .get_ipc_response("load_workspace_json", serde_json::json!({}))
        .err();
    assert_matches!(
        no_directory_error,
        Some(serde_json::Value::Object(error))
            if error["kind"] == "I/O Error",
        "App neglects when project directory is wiped out"
    );

    // when it doesn't in global state
    *test_context
        .get_app()
        .state::<GlobalState>()
        .project
        .lock()
        .unwrap() = None;
    let no_state_error = test_context
        .get_ipc_response("load_workspace_json", serde_json::json!({}))
        .err();
    assert_matches!(
        no_state_error,
        Some(serde_json::Value::Object(error))
            if error["kind"] == "I/O Error" && error["message"] == "Cannot find project",
        "App neglects unset project state"
    );
}
