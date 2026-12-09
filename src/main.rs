mod config;
mod component;
mod directive;
mod function;
mod generator;
mod helper;
mod run;
mod tokenizer;
mod tree_builder;

use crate::generator::Generator;
use crate::run::run;
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;
use crate::config::Config;

fn main() {
    let mut config = Config::new();
    config.register_component("Post", PathBuf::from("test-stubs/post.app"));
    let tree = run(PathBuf::from("test-stubs/root.app"), &config);

    // todo ensure state is an object
    let state: Value = serde_json::from_str(
        read_to_string("test-stubs/test-data.json")
            .unwrap()
            .as_ref(),
    )
    .unwrap();
    Generator::new(&config).generate(PathBuf::from("dist/index.html"), tree, &state);
}
