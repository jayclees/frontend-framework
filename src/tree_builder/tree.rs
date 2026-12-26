use crate::function::Function;
use crate::tree_builder::block::Block;
use crate::tree_builder::phantom::Phantom;

#[derive(Debug, Clone)]
pub(crate) enum TreeItem {
    Block(Block),
    Function(Function),
    Phantom(Phantom),
}

impl TreeItem {
    pub(crate) fn block_mut(&mut self) -> &mut Block {
        match self {
            TreeItem::Block(block) => block,
            _ => unreachable!(),
        }
    }
}

pub(crate) struct Tree {
    tree: Vec<TreeItem>,
}

impl Tree {
    pub fn new(vec: Vec<TreeItem>) -> Self {
        Self { tree: vec }
    }

    pub fn take(&mut self) -> Vec<TreeItem> {
        std::mem::take(&mut self.tree)
    }
}

#[derive(Debug)]
pub(crate) struct Transformed {
    tree: Vec<TreeItem>,
}

impl Transformed {
    pub fn new(vec: Vec<TreeItem>) -> Self {
        Self { tree: vec }
    }

    pub fn inner(&self) -> &Vec<TreeItem> {
        &self.tree
    }

    pub fn take(&mut self) -> Vec<TreeItem> {
        std::mem::take(&mut self.tree)
    }
}
