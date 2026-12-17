use crate::config::Config;
use crate::test::generate;
use serde_json::json;
use std::path::PathBuf;
use crate::error::ErrorType;

#[test]
fn test_prop_data_injection() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "Post",
        PathBuf::from("test-stubs/function/component/post_component_receive_props"),
    );
    let html = generate(
        "function/component_receives_prop",
        &mut config,
        &json!({ "content": "Content here..." }),
    )?;
    assert_eq!(html, "<article><header>Hello world!</header><div>Content here...</div></article>");

    Ok(())
}
