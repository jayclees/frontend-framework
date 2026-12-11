use crate::config::Config;
use crate::generator::Generator;
use crate::test::file;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use serde_json::{Value, json};
use std::fs::{OpenOptions, create_dir_all};
use std::io::Write;
use std::path::PathBuf;

fn runner(path: &'static str, config: &Config, data: &Value) -> String {
    let tree = TreeBuilder::new().build(Tokenizer::from_string(file(path).unwrap()).tokenize());
    let transformed = Transformer::new().transform(tree, config);
    let rendered = Generator::new(config).render(transformed, data);
    create_artifact(path, &rendered);
    rendered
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
fn basic_html() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/basic_html", &config, &json!({}));
    assert_eq!(html, "<div></div>")
}

#[test]
fn html_attr() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_attr", &config, &json!({}));
    assert_eq!(html, "<div class=\"foo\"></div>")
}

#[test]
fn html_nested() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_nested", &config, &json!({}));
    assert_eq!(html, "<div class=\"foo\"><p></p></div>")
}

#[test]
fn html_nested_attr() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_nested_attr", &config, &json!({}));
    assert_eq!(html, r#"<div class="foo"><p id="bar"></p></div>"#)
}

#[test]
fn html_nested_attr_deep() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/html_nested_attr_deep", &config, &json!({}));
    assert_eq!(
        html,
        r#"<div class="foo"><p id="bar"><span></span></p></div>"#
    )
}

#[test]
fn basic_extend() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/basic_extend", &config, &json!({}));
    assert_eq!(html, r#"<div><p>hello world</p></div>"#)
}

#[test]
fn extend_nested() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/extend_nested", &config, &json!({}));
    assert_eq!(
        html,
        r#"<article><header><h1>this is the title</h1></header><div><p>hello world</p></div></article>"#
    )
}

#[test]
fn basic_slot_component() {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "BasicWithSlot",
        PathBuf::from("test-stubs/generate/component/basic_with_slot_component"),
    );
    let html = runner("generate/use_basic_with_slot_component", &config, &json!({}));
    assert_eq!(html, r#"<b>foo</b>"#)
}

#[test]
fn use_profile_card_component() {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "ProfileCard",
        PathBuf::from("test-stubs/generate/component/profile_card_component"),
    );
    let html = runner("generate/use_profile_card_component", &config, &json!({}));
    assert_eq!(
        html,
        r#"<article class="user"><header><h1 class="user-name">John Doe</h1></header><div><p class="bio">is a programmer</p></div></article>"#,
    )
}

#[test]
fn use_profile_card_component_in_page() {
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
        &config,
        &json!({}),
    );
    assert_eq!(
        html,
        r#"<main class="page"><article class="user"><header><h1 class="user-name">John Doe</h1></header><div><p class="bio">is a programmer</p></div></article></main>"#
    )
}

#[test]
fn plain_include() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/plain_include", &config, &json!({}));
    assert_eq!(html, r#"<p>foo</p>"#)
}

#[test]
fn nested_include() {
    let config = Config::new(PathBuf::from("test-stubs"));
    let html = runner("generate/nested_include", &config, &json!({}));
    assert_eq!(html, r#"<div><p>foo</p><header><h1>bar</h1></header></div>"#)
}

#[test]
fn use_component_with_include() {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "ComponentWithInclude",
        PathBuf::from("test-stubs/generate/component/component_with_include"),
    );
    let html = runner("generate/use_component_with_include", &config, &json!({}));
    assert_eq!(
        html,
        r#"<main><section><p>foo</p></section></main>"#,
    )
}

#[test]
fn use_include_with_component() {
    let mut config = Config::new(PathBuf::from("test-stubs"));
    config.register_component(
        "Foobar",
        PathBuf::from("test-stubs/generate/component/foobar_component"),
    );
    let html = runner("generate/use_include_with_component", &config, &json!({}));
    assert_eq!(
        html,
        r#"<section><p>foobar1</p><p>foobar2</p></section>"#,
    )
}
