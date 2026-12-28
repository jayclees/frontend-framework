mod std_components;

use crate::Env;
use crate::component::ComponentType;
use crate::config::std_components::app;
use crate::error::ErrorType;
use std::path::PathBuf;

#[derive(Debug)]
pub struct Config<'cfg, 'state> {
    env: Env,
    lang: String,
    root: PathBuf,
    component_registry: Vec<ComponentType<'cfg, 'state>>,
}

impl<'cfg, 'state> Config<'cfg, 'state> {
    pub fn new(env: Env, lang: String, root: PathBuf) -> Self {
        Self {
            env,
            lang: lang.clone(),
            root,
            component_registry: vec![],
        }
    }

    #[cfg(test)]
    pub fn testing() -> Self {
        Self {
            env: Env::Dev,
            lang: "en".to_owned(),
            root: PathBuf::from("test-stubs"),
            component_registry: vec![],
        }
    }

    pub(crate) fn lang(&self) -> &String {
        &self.lang
    }

    pub fn root(&self) -> &PathBuf {
        &self.root
    }

    pub fn register_internal_components(&mut self) {
        app(self);
    }

    pub fn register_component_internal(&mut self, id: &'static str, source: &'static str) {
        self.component_registry
            .push(ComponentType::internal(id.to_owned(), source))
    }

    pub fn register_component(&mut self, id: String, source: PathBuf) {
        // todo disallow using standard html5 tags for component names
        let mut path = self.root.clone();
        path.push(source);
        self.component_registry.push(ComponentType::new(id, path))
    }

    pub fn get_component_type(&mut self, id: &String) -> Result<Option<&ComponentType>, ErrorType> {
        let found = self
            .component_registry
            .iter()
            .position(|component| component.id() == id);

        if let Some(index) = found {
            // Build it if not built yet, or if in dev mode, build it always.
            if let Some(component_type) = self.component_registry.get_mut(index) {
                if !component_type.built() {
                    component_type.build()?;
                } else if let Env::Dev = self.env {
                    component_type.rebuild()?;
                }
            }

            return Ok(self.component_registry.get(index));
        }

        Ok(None)
    }
}
