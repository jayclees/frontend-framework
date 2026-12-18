use std::path::PathBuf;
use crate::config::Config;
use crate::error::ErrorType;
use crate::test::{file, generate, match_tokens_to_source};
use crate::tokenizer::Tokenizer;

#[test]
fn number_array() -> Result<(), ErrorType> {
    let string = file("expression/array/number_array").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn string_array() -> Result<(), ErrorType> {
    let string = file("expression/array/string_array").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn mixed_array() -> Result<(), ErrorType> {
    let string = file("expression/array/mixed_array").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn nested_array() -> Result<(), ErrorType> {
    let string = file("expression/array/nested_array").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn complex_array() -> Result<(), ErrorType> {
    let string = file("expression/array/complex_array").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}
