use crate::error::ErrorType;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::block::{Attr, Prop, TreeItem};
use std::fmt::Debug;
use std::path::PathBuf;
use crate::function::Function;

#[derive(Debug, Clone)]
pub struct ComponentType {
    source: Option<PathBuf>,
    source_static: Option<&'static str>,
    id: String,
    tree: Vec<TreeItem>,
    default_attributes: Vec<Attr>,
    defined_props: Vec<String>,
    built: bool,
}

impl ComponentType {
    pub(crate) fn internal(id: String, source: &'static str) -> ComponentType{
        ComponentType {
            source: None,
            source_static: Some(source),
            id,
            tree: vec![],
            default_attributes: vec![],
            defined_props: vec![],
            built: false,
        }
    }

    pub(crate) fn new(id: String, source: PathBuf) -> ComponentType{
        ComponentType {
            source: Some(source),
            source_static: None,
            id,
            tree: vec![],
            default_attributes: vec![],
            defined_props: vec![],
            built: false,
        }
    }

    pub fn built(&self) -> bool {
        self.built
    }

    pub fn build(&mut self) -> Result<(), ErrorType> {
        let tokens = if let Some(source) = &self.source {
            Tokenizer::new(source.clone()).tokenize()?
        } else if let Some(source_static) = self.source_static {
            Tokenizer::from_static(source_static).tokenize()?
        } else {
            unreachable!();
        };
        let tree = TreeBuilder::for_component().build(tokens)?.take_tree();
        for item in tree {
            if let TreeItem::Function(Function::Props(mut props_func)) = item {
                self.defined_props.append(&mut props_func.take_props())
            } else {
                self.tree.push(item);
            }
        }
        // self.tree.append(&mut tree);
        self.built = true;
        Ok(())
    }

    pub fn id(&self) -> &str {
        self.id.as_str()
    }

    pub fn tag(&self) -> &str {
        for item in &self.tree {
            if let TreeItem::Block(block) = item {
                return block.tag();
            }
        }
        "div"
    }

    pub fn default_attributes(&self) -> &Vec<Attr> {
        &self.default_attributes
    }

    pub fn defined_props(&self) -> &Vec<String> {
        &self.defined_props
    }

    pub fn tree(&self) -> Vec<TreeItem> {
        self.tree.clone()
    }
}
