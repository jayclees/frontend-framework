mod component;
mod config;
mod directive;
mod function;
mod generator;
mod helper;
mod run;
mod test;
mod tokenizer;
mod tree_builder;

use crate::config::Config;
use crate::generator::Generator;
use crate::run::run;
use axum::extract::Query;
use axum::response::Html;
use axum::{Router, routing::get};
use clap::Parser;
use serde_json::Value;
use std::assert_matches;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let root = args.source_root;
    let config = Config::new(PathBuf::from(root));
    // todo parse wf.config.json file to register components etc.
    let config = Arc::new(config);

    let app = Router::new().route(
        "/",
        get(|Query(params): Query<HashMap<String, String>>| async move {
            let view = params.get("view").unwrap();

            // todo if error occurs at any path along the process, send error information to client
            let tree = run(
                {
                    let mut path = config.root().clone();
                    path.push(view);
                    path
                },
                &config,
            );
            let state: Value = serde_json::from_str("{}").unwrap();
            assert_matches!(state, Value::Object(_), "Data must be of type object.");
            Html(Generator::new(&config).render(tree, &state))
        }),
    );

    let addr = "0.0.0.0:3333";
    let listener = TcpListener::bind(addr).await.unwrap();
    println!("Starting server at http://{addr}...");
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
