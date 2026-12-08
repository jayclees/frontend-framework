mod component;
mod directive;
mod function;
mod generator;
mod helper;
mod run;
mod tokenizer;
mod tree_builder;

use crate::generator::Generator;
use crate::parser::run;
use axum::response::Html;
use axum::{Router, routing::get};
use clap::Parser;
use serde_json::Value;
use std::path::PathBuf;

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let app = Router::new().route(
        "/",
        get(|| async move {
            let tree = run(PathBuf::from(args.root.clone()).join("basic.app"));
            let state: Value = serde_json::from_str(match args.data.as_ref() {
                Some(string) => string.as_str(),
                None => "{}",
            })
            .unwrap();
            if !matches!(state, Value::Object(_)) {
                panic!("Data must be of type object.");
            }
            Html(Generator::render(tree, &state))
        }),
    );

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3333").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long)]
    root: String,

    #[arg(short, long)]
    data: Option<String>,
}
