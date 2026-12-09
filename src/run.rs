use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use std::path::PathBuf;

pub(crate) fn run(source: PathBuf) -> Transformed {
    let mut tokenizer = Tokenizer::new(source);

    Transformer::new().transform(TreeBuilder::new().build(tokenizer.tokenize()))
}
