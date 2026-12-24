use crate::tree_builder::block::{Block, Prop};
use crate::tree_builder::tree::TreeItem;

#[derive(Debug, Clone)]
pub(crate) enum PhantomKind {
    BlockHolder { tree: Vec<TreeItem> },
    Component {
        original: Block,
        tree: Vec<TreeItem>,
        transmuted: bool,
        recursive: bool,
    },
    SlotReplaced {
        name: String, // Function to be replaced
        tree: Vec<TreeItem>,
    },
    YieldReplaced {
        target: String, // Function to be replaced
        tree: Vec<TreeItem>,
    },
    None,
}

impl PhantomKind {
    pub(crate) fn component(
        original: Block,
        tree: Vec<TreeItem>,
        transmuted: bool,
        recursive: bool,
    ) -> Self {
        Self::Component {
            original,
            tree,
            transmuted,
            recursive,
        }
    }

    pub(crate) fn block_holder(tree: Vec<TreeItem>) -> Self {
        Self::BlockHolder { tree }
    }

    pub(crate) fn slot_replaced(name: String, tree: Vec<TreeItem>) -> Self {
        Self::SlotReplaced { name, tree }
    }

    pub(crate) fn yield_replaced(target: String, tree: Vec<TreeItem>) -> Self {
        Self::YieldReplaced { target, tree }
    }

    pub(crate) fn tree(&self) -> Option<&Vec<TreeItem>> {
        match self {
            Self::BlockHolder { tree } => Some(tree),
            Self::SlotReplaced { tree, .. } => Some(tree),
            Self::YieldReplaced { tree, .. } => Some(tree),
            Self::Component { tree, .. } => Some(tree),
            Self::None => None,
        }
    }

    pub(crate) fn tree_mut(&mut self) -> Option<&mut Vec<TreeItem>> {
        match self {
            Self::BlockHolder { tree } => Some(tree),
            Self::SlotReplaced { tree, .. } => Some(tree),
            Self::YieldReplaced { tree, .. } => Some(tree),
            Self::Component { tree, .. } => Some(tree),
            Self::None => None,
        }
    }

    pub(crate) fn component_props(&self) -> Option<&Vec<Prop>> {
        match self {
            PhantomKind::Component { original, .. } => Some(original.props()),
            _ => None
        }
    }
}
