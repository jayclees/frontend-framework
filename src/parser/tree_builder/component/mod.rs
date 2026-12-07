use crate::helper::value_as_string;
use crate::parser::tokenizer::token::{ExprToken, Token};
use crate::parser::tree_builder::block::Attr;
use crate::parser::tree_builder::postfix::ValueType;
use serde_json::Value;
use std::fmt::Debug;
use std::path::PathBuf;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::TreeItem;

pub trait ComponentInterface: Debug {
    fn id(&self) -> &str;

    fn tag(&self) -> &str {
        "div"
    }

    fn default_attributes(&self) -> &Vec<Attr>;

    fn consume_attributes(&mut self, attributes: &mut Vec<Attr>);

    // Hooks

    fn before_render(&self, states: &Vec<&Value>) -> String;
    fn before_content(&self, states: &Vec<&Value>) -> String;
    fn after_content(&self, states: &Vec<&Value>) -> String;
    fn after_render(&self, states: &Vec<&Value>) -> String;
}

#[derive(Debug)]
pub struct AppComponent {
    default_attributes: Vec<Attr>,
    attributes: Vec<Attr>,
}

impl AppComponent {
    pub(crate) fn new() -> Self {
        AppComponent {
            default_attributes: vec![Attr::new(
                "lang".to_owned(),
                vec![ExprToken::String("\"en\"".to_owned())],
            )],
            attributes: vec![],
        }
    }
}

impl ComponentInterface for AppComponent {
    fn id(&self) -> &str {
        "App"
    }

    fn tag(&self) -> &str {
        "html"
    }

    fn default_attributes(&self) -> &Vec<Attr> {
        &self.default_attributes
    }

    fn consume_attributes(&mut self, attributes: &mut Vec<Attr>) {
        let found = attributes
            .iter()
            .enumerate()
            .find(|(_, attr)| attr.handle().to_lowercase() == "title");
        if let Some((i, _)) = found {
            self.attributes.push(attributes.remove(i))
        }
    }

    fn before_render(&self, states: &Vec<&Value>) -> String {
        "<!doctype html>".to_owned()
    }

    fn before_content(&self, states: &Vec<&Value>) -> String {
        format!(
            "<head><title>{}</title></head><body>",
            if let Some(attr) = self
                .attributes
                .iter()
                .find(|attr| attr.handle().to_lowercase() == "title")
            {
                match attr.evaluate(states) {
                    ValueType::Reference(val) => value_as_string(val),
                    ValueType::New(val) => value_as_string(&val),
                }
            } else {
                "".to_owned()
            }
        )
    }

    fn after_content(&self, states: &Vec<&Value>) -> String {
        "</body>".to_owned()
    }

    fn after_render(&self, states: &Vec<&Value>) -> String {
        "".to_owned()
    }
}

#[derive(Debug)]
pub struct CustomComponent {
    tag: String,
    tokens: Vec<Token>,
    default_attributes: Vec<Attr>,
    attributes: Vec<Attr>,
}

impl CustomComponent {
    pub(crate) fn new(tag: String, source: PathBuf) -> Self {
        CustomComponent {
            tag,
            tokens: Tokenizer::new(source).tokenize(),
            default_attributes: vec![],
            attributes: vec![],
        }
    }
}

impl ComponentInterface for CustomComponent {
    fn id(&self) -> &str {
        self.tag.as_str()
    }

    fn tag(&self) -> &str {
        "div"
    }

    fn default_attributes(&self) -> &Vec<Attr> {
        &self.default_attributes
    }

    fn consume_attributes(&mut self, attributes: &mut Vec<Attr>) {
        for handle in vec![""] {
            let found = attributes
                .iter()
                .enumerate()
                .find(|(_, attr)| attr.handle().to_lowercase() == handle);
            if let Some((i, _)) = found {
                self.attributes.push(attributes.remove(i))
            }
        }
    }

    fn before_render(&self, states: &Vec<&Value>) -> String {
        "".to_owned()
    }

    fn before_content(&self, states: &Vec<&Value>) -> String {
        "".to_owned()
    }

    fn after_content(&self, states: &Vec<&Value>) -> String {
        "".to_owned()
    }

    fn after_render(&self, states: &Vec<&Value>) -> String {
        "".to_owned()
    }
}
