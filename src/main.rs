mod generator;
mod helper;
mod parser;

use crate::generator::Generator;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::transformer::Transformer;
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;

fn main() {
    let tree = run(PathBuf::from("test-stubs/basic.app"));

    // todo ensure state is an object
    let state: Value = serde_json::from_str(
        read_to_string("test-stubs/test-data.json")
            .unwrap()
            .as_ref(),
    )
    .unwrap();
    let mut generator = Generator::new(PathBuf::from("dist/target.html"));
    generator.generate(tree, &state);
}

fn run(source: PathBuf) -> Vec<TreeItem> {
    let component_registry: Vec<(String, String)> = vec![
        ("Counter".to_owned(), "test-stubs/counter.app".to_owned())
    ];

    let mut tokenizer = Tokenizer::new(source);
    let tree = TreeBuilder::new(component_registry.clone()).build(tokenizer.tokenize());
    Transformer::new(tree).transform(&component_registry)
}
