use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::test::{assert_fails, file, match_tokens_to_source};

#[test]
fn string_0001() {
    let string = file("expression/string_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn string_0002() {
    let string = file("expression/string_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn string_0003() {
    let string = file("expression/string_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn string_0004() {
    let string = file("expression/string_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn string_0005() {
    let string = file("expression/string_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn string_0006() {
    let string = file("expression/string_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn number_0001() {
    let string = file("expression/number_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn number_0002() {
    let string = file("expression/number_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn number_0003() {
    let string = file("expression/number_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn number_0004() {
    let string = file("expression/number_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn number_0005() {
    let string = file("expression/number_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn number_0006() {
    let string = file("expression/number_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0001() {
    let string = file("expression/neg_number_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0002() {
    let string = file("expression/neg_number_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0003() {
    let string = file("expression/neg_number_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0004() {
    let string = file("expression/neg_number_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0005() {
    let string = file("expression/neg_number_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0006() {
    let string = file("expression/neg_number_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_number_0007() {
    let string = file("expression/neg_number_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0001() {
    let string = file("expression/decimal_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0002() {
    let string = file("expression/decimal_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0003() {
    let string = file("expression/decimal_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0004() {
    let string = file("expression/decimal_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0005() {
    let string = file("expression/decimal_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0006() {
    let string = file("expression/decimal_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0007() {
    let string = file("expression/decimal_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0008() {
    let string = file("expression/decimal_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0009() {
    let string = file("expression/decimal_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn decimal_0010_fail() {
    assert_fails(
        || {
            let string = file("expression/decimal_0010_fail").unwrap();
            let mut tokenizer = Tokenizer::from_string(string.clone());
            tokenizer.tokenize();
        },
        "Pipeline finished unhandled. Unexpected token \".\", State: \"ExprParsedNumber\".\n(inline string):2:14",
    );
}

#[test]
fn neg_decimal_0001() {
    let string = file("expression/neg_decimal_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0002() {
    let string = file("expression/neg_decimal_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0003() {
    let string = file("expression/neg_decimal_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0004() {
    let string = file("expression/neg_decimal_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0005() {
    let string = file("expression/neg_decimal_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0006() {
    let string = file("expression/neg_decimal_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0007() {
    let string = file("expression/neg_decimal_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0008() {
    let string = file("expression/neg_decimal_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0009() {
    let string = file("expression/neg_decimal_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize());
}

#[test]
fn neg_decimal_0010_fail() {
    assert_fails(
        || {
            let string = file("expression/neg_decimal_0010_fail").unwrap();
            let mut tokenizer = Tokenizer::from_string(string.clone());
            tokenizer.tokenize();
        },
        "Pipeline finished unhandled. Unexpected token \".\", State: \"ExprParsedNumber\".\n(inline string):2:15",
    );
}
