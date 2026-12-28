use crate::config::Config;
use crate::error::ErrorType;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use serde_json::Value;
use std::path::PathBuf;

pub(crate) fn run(
    source: PathBuf,
    config: &mut Config,
    states: &Vec<&Value>,
) -> Result<Transformed, ErrorType> {
    let mut tokenizer = Tokenizer::new(source);

    let tokens = tokenizer.tokenize()?;
    let tree = TreeBuilder::new().build(tokens)?;
    Transformer::new(config).transform(tree, states.clone())
}
