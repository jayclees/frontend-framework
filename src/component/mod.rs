use crate::helper::value_as_string;
use crate::tokenizer::Tokenizer;
use crate::tokenizer::token::ExprToken;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::block::{Attr, TreeItem};
use crate::tree_builder::infix::Infix;
use crate::tree_builder::postfix::ValueType;
use serde_json::Value;
use std::fmt::Debug;
use std::path::PathBuf;

pub trait ComponentInterface: Debug {
    fn id(&self) -> &str;

    fn tag(&self) -> &str {
        "div"
    }

    fn default_attributes(&self) -> &Vec<Attr>;

    fn consume_attributes(&mut self, attributes: &mut Vec<Attr>);

    fn tree(&self) -> Vec<TreeItem>;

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
        let mut infix = Infix::new();
        infix.add(ExprToken::String("\"en\"".to_owned()));
        AppComponent {
            default_attributes: vec![Attr::new("lang".to_owned(), infix.convert())],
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

    fn tree(&self) -> Vec<TreeItem> {
        unreachable!()
    }

    fn before_render(&self, _states: &Vec<&Value>) -> String {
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

    fn after_content(&self, _states: &Vec<&Value>) -> String {
        "</body>".to_owned()
    }

    fn after_render(&self, _states: &Vec<&Value>) -> String {
        "".to_owned()
    }
}

#[derive(Debug)]
pub struct CustomComponent {
    id: String,
    tree: Vec<TreeItem>,
    default_attributes: Vec<Attr>,
    attributes: Vec<Attr>,
}

impl CustomComponent {
    pub(crate) fn new(id: String, source: PathBuf) -> Self {
        CustomComponent {
            id,
            tree: TreeBuilder::new()
                .build(Tokenizer::new(source).tokenize())
                .take(),
            default_attributes: vec![],
            attributes: vec![],
        }
    }
}

impl ComponentInterface for CustomComponent {
    fn id(&self) -> &str {
        self.id.as_str()
    }

    fn tag(&self) -> &str {
        for item in &self.tree {
            if let TreeItem::Block(block) = item {
                return block.tag();
            }
        }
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

    fn tree(&self) -> Vec<TreeItem> {
        self.tree.clone()
    }

    fn before_render(&self, _states: &Vec<&Value>) -> String {
        "".to_owned()
    }

    fn before_content(&self, _states: &Vec<&Value>) -> String {
        "".to_owned()
    }

    fn after_content(&self, _states: &Vec<&Value>) -> String {
        "".to_owned()
    }

    fn after_render(&self, _states: &Vec<&Value>) -> String {
        "".to_owned()
    }
}
