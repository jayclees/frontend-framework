use crate::parser::tree_builder::block::Attr;
use std::fmt::Debug;
use serde_json::Value;
use crate::helper::value_as_string;
use crate::parser::tree_builder::postfix::ValueType;

pub trait ComponentInterface: Debug {
    fn id(&self) -> &str;

    fn tag(&self) -> &str {
        "div"
    }

    fn default_attributes(&self) -> Vec<Attr>;

    fn consume_attributes(&mut self, attributes: &mut Vec<Attr>);

    // Hooks

    fn before_render(&self, states: &Vec<&Value>) -> String;
    fn before_content(&self, states: &Vec<&Value>) -> String;
    fn after_content(&self, states: &Vec<&Value>) -> String;
    fn after_render(&self, states: &Vec<&Value>) -> String;
}

#[derive(Debug)]
pub struct AppComponent {
    attributes: Vec<Attr>,
}

impl AppComponent {
    pub(crate) fn new() -> Self {
        AppComponent { attributes: vec![] }
    }
}

impl ComponentInterface for AppComponent {
    fn id(&self) -> &str {
        "App"
    }

    fn tag(&self) -> &str {
        "html"
    }

    fn default_attributes(&self) -> Vec<Attr> {
        vec![]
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
            if let Some(attr) = self.attributes
                .iter()
                .find(|attr| attr.handle().to_lowercase() == "title") {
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
