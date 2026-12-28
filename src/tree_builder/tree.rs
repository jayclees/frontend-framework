use crate::function::Function;
use crate::tree_builder::block::Block;

#[derive(Debug, Clone)]
pub(crate) enum TreeItem<'cfg> {
    Block(Block<'cfg>),
    Function(Function),
}

impl<'cfg> TreeItem<'cfg> {
    pub(crate) fn block_mut(&mut self) -> &mut Block<'cfg> {
        match self {
            TreeItem::Block(block) => block,
            _ => unreachable!(),
        }
    }
    pub(crate) fn block_take(self) -> Block<'cfg> {
        match self {
            TreeItem::Block(block) => block,
            _ => unreachable!(),
        }
    }
}

pub(crate) struct Tree<'cfg> {
    tree: Vec<TreeItem<'cfg>>,
}

impl<'cfg> Tree<'cfg> {
    pub fn new(vec: Vec<TreeItem<'cfg>>) -> Self {
        Self { tree: vec }
    }

    pub fn take(&mut self) -> Vec<TreeItem<'cfg>> {
        std::mem::take(&mut self.tree)
    }
}

#[derive(Debug)]
pub(crate) struct Transformed<'cfg> {
    tree: Vec<TreeItem<'cfg>>,
}

impl<'cfg> Transformed<'cfg> {
    pub fn new(vec: Vec<TreeItem<'cfg>>) -> Self {
        Self { tree: vec }
    }

    pub fn inner(&self) -> &Vec<TreeItem<'cfg>> {
        &self.tree
    }

    pub fn take(&mut self) -> Vec<TreeItem<'cfg>> {
        std::mem::take(&mut self.tree)
    }
}
