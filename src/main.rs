mod generator;
mod helper;
mod parser;

use crate::generator::Generator;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::{TreeBuilder, TreeBuilderResult, TreeItem};
use serde_json::Value;
use std::collections::HashMap;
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
    let mut tokenizer = Tokenizer::new(source);
    let mut result = TreeBuilder::new().build(tokenizer.tokenize());

    loop {
        match result {
            TreeBuilderResult::Done(tree) => return tree,
            TreeBuilderResult::Extends { layout, sections } => {
                let tokens =
                    Tokenizer::new(PathBuf::from(format!("test-stubs/{layout}"))).tokenize();
                result = TreeBuilder::new().build(tokens);

                crate::dd!(result);
                
            }
        }
    }

    // todo find any extends
}
