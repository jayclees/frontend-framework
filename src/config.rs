use crate::component::{ComponentInterface, CustomComponent};
use std::path::PathBuf;

pub struct Config {
    component_registry: Vec<CustomComponent>,
}

impl Config {
    pub fn new() -> Self {
        Self {
            component_registry: vec![],
        }
    }

    pub fn register_component(&mut self, tag: &'static str, source: PathBuf) {
        self.component_registry
            .push(CustomComponent::new(tag.to_owned(), source))
    }

    pub fn get_component(&self, tag: &String) -> Option<&dyn ComponentInterface> {
        if let Some(component) = self.component_registry
            .iter()
            .find(|c| c.tag() == tag) {
            return Some(component)
        }
        None
    }

    pub fn component_registry(&self) -> &Vec<CustomComponent> {
        &self.component_registry
    }
}
