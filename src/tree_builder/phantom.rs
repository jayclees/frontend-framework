use crate::function::{Slot, Yield};
use crate::tree_builder::block::Block;

#[derive(Debug, Clone)]
struct PhantomBlock {
    purpose: Purpose,
}

#[derive(Debug, Clone)]
enum Purpose {
    SlotReplace(Slot),
    YieldReplace(Yield),
    BlockHolder(Vec<Block>),
}
