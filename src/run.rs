use crate::config::Config;
use crate::error::ErrorType;
use crate::expression::Carrier;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use std::path::PathBuf;

pub(crate) fn run<'runner>(
    source: PathBuf,
    config: &mut Config,
    state: &'runner Carrier<'runner>,
) -> Result<Transformed, ErrorType> {
    let mut tokenizer = Tokenizer::new(source);

    let tokens = tokenizer.tokenize()?;
    let tree = TreeBuilder::new().build(tokens)?;
    Transformer::new(config).transform(tree, state)
}
