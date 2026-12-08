use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::transformer::Transformer;
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use std::path::PathBuf;

pub mod tokenizer;
pub mod tree_builder;

// todo: implement Action struct (for things like event handlers)
// todo: implement Expression struct (for directives like [if: $expr]

pub(crate) fn run(source: PathBuf) -> Vec<TreeItem> {
    let component_registry: Vec<(String, String)> =
        vec![("Counter".to_owned(), "test-stubs/counter.app".to_owned())];

    let mut tokenizer = Tokenizer::new(source);
    let tree = TreeBuilder::new(component_registry.clone()).build(tokenizer.tokenize());
    Transformer::new().transform(tree, &component_registry)
}
