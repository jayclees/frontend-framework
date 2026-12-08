use std::path::PathBuf;
use crate::parser::tokenizer::Tokenizer;
use crate::tree_builder::{TreeBuilder, TreeItem};
use crate::tree_builder::transformer::Transformer;

pub(crate) fn run(source: PathBuf) -> Vec<TreeItem> {
    let component_registry: Vec<(String, String)> =
        vec![("Counter".to_owned(), "test-stubs/counter.app".to_owned())];

    let mut tokenizer = Tokenizer::new(source);
    let tree = TreeBuilder::new(component_registry.clone()).build(tokenizer.tokenize());
    Transformer::new().transform(tree, &component_registry)
}
