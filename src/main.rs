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
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;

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
    // todo create internal state that updates over time which handles the js framework generation

    let app = Router::new().route(
        "/",
        post(|Json(payload): Json<RenderPayload>| async move {
            if !matches!(&payload.data, Value::Object(_)) {
                let response: Result<Html<String>, Json<Value>> = Err(Json(json!({
                    "status": StatusCode::UNPROCESSABLE_ENTITY.as_u16(),
                    "message": "Invalid".to_owned()
                })));
                return response;
            }

            let mut config = config.lock().await;
            let result = run(config.root().join(payload.view), &mut config);
            let response: Result<Html<String>, Json<Value>> = match result {
                Ok(tree) => {
                    let html = Generator::new().render(tree, &payload.data, &mut config);
                    match html {
                        Ok(html) => Ok(Html(html)),
                        Err(err) => Err(Json(json!({
                            "status": StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                            "message": err.msg()
                        }))),
                    }
                }
                Err(err) => Err(Json(json!({
                    "status": StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
                    "message": err.msg()
                }))),
            };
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
