use crate::config::Config;
use crate::generator::Generator;
use crate::test::file;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use serde_json::{Value, json};

fn runner(path: &'static str, config: &Config, data: &Value) -> String {
    let string = file(path).unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    let tokens = tokenizer.tokenize();
    let tree = TreeBuilder::new().build(tokens);
    let transformed = Transformer::new().transform(tree, config);
    Generator::new(config).render(transformed, data)
}

#[test]
fn basic_html() {
    let config = Config::new();
    let html = runner("generate/basic_html", &config, &json!({}));
    assert_eq!(html, "<div></div>")
}

#[test]
fn basic_html_attr() {
    let config = Config::new();
    let html = runner("generate/basic_html_attr", &config, &json!({}));
    assert_eq!(html, "<div class=\"foo\"></div>")
}

#[test]
fn basic_html_nested() {
    let config = Config::new();
    let html = runner("generate/basic_html_attr", &config, &json!({}));
    assert_eq!(html, "<div class=\"foo\"><p></p></div>")
}

#[test]
fn basic_html_nested_attr() {
    let config = Config::new();
    let html = runner("generate/basic_html_nested_attr", &config, &json!({}));
    assert_eq!(html, r#"<div class="foo"><p id="bar"></p></div>"#)
}

#[test]
fn basic_html_nested_attr_deep() {
    let config = Config::new();
    let html = runner("generate/basic_html_nested_attr_deep", &config, &json!({}));
    assert_eq!(html, r#"<div class="foo"><p id="bar"><span></span></p></div>"#)
}

#[test]
fn basic_extend() {
    let config = Config::new();
    let html = runner("generate/basic_extend", &config, &json!({}));
    assert_eq!(html, r#"<div><p>hello world</p></div>"#)
}
