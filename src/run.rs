use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use std::path::PathBuf;
use crate::config::Config;

pub(crate) fn run(source: PathBuf, config: &Config) -> Transformed {
    let mut tokenizer = Tokenizer::new(source);

    Transformer::new().transform(TreeBuilder::new().build(tokenizer.tokenize()), config)
}
