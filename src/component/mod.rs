use crate::error::ErrorType;
use crate::function::Function;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::block::Attr;
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::tree::TreeItem;
use std::path::PathBuf;

#[derive(Debug)]
pub struct ComponentType<'cfg, 'state> {
    source: Option<PathBuf>,
    source_static: Option<&'static str>,
    id: String,
    tree: Vec<TreeItem<'cfg, 'state>>,
    default_attributes: Vec<Attr>,
    prop_definitions: Vec<String>,
    built: bool,
}

impl<'cfg, 'state> ComponentType<'cfg, 'state> {
    pub(crate) fn internal(id: String, source: &'static str) -> Self {
        Self {
            source: None,
            source_static: Some(source),
            id,
            tree: vec![],
            default_attributes: vec![],
            prop_definitions: vec![],
            built: false,
        }
    }

    pub(crate) fn new(id: String, source: PathBuf) -> Self {
        Self {
            source: Some(source),
            source_static: None,
            id,
            tree: vec![],
            default_attributes: vec![],
            prop_definitions: vec![],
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
        let tree = TreeBuilder::for_component().build(tokens)?.take();
        for item in tree {
            if let TreeItem::Function(Function::Props(mut props)) = item {
                self.prop_definitions.append(&mut props)
            } else {
                self.tree.push(item);
            }
        }
        self.built = true;
        Ok(())
    }

    pub fn rebuild(&mut self) -> Result<(), ErrorType> {
        self.default_attributes = vec![];
        self.prop_definitions = vec![];
        self.tree = vec![];
        self.built = false;
        self.build()
    }

    pub fn id(&self) -> &String {
        &self.id
    }

    pub fn tag(&self) -> Option<&str> {
        if self
            .tree
            .iter()
            .filter(|i| matches!(i, TreeItem::Block(_)))
            .count()
            == 1
        {
            for item in &self.tree {
                if let TreeItem::Block(block) = item {
                    return Some(block.tag());
                }
            }
        }
        None
    }

    pub fn default_attributes(&self) -> &Vec<Attr> {
        &self.default_attributes
    }

    pub fn prop_definitions(&self) -> &Vec<String> {
        &self.prop_definitions
    }

    pub fn tree(&self) -> Vec<TreeItem> {
        self.tree.clone()
    }
}
