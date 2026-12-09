use crate::test::*;

#[test]
fn directive_0001() {
    let string = file("directive/directive_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0002() {
    let string = file("directive/directive_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0003() {
    let string = file("directive/directive_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0004() {
    let string = file("directive/directive_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0005() {
    let string = file("directive/directive_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0006() {
    let string = file("directive/directive_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0007() {
    let string = file("directive/directive_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0008() {
    let string = file("directive/directive_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directive_0009() {
    let string = file("directive/directive_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directives_0001() {
    let string = file("directive/directives_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directives_0002() {
    let string = file("directive/directives_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directives_0003() {
    let string = file("directive/directives_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directives_0004() {
    let string = file("directive/directives_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn directives_0005() {
    let string = file("directive/directives_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}
