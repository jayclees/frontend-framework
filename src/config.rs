use crate::component::{ComponentInterface, CustomComponent};
use std::path::PathBuf;

pub struct Config {
    component_registry: Vec<Box<dyn ComponentInterface>>,
}

impl Config {
    pub fn new() -> Self {
        Self {
            component_registry: vec![],
        }
    }

    pub fn register_component(&mut self, tag: &'static str, source: PathBuf) {
        // todo disallow using standard html5 tags for component names
        self.component_registry
            .push(Box::new(CustomComponent::new(tag.to_owned(), source)))
    }

    pub fn get_component(&self, tag: &String) -> Option<&dyn ComponentInterface> {
        if let Some(component) = self.component_registry.iter().find(|c| c.id() == tag) {
            return Some(component.as_ref());
        }
        None
    }
}
