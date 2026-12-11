use crate::error::ErrorType;
use crate::test::*;

#[test]
fn basic_0001() -> Result<(), ErrorType> {
    let string = file("basic/basic_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn basic_0002() -> Result<(), ErrorType> {
    let string = file("basic/basic_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn basic_0003() -> Result<(), ErrorType> {
    let string = file("basic/basic_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn basic_0004() -> Result<(), ErrorType> {
    let string = file("basic/basic_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}
