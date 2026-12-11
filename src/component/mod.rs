use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::block::{Attr, TreeItem};
use std::fmt::Debug;
use std::path::PathBuf;
use crate::error::ErrorType;

#[derive(Debug)]
pub struct ComponentType {
    id: String,
    tree: Vec<TreeItem>,
    default_attributes: Vec<Attr>,
}

impl ComponentType {
    pub(crate) fn new(id: String, source: PathBuf) -> Result<ComponentType, ErrorType> {
        let tokens = Tokenizer::new(source).tokenize()?;
        let tree = TreeBuilder::new().build(tokens)?.take();
        Ok(ComponentType {
            id,
            tree,
            default_attributes: vec![],
        })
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

    pub fn tree(&self) -> Vec<TreeItem> {
        self.tree.clone()
    }
}
