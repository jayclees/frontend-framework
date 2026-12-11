mod tokenizer;
mod generator;

use crate::tokenizer::Tokenizer;
use crate::tokenizer::token::Token;
use std::fs::read_to_string;
use std::io;
use std::panic::UnwindSafe;
use std::path::PathBuf;

fn base_path(path: &'static str) -> PathBuf {
    PathBuf::from("test-stubs").join(path)
}

fn file(path: &'static str) -> io::Result<String> {
    read_to_string(base_path(path))
}

// fn assert_fails<R, F: FnOnce() -> R + UnwindSafe>(f: F, expected_msg: &'static str) {
//     let r = std::panic::catch_unwind(f);
// 
//     assert!(r.is_err(), "panic! was expected, but no panic! occurred.");
//     let err = r.err().unwrap();
//     let msg = err.as_ref().downcast_ref::<String>().unwrap();
//     assert_eq!(expected_msg, *msg);
// }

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
        dbg!(&token);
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
        assert!(match_token(&token, source.as_ref()));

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
