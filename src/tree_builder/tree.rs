use crate::function::Function;
use crate::tree_builder::block::Block;

#[derive(Debug, Clone)]
pub(crate) enum TreeItem<'cfg, 'state> {
    Block(Block<'cfg, 'state>),
    Function(Function),
}

impl<'cfg, 'state> TreeItem<'cfg, 'state> {
    pub(crate) fn block_mut(&mut self) -> &mut Block<'cfg, 'state> {
        match self {
            TreeItem::Block(block) => block,
            _ => unreachable!(),
        }
    }
    pub(crate) fn block_take(self) -> Block<'cfg, 'state> {
        match self {
            TreeItem::Block(block) => block,
            _ => unreachable!(),
        }
    }
}

pub(crate) struct Tree<'cfg, 'state> {
    tree: Vec<TreeItem<'cfg, 'state>>,
}

impl<'cfg, 'state> Tree<'cfg, 'state> {
    pub fn new(vec: Vec<TreeItem<'cfg, 'state>>) -> Self {
        Self { tree: vec }
    }

    pub fn take(&mut self) -> Vec<TreeItem<'cfg, 'state>> {
        std::mem::take(&mut self.tree)
    }
}

#[derive(Debug)]
pub(crate) struct Transformed<'cfg, 'state> {
    tree: Vec<TreeItem<'cfg, 'state>>,
}

impl<'cfg, 'state> Transformed<'cfg, 'state> {
    pub fn new(vec: Vec<TreeItem<'cfg, 'state>>) -> Self {
        Self { tree: vec }
    }

    pub fn inner(&self) -> &Vec<TreeItem<'cfg, 'state>> {
        &self.tree
    }

    pub fn take(&mut self) -> Vec<TreeItem<'cfg, 'state>> {
        std::mem::take(&mut self.tree)
    }
}
