mod component;
mod config;
mod directive;
mod error;
mod function;
mod generator;
mod helper;
mod run;
#[cfg(test)]
mod test;
mod tokenizer;
mod tree_builder;

use crate::config::Config;
use crate::generator::Generator;
use crate::run::run;
use axum::response::Html;
use axum::routing::post;
use axum::{Json, Router};
use clap::Parser;
use serde::Deserialize;
use serde_json::Value;
use std::assert_matches;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;

#[derive(Deserialize, Debug)]
struct RenderPayload {
    view: String,
    data: Value,
}

#[tokio::main]
async fn main() {
    let args = Args::parse();
    let root = args.source_root;
    let config = Config::new(PathBuf::from(root));
    // todo parse view.config.json file to register components etc.
    let config = Arc::new(config);

    let app = Router::new().route(
        "/",
        post(|Json(payload): Json<RenderPayload>| async move {
            // todo if error occurs at any path along the process, send error information to client
            let result = run(
                {
                    let mut path = config.root().clone();
                    path.push(payload.view);
                    path
                },
                &config,
            );
            assert_matches!(
                &payload.data,
                Value::Object(_),
                "Data must be of type object."
            );
            let response: Result<Html<String>, String> = match result {
                Ok(tree) => Ok(Html(Generator::new(&config).render(tree, &payload.data))),
                Err(err) => Err("whoops".to_owned()),
            };
            response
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
