mod component;
mod directive;
mod function;
mod generator;
mod helper;
mod parser;
mod run;
pub mod tokenizer;
mod tree_builder;

use crate::generator::Generator;
use crate::run::run;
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
    Generator::generate(PathBuf::from("dist/index.html"), tree, &state);
}
