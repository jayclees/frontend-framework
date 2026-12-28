use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;
use serde_json::json;
use std::path::PathBuf;
use crate::expression::Carrier;

#[test]
fn test_prop_data_injection() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "Post".to_owned(),
        PathBuf::from("function/component/post_component_receive_props"),
    );
    let html = generate(
        "function/component_receives_prop",
        &mut config,
        &Carrier::Owned(json!({ "content": "Content here..." })),
    )?;
    assert_eq!(
        html,
        "<article><header>Hello world!</header><div>Content here...</div></article>"
    );

    Ok(())
}
