mod component;
mod config;
mod directive;
mod error;
mod event_listener;
mod expression;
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
use clap::{Parser, ValueEnum};
use serde::Deserialize;
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::sync::Mutex;
use crate::expression::Carrier;

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[arg(short, long, help = "Default: dev")]
    env: Option<Env>,

    #[arg(short, long, help = "Default: en")]
    lang: Option<String>,

    #[arg(short, long, default_value = "view.config.json")]
    config: PathBuf,

    #[arg(long, help = "Default: 0.0.0.0")]
    host: Option<String>,

    #[arg(short, long, help = "Default: 3131")]
    port: Option<u16>,

    #[arg(short, long, help = "Source root for your template files.")]
    source_root: Option<PathBuf>,

    #[arg(short, long, help = "Data to be passed into your templates.")]
    data: Option<String>,
}

#[derive(Deserialize, Debug)]
struct ConfigSchema {
    env: Option<Env>,
    lang: Option<String>,
    source_root: Option<PathBuf>,
    dist_path: PathBuf,
    host: Option<String>,
    port: Option<u16>,
    components: Vec<ComponentDefinition>,
}

#[derive(Deserialize, Debug)]
struct ComponentDefinition {
    tag: String,
    path: PathBuf,
}

#[derive(Debug, Clone, ValueEnum, Deserialize)]
enum Env {
    Dev,
    Prod,
}

#[derive(Deserialize, Debug)]
struct RenderPayload {
    view: String,
    data: Value,
}

type Response = Result<Html<String>, ErrorType>;

#[tokio::main]
async fn main() -> Result<(), ErrorType> {
    // todo support different run modes. one as a server, one as a command
    let cli_args = Args::parse();
    let user_config: ConfigSchema =
        serde_json::from_str(read_to_string(&cli_args.config).unwrap().as_str()).unwrap();
    let source_root = if let Some(source_root) = cli_args.source_root {
        source_root
    } else if let Some(source_root) = user_config.source_root {
        source_root
    } else {
        return Err(ErrorType::generic(format!(
            "You must pass --source-root argument or define it in {}",
            cli_args.config.display()
        )));
    };
    let mut config = Config::new(
        cli_args.env.unwrap_or(user_config.env.unwrap_or(Env::Dev)),
        cli_args
            .lang
            .unwrap_or(user_config.lang.unwrap_or("en".to_owned())),
        source_root,
    );
    config.register_internal_components();
    for component in user_config.components {
        config.register_component(component.tag, component.path);
    }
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
            let state = Carrier::Owned(payload.data);
            let tree = run(config.root().join(payload.view), &mut config, &state)?;
            let html = Generator::new().render(tree, &state, &mut config)?;
            Ok(Html(html))
        }),
    );

    let addr = format!(
        "{}:{}",
        cli_args
            .host
            .unwrap_or(user_config.host.unwrap_or("0.0.0.0".to_owned())),
        cli_args.port.unwrap_or(user_config.port.unwrap_or(3131))
    );
    let listener = TcpListener::bind(&addr).await.unwrap();
    println!("Starting server at http://{addr}...");
    axum::serve(listener, app).await.unwrap();
    Ok(())
}
