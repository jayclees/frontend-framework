mod component;
mod config;
mod directive;
mod function;
mod generator;
mod helper;
mod run;
mod tokenizer;
mod tree_builder;
#[cfg(test)]
mod test;

use crate::config::Config;
use crate::generator::Generator;
use crate::run::run;
use serde_json::Value;
use std::assert_matches;
use std::fs::read_to_string;
use std::path::PathBuf;

fn main() {
    let mut config = Config::new();
    config.register_component("App", PathBuf::from("test-stubs/app.app"));
    config.register_component("Post", PathBuf::from("test-stubs/post.app"));
    let tree = run(PathBuf::from("test-stubs/use-post-component.app"), &config);

    let state: Value = serde_json::from_str(
        read_to_string("test-stubs/test-data.json")
            .unwrap()
            .as_ref(),
    )
    .unwrap();
    assert_matches!(state, Value::Object(_), "Data must be of type object.");

    Generator::new(&config).generate(PathBuf::from("dist/index.html"), tree, &state);
}
