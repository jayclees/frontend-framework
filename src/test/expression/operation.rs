use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;
use serde_json::json;
use std::path::PathBuf;

#[test]
fn two_operands() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("expression/operation/two_operands", &mut config, &json!({}))?;
    assert_eq!(html, "<p>3</p><p>4</p><p>12</p><p>1</p><p>27</p>");
    Ok(())
}
