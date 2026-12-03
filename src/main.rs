mod generator;
mod helper;
mod parser;

use crate::generator::Generator;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::TreeBuilder;
use crate::parser::tree_builder::block::Block;
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;

fn main() {
    let mut tree = run(PathBuf::from("test-stubs/basic.app"));

    // todo ensure state is an object
    let state: Value = serde_json::from_str(
        read_to_string("test-stubs/test-data.json")
            .unwrap()
            .as_ref(),
    )
    .unwrap();
    let mut generator = Generator::new(PathBuf::from("dist/target.html"));
    generator.generate(&mut tree, &state);
}

fn run(source: PathBuf) -> Vec<Block> {
    let mut tokenizer = Tokenizer::new(source);
    TreeBuilder::new().build(tokenizer.tokenize())
}
