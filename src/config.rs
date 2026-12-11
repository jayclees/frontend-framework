use crate::component::ComponentType;
use std::path::PathBuf;

pub struct Config {
    root: PathBuf,
    component_registry: Vec<ComponentType>,
}

impl Config {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            component_registry: vec![],
        }
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }

    pub fn register_component(&mut self, id: &'static str, source: PathBuf) {
        // todo disallow using standard html5 tags for component names
        match ComponentType::new(id.to_owned(), source) {
            Ok(component_type) => self.component_registry.push(component_type),
            Err(err) => panic!("{}", err.msg()),
        }
    }

    pub fn get_component_type(&self, id: &String) -> Option<&ComponentType> {
        self.component_registry
            .iter()
            .find(|&component| component.id() == id)
    }
}
