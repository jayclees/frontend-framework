mod component;
mod config;
mod directive;
mod error;
mod event_listener;
mod function;
mod generator;
mod helper;
mod javascript;
mod run;
#[cfg(test)]
mod test;
mod tokenizer;
mod tree_builder;

use crate::config::Config;
use crate::error::ErrorType;
use crate::generator::Generator;
use crate::run::run;
use axum::response::Html;
use axum::routing::post;
use axum::{Json, Router};
use clap::Parser;
use serde::Deserialize;
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;

#[derive(Deserialize, Debug)]
struct RenderPayload {
    view: String,
    data: Value,
}

type Response = Result<Html<String>, ErrorType>;

#[derive(Deserialize, Debug)]
struct ConfigSchema {
    source_root: PathBuf,
    dist_path: PathBuf,
    components: Vec<ComponentDefinition>,
}

#[derive(Deserialize, Debug)]
struct ComponentDefinition {
    tag: String,
    path: PathBuf,
}

#[tokio::main]
async fn main() {
    // todo support different run modes. one as a server, one as a command
    let args = Args::parse();
    let root = args.source_root;
    let user_config: ConfigSchema =
        serde_json::from_str(read_to_string(args.config).unwrap().as_str()).unwrap();
    let mut config = Config::new(PathBuf::from(root));
    config.register_internal_components();
    for component in user_config.components {
        config.register_component(component.tag, component.path);
    }
    // config.register_component_internal("RouterLink", "a [click: go_to(link)] { @text(\"link\") }}");
    let config = Arc::new(Mutex::new(config));
    // todo create internal state that updates over time which handles the js framework generation

    let app = Router::new().route(
        "/",
        post(|Json(payload): Json<RenderPayload>| async move {
            if !matches!(&payload.data, Value::Object(_)) {
                let response: Response =
                    Err(ErrorType::generic("Payload must be an object.".to_owned()));
                return response;
            }

            let mut config = config.lock().await;
            let tree = run(config.root().join(payload.view), &mut config)?;
            let html = Generator::new().render(tree, &payload.data, &mut config)?;
            Ok(Html(html))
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
    #[arg(short, long, default_value = "view.config.json")]
    config: PathBuf,

    #[arg(short, long, default_value = "0.0.0.0")]
    host: String,

    #[arg(short, long, default_value = "3131")]
    port: u16,

    #[arg(short, long)]
    source_root: String,

    #[arg(short, long)]
    data: Option<String>,
}
