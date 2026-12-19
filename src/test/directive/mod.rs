use std::path::PathBuf;
use serde_json::json;
use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;

#[test]
fn if_true() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_true", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_false", &mut config, &json!({}))?;
    assert_eq!(html, "<div></div>");
    Ok(())
}

#[test]
fn if_true_else() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_true_else", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false_else() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_false_else", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>bar</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_true() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_true_elseif_true", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_false() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_true_elseif_false", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false_elseif_false() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_false_elseif_false", &mut config, &json!({}))?;
    assert_eq!(html, "<div></div>");
    Ok(())
}

#[test]
fn if_false_elseif_true() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_false_elseif_true", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>bar</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_false_else() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_true_elseif_false_else", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_true_else() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_true_elseif_true_else", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false_elseif_true_else() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_false_elseif_true_else", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>bar</p></div>");
    Ok(())
}

#[test]
fn if_false_elseif_false_else() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/if_false_elseif_false_else", &mut config, &json!({}))?;
    assert_eq!(html, "<div><p>baz</p></div>");
    Ok(())
}

#[test]
fn for_loop() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = generate("directive/for_loop", &mut config, &json!({}))?;
    assert_eq!(html, "<p>a</p><p>b</p><p>c</p>");
    Ok(())
}
