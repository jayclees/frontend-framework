use crate::error::ErrorType;
use crate::expression::Carrier;
use crate::function::Function;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::block::{Attr, Block, ControlFlowResult};
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::tree::TreeItem;
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug)]
pub struct ComponentType {
    source: Option<PathBuf>,
    source_static: Option<&'static str>,
    id: String,
    tree: Vec<TreeItem>,
    default_attributes: Vec<Attr>,
    prop_definitions: Vec<String>,
    built: bool,
}

impl ComponentType {
    pub(crate) fn internal(id: String, source: &'static str) -> ComponentType {
        ComponentType {
            source: None,
            source_static: Some(source),
            id,
            tree: vec![],
            default_attributes: vec![],
            prop_definitions: vec![],
            built: false,
        }
    }

    pub(crate) fn new(id: String, source: PathBuf) -> ComponentType {
        ComponentType {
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

    pub(crate) fn instance<'state>(
        &self,
        block: &Block,
        state: &'state Carrier,
    ) -> Result<Component<'state>, ErrorType> {
        // dbg!(&self, block, state);
        let mut data = HashMap::new();
        let mut data2 = vec![];

        for prop_definition in &self.prop_definitions {
            for prop in block.props() {
                if prop.handle().replace(">", "").to_lowercase() == prop_definition.to_lowercase() {
                    data.insert(prop_definition.to_owned(), prop.evaluate(&vec![state])?);
                    let result = prop.evaluate(&vec![state])?;
                    data2.push(result);
                }
            }
        }
        Ok(Component {
            id: self.id.to_owned(),
            data,
            data2,
        })
    }
}

#[derive(Debug, Clone)]
pub struct Component<'state> {
    id: String,
    data: HashMap<String, Carrier<'state>>,
    data2: Vec<Carrier<'state>>,
}

impl<'state> Component<'state> {
    pub(crate) fn id(&self) -> &String {
        &self.id
    }

    pub(crate) fn should_render(&self, block: &Block) -> Result<bool, ErrorType> {
        let vec: Vec<&Carrier> = self.data2.iter().collect();
        let result = match block.evaluate_if_directive(&vec)? {
            ControlFlowResult::NoControl => Ok(true),
            ControlFlowResult::If(bool) => Ok(bool),
            ControlFlowResult::Elseif(bool) => Ok(bool),
            ControlFlowResult::Else => Ok(true),
        };
        // dbg!(&result, block);
        result
    }
}
