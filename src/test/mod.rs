mod attribute;
mod basic;
mod directive;
mod event;
mod expression;
mod token;

use crate::tokenizer::Tokenizer;
use crate::tokenizer::token::{Kind, Token};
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

fn assert_fails<R, F: FnOnce() -> R + UnwindSafe>(f: F, expected_msg: &'static str) {
    let r = std::panic::catch_unwind(f);

    assert!(r.is_err(), "panic! was expected, but no panic! occurred.");
    let err = r.err().unwrap();
    let msg = err.as_ref().downcast_ref::<String>().unwrap();
    assert_eq!(expected_msg, *msg);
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

#[test]
fn token_test_method() {
    let string = "Page {}";
    assert!(match_token(
        &Token::new(0, Kind::BlockIdentifier("Page".to_owned())),
        string
    ));
    assert!(match_token(&Token::new(5, Kind::BlockOpen), string));
    assert!(match_token(&Token::new(6, Kind::BlockClose), string));
}

#[test]
fn token_test_method_wrong_token_type_1() {
    let string = "Page {}";
    assert!(!match_token(&Token::new(5, Kind::DirectiveOpen), string));
    assert!(!match_token(&Token::new(6, Kind::DirectiveClose), string));
}

#[test]
fn token_test_method_wrong_token_type_2() {
    let string = "Page {}";
    // Attempt to match BlockOpen with a } and vice versa
    assert!(!match_token(&Token::new(5, Kind::BlockClose), string));
    assert!(!match_token(&Token::new(6, Kind::BlockOpen), string));
}

#[test]
fn token_test_method_wrong_string_match() {
    let string = "Page {}";
    assert!(!match_token(
        &Token::new(0, Kind::BlockIdentifier("asdf".to_owned())),
        string
    ));
}

#[test]
fn token_test_method_fails_on_shifted_string_match() {
    let string = "Page { body {} }";
    // Test match is good
    assert!(match_token(
        &Token::new(7, Kind::BlockIdentifier("body".to_owned())),
        string
    ));

    // Test shifted matches
    assert!(!match_token(
        &Token::new(6, Kind::BlockIdentifier("body".to_owned())),
        string
    ));
    assert!(!match_token(
        &Token::new(8, Kind::BlockIdentifier("body".to_owned())),
        string
    ));
}

#[test]
fn test_match_tokens_to_source() {
    let source = r#"Page [hello: "world"] @[click: do_thing()] {}"#.to_owned();
    let tokens = vec![
        Token::new(0, Kind::BlockIdentifier("Page".to_owned())),
        Token::new(5, Kind::DirectiveOpen),
        Token::new(6, Kind::DirectiveIdentifier("hello".to_owned())),
        Token::new(11, Kind::DirectiveColon),
        Token::new(12, Kind::DirectiveValue(r#" "world""#.to_owned())),
        Token::new(20, Kind::DirectiveClose),
        Token::new(22, Kind::EventListenerOpen),
        Token::new(24, Kind::EventListenerIdentifier("click".to_owned())),
        Token::new(29, Kind::EventListenerColon),
        Token::new(30, Kind::EventListenerHandler(" do_thing()".to_owned())),
        Token::new(41, Kind::EventListenerClose),
        Token::new(43, Kind::BlockOpen),
        Token::new(44, Kind::BlockClose),
    ];
    match_tokens_to_source(source, tokens);
}

#[test]
fn test_untokenized_non_whitespace_chars_are_caught_1() {
    let source = r#"Page [hello: "world"] @[click: do_thing()] {}"#.to_owned();
    let tokens = vec![
        Token::new(1, Kind::BlockIdentifier("age".to_owned())),
        Token::new(5, Kind::DirectiveOpen),
        Token::new(6, Kind::DirectiveIdentifier("hello".to_owned())),
        Token::new(11, Kind::DirectiveColon),
        Token::new(12, Kind::DirectiveValue(r#" "world""#.to_owned())),
        Token::new(20, Kind::DirectiveClose),
        Token::new(22, Kind::EventListenerOpen),
        Token::new(24, Kind::EventListenerIdentifier("click".to_owned())),
        Token::new(29, Kind::EventListenerColon),
        Token::new(30, Kind::EventListenerHandler(" do_thing()".to_owned())),
        Token::new(41, Kind::EventListenerClose),
        Token::new(43, Kind::BlockOpen),
        Token::new(44, Kind::BlockClose),
    ];
    assert_fails(
        || match_tokens_to_source(source, tokens),
        r#"Not tokenized: "P" at 0..1"#,
    );
}

#[test]
fn test_untokenized_non_whitespace_chars_are_caught_2() {
    let source = r#"Page [hello: "world"] @[click: do_thing()] {}"#.to_owned();
    let tokens = vec![
        // Comment out this next line to leave it untokenized
        // Token::new(0, Kind::BlockIdentifier("Page".to_owned())),
        Token::new(5, Kind::DirectiveOpen),
        Token::new(6, Kind::DirectiveIdentifier("hello".to_owned())),
        Token::new(11, Kind::DirectiveColon),
        Token::new(12, Kind::DirectiveValue(r#" "world""#.to_owned())),
        Token::new(20, Kind::DirectiveClose),
        Token::new(22, Kind::EventListenerOpen),
        Token::new(24, Kind::EventListenerIdentifier("click".to_owned())),
        Token::new(29, Kind::EventListenerColon),
        Token::new(30, Kind::EventListenerHandler(" do_thing()".to_owned())),
        Token::new(41, Kind::EventListenerClose),
        Token::new(43, Kind::BlockOpen),
        Token::new(44, Kind::BlockClose),
    ];
    assert_fails(
        || match_tokens_to_source(source, tokens),
        r#"Not tokenized: "P" at 0..1"#,
    );
}

#[test]
fn test_untokenized_non_whitespace_chars_are_caught_3() {
    let source = r#"Page [hello: "world"] @[click: do_thing()] {}"#.to_owned();
    let tokens = vec![
        Token::new(0, Kind::BlockIdentifier("Page".to_owned())),
        Token::new(5, Kind::DirectiveOpen),
        Token::new(6, Kind::DirectiveIdentifier("hello".to_owned())),
        Token::new(11, Kind::DirectiveColon),
        Token::new(12, Kind::DirectiveValue(r#" "world""#.to_owned())),
        Token::new(20, Kind::DirectiveClose),
        Token::new(22, Kind::EventListenerOpen),
        Token::new(24, Kind::EventListenerIdentifier("click".to_owned())),
        Token::new(29, Kind::EventListenerColon),
        Token::new(30, Kind::EventListenerHandler(" do_thing()".to_owned())),
        Token::new(41, Kind::EventListenerClose),
        Token::new(43, Kind::BlockOpen),
        // Token::new(44, BlockClose),
    ];
    assert_fails(
        || match_tokens_to_source(source, tokens),
        r#"Not tokenized: "}" at 44..45"#,
    );
}

#[test]
fn test_untokenized_non_whitespace_chars_are_caught_4() {
    let source = r#"Page [hello: "world"] @[click: do_thing()] {}"#.to_owned();
    let tokens = vec![
        Token::new(0, Kind::BlockIdentifier("Page".to_owned())),
        Token::new(5, Kind::DirectiveOpen),
        Token::new(6, Kind::DirectiveIdentifier("hello".to_owned())),
        // Token::new(11, Kind::DirectiveColon),
        Token::new(12, Kind::DirectiveValue(r#" "world""#.to_owned())),
        Token::new(20, Kind::DirectiveClose),
        Token::new(22, Kind::EventListenerOpen),
        Token::new(24, Kind::EventListenerIdentifier("click".to_owned())),
        Token::new(29, Kind::EventListenerColon),
        Token::new(30, Kind::EventListenerHandler(" do_thing()".to_owned())),
        Token::new(41, Kind::EventListenerClose),
        Token::new(43, Kind::BlockOpen),
        Token::new(44, Kind::BlockClose),
    ];
    assert_fails(
        || match_tokens_to_source(source, tokens),
        r#"Not tokenized: ":" at 11..12"#,
    );
}

#[test]
fn test_untokenized_non_whitespace_chars_are_caught_5() {
    let source = r#"Page [hello: "world"] @[click: do_thing()] {}"#.to_owned();
    let tokens = vec![
        Token::new(0, Kind::BlockIdentifier("Page".to_owned())),
        Token::new(5, Kind::DirectiveOpen),
        Token::new(6, Kind::DirectiveIdentifier("hello".to_owned())),
        Token::new(11, Kind::DirectiveColon),
        // Token::new(12, Kind::DirectiveValue(r#" "world""#.to_owned())),
        Token::new(20, Kind::DirectiveClose),
        Token::new(22, Kind::EventListenerOpen),
        Token::new(24, Kind::EventListenerIdentifier("click".to_owned())),
        Token::new(29, Kind::EventListenerColon),
        Token::new(30, Kind::EventListenerHandler(" do_thing()".to_owned())),
        Token::new(41, Kind::EventListenerClose),
        Token::new(43, Kind::BlockOpen),
        Token::new(44, Kind::BlockClose),
    ];
    assert_fails(
        || match_tokens_to_source(source, tokens),
        r#"Not tokenized: """ at 13..14"#,
    );
}

#[test]
fn test_assert_fn_passes_when_panic_occurs() {
    assert_fails(
        || {
            let string = "Page[{}".to_owned();
            let mut tokenizer = Tokenizer::from_string(string);
            tokenizer.tokenize();
        },
        "Pipeline finished unhandled. Unexpected token \"{\", State: \"ParsingDirective\".\n(inline string):1:6",
    );
}

#[test]
#[should_panic = "panic! was expected, but no panic! occurred."]
fn test_assert_fails_fn_fails_when_no_panic_occurs() {
    assert_fails(
        || {
            // This is properly formatted string that will throw no errors
            let string = "Page {}".to_owned();
            let mut tokenizer = Tokenizer::from_string(string);
            tokenizer.tokenize();
        },
        "",
    );
}
