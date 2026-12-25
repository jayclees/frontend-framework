use crate::directive::for_directive::ForDirective;
use crate::error::ErrorType;
use crate::tree_builder::block::{Block, Prop};
use crate::tree_builder::tree::TreeItem;
use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) enum PhantomKind {
    BlockHolder {
        tree: Vec<TreeItem>,
    },
    Component {
        id: String,
        caller: Block,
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
    ForLoop {
        caller: Block,
        directive: ForDirective,
    },
    ControlGroup {
        tree: Vec<TreeItem>,
    },
}

impl PhantomKind {
    pub(crate) fn component(
        id: String,
        caller: Block,
        tree: Vec<TreeItem>,
        transmuted: bool,
        recursive: bool,
    ) -> Self {
        Self::Component {
            id,
            caller,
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

    pub(crate) fn for_loop<F>(&self, states: Vec<&Value>, callback: F) -> Result<(), ErrorType>
    where
        F: Fn(usize, Value) -> Result<(), ErrorType>,
    {
        match self {
            PhantomKind::ForLoop { directive, .. } => {
                directive.evaluate(&states)?.use_value(|value| match value {
                    Value::Array(items) => {
                        for (i, item) in items.iter().enumerate() {
                            callback(i, directive.item(i, item))?;
                        }

                        Ok(())
                    }
                    _ => Err(ErrorType::expression(format!(
                        "Expected array, found \"{value}\"."
                    ))),
                })
            }
            _ => unreachable!(),
        }
    }

    //noinspection DuplicatedCode
    pub(crate) fn tree(&self) -> Option<&Vec<TreeItem>> {
        match self {
            Self::BlockHolder { tree } => Some(tree),
            Self::SlotReplaced { tree, .. } => Some(tree),
            Self::YieldReplaced { tree, .. } => Some(tree),
            Self::Component { tree, .. } => Some(tree),
            Self::ForLoop { .. } => None,
            Self::ControlGroup { tree, .. } => Some(tree),
        }
    }

    //noinspection DuplicatedCode
    pub(crate) fn tree_mut(&mut self) -> Option<&mut Vec<TreeItem>> {
        match self {
            Self::BlockHolder { tree } => Some(tree),
            Self::SlotReplaced { tree, .. } => Some(tree),
            Self::YieldReplaced { tree, .. } => Some(tree),
            Self::Component { tree, .. } => Some(tree),
            Self::ForLoop { .. } => None,
            Self::ControlGroup { tree, .. } => Some(tree),
        }
    }

    pub(crate) fn component_props(&self) -> Option<&Vec<Prop>> {
        match self {
            PhantomKind::Component {
                caller: original, ..
            } => Some(original.props()),
            _ => None,
        }
    }
}
