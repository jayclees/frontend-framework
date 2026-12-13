use crate::config::Config;
use crate::error::ErrorType;
use crate::generator::Generator;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use serde_json::{Value, json};
use std::fs::{OpenOptions, create_dir_all};
use std::io::Write;
use std::path::PathBuf;

fn runner(path: &'static str, config: &mut Config, data: &Value) -> Result<String, ErrorType> {
    let tokens = Tokenizer::new(config.root().join::<PathBuf>(path.into())).tokenize()?;
    let tree = TreeBuilder::new().build(tokens)?;
    let transformed = Transformer::new().transform(tree, config)?;
    let rendered = Generator::new().render(transformed, data, config)?;
    create_artifact(path, &rendered);
    Ok(rendered)
}

fn create_artifact(path: &str, rendered: &String) {
    let filename = path.split("/").last().unwrap();
    let target_file = PathBuf::from(format!("test-stubs/artifacts/{}.html", path));
    let target_dir = PathBuf::from(format!(
        "test-stubs/artifacts/{}",
        path.replace(filename, "")
    ));
    create_dir_all(target_dir).unwrap();
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(target_file.clone())
        .unwrap();

    match file.write(rendered.as_bytes()) {
        Ok(written) => {
            println!(
                "{written} bytes written to:\n{}:1:1",
                target_file.canonicalize().unwrap().display()
            );
        }
        Err(e) => {
            eprintln!("{e}");
        }
    }
}

#[test]
fn basic_html() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/basic_html", &mut config, &json!({}))?;
    assert_eq!(html, "<div></div>");
    Ok(())
}

#[test]
fn html_attr() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_attr", &mut config, &json!({}))?;
    assert_eq!(html, "<div class=\"foo\"></div>");
    Ok(())
}

#[test]
fn html_nested() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_nested", &mut config, &json!({}))?;
    assert_eq!(html, "<div class=\"foo\"><p></p></div>");
    Ok(())
}

#[test]
fn html_nested_attr() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_nested_attr", &mut config, &json!({}))?;
    assert_eq!(html, r#"<div class="foo"><p id="bar"></p></div>"#);
    Ok(())
}

#[test]
fn html_nested_attr_deep() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_nested_attr_deep", &mut config, &json!({}))?;
    assert_eq!(
        html,
        r#"<div class="foo"><p id="bar"><span></span></p></div>"#
    );
    Ok(())
}

#[test]
fn basic_extend() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/basic_extend", &mut config, &json!({}))?;
    assert_eq!(html, r#"<div><p>hello world</p></div>"#);
    Ok(())
}

#[test]
fn extend_nested() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/extend_nested", &mut config, &json!({}))?;
    assert_eq!(
        html,
        r#"<article><header><h1>this is the title</h1></header><div><p>hello world</p></div></article>"#
    );
    Ok(())
}

#[test]
fn basic_slot_component() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "BasicWithSlot",
        PathBuf::from("test-stubs/generate/component/basic_with_slot_component"),
    );
    let html = runner(
        "generate/use_basic_with_slot_component",
        &mut config,
        &json!({}),
    )?;
    assert_eq!(html, r#"<b>foo</b>"#);
    Ok(())
}

#[test]
fn use_profile_card_component() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "ProfileCard",
        PathBuf::from("test-stubs/generate/component/profile_card_component"),
    );
    let html = runner(
        "generate/use_profile_card_component",
        &mut config,
        &json!({}),
    )?;
    assert_eq!(
        html,
        r#"<article class="user"><header><h1 class="user-name">John Doe</h1></header><div><p class="bio">is a programmer</p></div></article>"#,
    );
    Ok(())
}

#[test]
fn use_profile_card_component_in_page() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "Page",
        PathBuf::from("test-stubs/generate/component/page_component"),
    );
    config.register_component(
        "ProfileCard",
        PathBuf::from("test-stubs/generate/component/profile_card_component"),
    );
    let html = runner(
        "generate/use_profile_card_component_in_page",
        &mut config,
        &json!({}),
    )?;
    assert_eq!(
        html,
        r#"<main class="page"><article class="user"><header><h1 class="user-name">John Doe</h1></header><div><p class="bio">is a programmer</p></div></article></main>"#
    );
    Ok(())
}

#[test]
fn plain_include() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/plain_include", &mut config, &json!({}))?;
    assert_eq!(html, r#"<p>foo</p>"#);
    Ok(())
}

#[test]
fn nested_include() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/nested_include", &mut config, &json!({}))?;
    assert_eq!(
        html,
        r#"<div><p>foo</p><header><h1>bar</h1></header></div>"#
    );
    Ok(())
}

#[test]
fn use_component_with_include() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "ComponentWithInclude",
        PathBuf::from("test-stubs/generate/component/component_with_include"),
    );
    let html = runner(
        "generate/use_component_with_include",
        &mut config,
        &json!({}),
    )?;
    assert_eq!(html, r#"<main><section><p>foo</p></section></main>"#,);
    Ok(())
}

#[test]
fn use_include_with_component() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "Foobar",
        PathBuf::from("test-stubs/generate/component/foobar_component"),
    );
    let html = runner(
        "generate/use_include_with_component",
        &mut config,
        &json!({}),
    )?;
    assert_eq!(html, r#"<section><p>foobar1</p><p>foobar2</p></section>"#,);
    Ok(())
}

#[test]
fn use_internal_component() -> Result<(), ErrorType> {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component_internal("RouterLink", "a { href: \"/about\", @text(\"about page\") }");
    let html = runner(
        "generate/use_internal_component",
        &mut config,
        &json!({}),
    )?;
    assert_eq!(html, r#"<a href="/about">about page</a>"#,);
    Ok(())
}
