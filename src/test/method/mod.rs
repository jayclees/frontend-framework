use serde_json::json;
use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;

#[test]
fn array_len() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("method/array_len", &mut config, &json!({
        "array": ["a", "b", "c", "d", "e"],
    }))?;
    assert_eq!(html, r#"<p>4</p>"#);
    Ok(())
}
