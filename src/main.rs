mod component;
mod config;
mod directive;
mod function;
mod generator;
mod helper;
mod run;
mod tokenizer;
mod tree_builder;
mod test;

use crate::config::Config;
use crate::generator::Generator;
use crate::run::run;
use axum::response::Html;
use axum::{Router, routing::get};
use clap::Parser;
use serde_json::Value;
use std::assert_matches;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::sync::Arc;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let root = args.source_root;
    let mut config = Config::new(PathBuf::from(root));
    config.register_component("App", PathBuf::from("test-stubs/app.app"));
    config.register_component("Post", PathBuf::from("test-stubs/post.app"));
    let config = Arc::new(config);

    let app = Router::new().route(
        "/",
        get(|| async move {
            let tree = run(PathBuf::from("test-stubs/use-post-component.app"), &config);

            let state: Value = serde_json::from_str(
                read_to_string("test-stubs/test-data.json")
                    .unwrap()
                    .as_ref(),
            )
            .unwrap();
            assert_matches!(state, Value::Object(_), "Data must be of type object.");
            Html(Generator::new(&config).render(tree, &state))
        }),
    );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3333").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    source_root: String,

    #[arg(short, long)]
    data: Option<String>,
}
