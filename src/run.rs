use crate::config::Config;
use crate::error::ErrorType;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use serde_json::Value;
use std::path::PathBuf;
use tokio::sync::MutexGuard;

pub(crate) fn run<'cfg, 'runner>(
    source: PathBuf,
    config: &'runner mut Config<'cfg>,
    states: &Vec<&Value>,
) -> Result<Transformed<'cfg>, ErrorType> {
    let mut tokenizer = Tokenizer::new(source);

    let tokens = tokenizer.tokenize()?;
    let tree = TreeBuilder::new().build(tokens)?;
    Transformer::new(config).transform(tree, states.clone())
}
