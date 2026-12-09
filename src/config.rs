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

    pub fn register_component(&mut self, id: &'static str, source: PathBuf) {
        // todo disallow using standard html5 tags for component names
        self.component_registry
            .push(Box::new(CustomComponent::new(id.to_owned(), source)))
    }

    pub fn get_component(&self, id: &String) -> Option<&dyn ComponentInterface> {
        if let Some(component) = self.component_registry.iter().find(|c| c.id() == id) {
            return Some(component.as_ref());
        }
        None
    }
}
