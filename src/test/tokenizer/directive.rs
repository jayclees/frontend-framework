use crate::error::ErrorType;
use crate::test::*;

#[test]
fn directive_0001() -> Result<(), ErrorType> {
    let string = file("directive/directive_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0002() -> Result<(), ErrorType> {
    let string = file("directive/directive_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0003() -> Result<(), ErrorType> {
    let string = file("directive/directive_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0004() -> Result<(), ErrorType> {
    let string = file("directive/directive_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0005() -> Result<(), ErrorType> {
    let string = file("directive/directive_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0006() -> Result<(), ErrorType> {
    let string = file("directive/directive_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0007() -> Result<(), ErrorType> {
    let string = file("directive/directive_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0008() -> Result<(), ErrorType> {
    let string = file("directive/directive_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directive_0009() -> Result<(), ErrorType> {
    let string = file("directive/directive_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directives_0001() -> Result<(), ErrorType> {
    let string = file("directive/directives_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directives_0002() -> Result<(), ErrorType> {
    let string = file("directive/directives_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directives_0003() -> Result<(), ErrorType> {
    let string = file("directive/directives_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directives_0004() -> Result<(), ErrorType> {
    let string = file("directive/directives_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn directives_0005() -> Result<(), ErrorType> {
    let string = file("directive/directives_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}
