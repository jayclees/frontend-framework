use crate::tokenizer::Tokenizer;
use crate::tree_builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use crate::tree_builder::tree::Transformed;
use std::path::PathBuf;

pub(crate) fn run(source: PathBuf) -> Transformed {
    let component_registry: Vec<(String, String)> =
        vec![("Counter".to_owned(), "test-stubs/counter.app".to_owned())];
    let mut tokenizer = Tokenizer::new(source);

    Transformer::new().transform(
        TreeBuilder::new().build(tokenizer.tokenize()),
        &component_registry,
    )
}
