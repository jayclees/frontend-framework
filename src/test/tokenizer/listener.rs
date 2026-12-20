use crate::error::ErrorType;
use crate::test::*;
use crate::tokenizer::Tokenizer;

#[test]
fn empty_listener_handler() -> Result<(), ErrorType> {
    let string = file("event/empty_listener_handler").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn listener_handler_with_single_arg() -> Result<(), ErrorType> {
    let string = file("event/listener_handler_with_single_arg").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn listener_handler_with_multiple_args() -> Result<(), ErrorType> {
    let string = file("event/listener_handler_with_multiple_args").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn listener_handler_with_array_arg() -> Result<(), ErrorType> {
    let string = file("event/listener_handler_with_array_arg").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}
