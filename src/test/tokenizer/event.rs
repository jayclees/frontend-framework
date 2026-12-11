use crate::error::ErrorType;
use crate::test::*;
use crate::tokenizer::Tokenizer;

#[test]
fn event_0001() -> Result<(), ErrorType> {
    let string = file("event/event_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0002() -> Result<(), ErrorType> {
    let string = file("event/event_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0003() -> Result<(), ErrorType> {
    let string = file("event/event_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0004() -> Result<(), ErrorType> {
    let string = file("event/event_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0005() -> Result<(), ErrorType> {
    let string = file("event/event_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0006() -> Result<(), ErrorType> {
    let string = file("event/event_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0007() -> Result<(), ErrorType> {
    let string = file("event/event_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn event_0008() -> Result<(), ErrorType> {
    let string = file("event/event_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}
