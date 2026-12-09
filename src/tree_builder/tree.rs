use crate::tree_builder::TreeItem;

pub(crate) struct Tree {
    tree: Vec<TreeItem>,
}

impl Tree {
    pub fn new(vec: Vec<TreeItem>) -> Self {
        Self { tree: vec }
    }

    pub fn inner(&self) -> &Vec<TreeItem> {
        &self.tree
    }

    pub fn inner_mut(&mut self) -> &mut Vec<TreeItem> {
        &mut self.tree
    }

    pub fn take(&mut self) -> Vec<TreeItem> {
        std::mem::take(&mut self.tree)
    }
}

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
