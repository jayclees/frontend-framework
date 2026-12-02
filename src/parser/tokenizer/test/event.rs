use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::test::{assert_fails, file, match_tokens_to_source};

#[test]
fn event_0001() {
    let string = file("event/event_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn event_0002_fail() {
    assert_fails(|| {
        let string = file("event/event_0002_fail").unwrap();
        let mut tokenizer = Tokenizer::from_string(string.clone());
        tokenizer.tokenize();
    }, r#"Must have space between event listener start and block identifier. At line: 1, column: 5. State: "ParsedBlockIdentifier""#);
}

#[test]
fn event_0003() {
    let string = file("event/event_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    let tokens = tokenizer.tokenize();
    for token in tokens {
        // dbg!(token);
        assert!(token.test(string.as_ref()))
    }
}

#[test]
fn event_0004() {
    let string = file("event/event_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    let tokens = tokenizer.tokenize();
    for token in tokens {
        // dbg!(token);
        assert!(token.test(string.as_ref()))
    }
}

#[test]
fn event_0005() {
    let string = file("event/event_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn event_0006() {
    let string = file("event/event_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn event_0007() {
    let string = file("event/event_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn event_0008() {
    let string = file("event/event_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}
