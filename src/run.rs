use crate::config::Config;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use std::path::PathBuf;
use crate::error::ErrorType;

pub(crate) fn run(source: PathBuf, config: &Config) -> Result<Transformed, ErrorType> {
    let mut tokenizer = Tokenizer::new(source);

    let tokens = tokenizer.tokenize()?;
    let tree = TreeBuilder::new().build(tokens)?;
    Transformer::new().transform(tree, config)
}
