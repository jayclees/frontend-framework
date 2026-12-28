mod directive;
mod expression;
mod function;
mod generator;
mod javascript;
mod method;
mod tokenizer;

use crate::config::Config;
use crate::error::ErrorType;
use crate::generator::Generator;
use crate::tokenizer::Tokenizer;
use crate::tokenizer::token::Token;
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::transformer::Transformer;
use serde_json::Value;
use std::fs::{OpenOptions, create_dir_all, read_to_string};
use std::io;
use std::io::Write;
use std::path::PathBuf;

fn base_path(path: &'static str) -> PathBuf {
    PathBuf::from("test-stubs").join(path)
}

fn file(path: &'static str) -> io::Result<String> {
    read_to_string(base_path(path))
}

fn generate<'state, 'cfg: 'state>(path: &'static str, config: &mut Config<'cfg, 'state>, data: &Value) -> Result<String, ErrorType> {
    let tokens = Tokenizer::new(config.root().join::<PathBuf>(path.into())).tokenize()?;
    let tree = TreeBuilder::new().build(tokens)?;
    let transformed = Transformer::new(config).transform(tree, vec![data])?;
    let rendered = Generator::new().render(transformed, data, config)?;
    create_artifact(path, &rendered);
    Ok(rendered)
}

fn create_artifact(path: &str, rendered: &String) {
    let filename = path.split("/").last().unwrap();
    let target_file = PathBuf::from(format!("test-stubs/artifacts/{}.html", path));
    create_dir_all(PathBuf::from(format!(
        "test-stubs/artifacts/{}",
        path.replace(filename, "")
    )))
    .unwrap();
    let mut file = OpenOptions::new()
        .create(true)
        .truncate(true)
        .write(true)
        .open(target_file.clone())
        .unwrap();

    match file.write(rendered.as_bytes()) {
        Ok(written) => {
            println!(
                "{written} bytes written to:\n{}:1:1",
                target_file.canonicalize().unwrap().display()
            );
        }
        Err(e) => {
            eprintln!("{e}");
        }
    }
}

pub fn match_token(token: &Token, source: &str) -> bool {
    let source_str = &source[token.start()..token.end()];
    source_str == token.kind().symbol()
}

/// Loop through tokens and check with source string if token matches original source.
fn match_tokens_to_source(source: String, tokens: Vec<Token>) {
    // todo ensure there are no overlapping/duplicate tokens
    let mut start = 0;
    // dbg!(&tokens);
    for token in tokens {
        assert!(
            token.start() < token.end(),
            r#"Failed: Token "{}" start is greater or equal to token end. Token range: {}..{}."#,
            token.start(),
            token.end(),
            token.kind()
        );
        assert!(
            token.end() <= source.len(),
            r#"Failed: Token "{}" at {}..{} end position exceeds source length by {}."#,
            token.kind(),
            token.start(),
            token.end(),
            token.end() - source.len()
        );

        // dbg!(&token, start, token.start());
        // If there are any non-whitespace characters in the gaps between tokens, that is an error.
        let non_tokenized = &source[start..token.start()];
        for (i, char) in non_tokenized.chars().enumerate() {
            assert!(
                char.is_whitespace(),
                r#"Not tokenized: "{}" at {}..{}"#,
                char,
                start + i,
                start + i + 1
            );
        }

        // dbg!(token.kind(), token.start(), token.end());
        // dbg!(&source[token.start()..token.end()]);
        assert!(
            match_token(&token, source.as_ref()),
            r#"Failed matching "{}" at {}..{}. Found "{}" instead."#,
            token.kind(),
            token.start(),
            token.end(),
            &source[token.start()..token.end()]
        );

        start = token.end();
    }

    // Check remaining chars at tail end
    let non_tokenized = &source[start..];
    for (i, char) in non_tokenized.chars().enumerate() {
        assert!(
            char.is_whitespace(),
            r#"Not tokenized: "{}" at {}..{}"#,
            char,
            start + i,
            start + i + 1
        );
    }
}
