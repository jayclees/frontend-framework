mod component;
mod directive;
mod function;
mod generator;
mod helper;
mod parser;
mod tree_builder;
mod run;

use crate::generator::Generator;
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;
use crate::run::run;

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
