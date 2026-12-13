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
use axum::http::StatusCode;
use axum::response::Html;
use axum::routing::post;
use axum::{Json, Router};
use clap::Parser;
use serde::Deserialize;
use serde_json::Value;
use std::assert_matches;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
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
    let mut config = Config::new(PathBuf::from(root));
    // config.register_component_internal("RouterLink", "a { @text(\"link\") }}");
    // todo parse view.config.json file to register components etc.
    let config = Arc::new(Mutex::new(config));

    let app = Router::new().route(
        "/",
        post(|Json(payload): Json<RenderPayload>| async move {
            assert_matches!(
                &payload.data,
                Value::Object(_),
                "Data must be of type object."
            );

            let mut lock = config.lock();
            let config = lock.as_mut().unwrap();
            let result = run(config.root().join(payload.view), config);
            let response: Result<Html<String>, (StatusCode, String)> = match result {
                Ok(tree) => {
                    let html = Generator::new().render(tree, &payload.data, config);
                    match html {
                        Ok(html) => Ok(Html(html)),
                        Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.msg())),
                    }
                }
                Err(err) => Err((StatusCode::INTERNAL_SERVER_ERROR, err.msg())),
            };
            dbg!(&response);
            response
        }),
    );

    let addr = format!("{}:{}", args.host, args.port);
    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Starting server at http://{addr}...");
    axum::serve(listener, app).await.unwrap();
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, default_value = "0.0.0.0")]
    host: String,

    #[arg(short, long, default_value = "3131")]
    port: u16,

    #[arg(short, long)]
    source_root: String,

    #[arg(short, long)]
    data: Option<String>,
}
