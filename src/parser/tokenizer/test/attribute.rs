use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::test::{assert_fails, file, match_tokens_to_source};

#[test]
fn attribute_0001() {
    let string = file("attribute/attribute_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0002() {
    let string = file("attribute/attribute_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0003() {
    let string = file("attribute/attribute_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0004() {
    let string = file("attribute/attribute_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0005() {
    let string = file("attribute/attribute_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0006() {
    let string = file("attribute/attribute_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0007() {
    let string = file("attribute/attribute_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0008() {
    let string = file("attribute/attribute_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0009() {
    let string = file("attribute/attribute_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0010() {
    let string = file("attribute/attribute_0010").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0011() {
    let string = file("attribute/attribute_0011").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0011_fail() {
    assert_fails(
        || {
            let string = file("attribute/attribute_0011_fail").unwrap();
            let mut tokenizer = Tokenizer::from_string(string);
            tokenizer.tokenize();
        },
        "Pipeline finished unhandled. Unexpected token \"c\", State: \"ExprParsedString\".\n(inline string):3:5",
    );
}

#[test]
fn attribute_0012() {
    let string = file("attribute/attribute_0012").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0013() {
    let string = file("attribute/attribute_0013").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0014() {
    let string = file("attribute/attribute_0014").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0015() {
    let string = file("attribute/attribute_0015").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0016() {
    let string = file("attribute/attribute_0016").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0017() {
    let string = file("attribute/attribute_0017").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0018() {
    let string = file("attribute/attribute_0018").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn attribute_0019_fail() {
    assert_fails(
        || {
            let string = file("attribute/attribute_0019_fail").unwrap();
            let mut tokenizer = Tokenizer::from_string(string);
            tokenizer.tokenize();
        },
        r#"Unexpected token ":" at line: 1, column: 5. State: "ResolvingIdentifier""#,
    );
}
