use crate::test::*;
use crate::tokenizer::Tokenizer;
use crate::tokenizer::token::{Kind, Token};

mod attribute;
mod basic;
mod directive;
mod event;
mod expression;
mod token;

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
