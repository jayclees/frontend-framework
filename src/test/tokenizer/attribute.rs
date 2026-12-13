use crate::error::ErrorType;
use crate::test::*;
use crate::tokenizer::Tokenizer;

#[test]
fn attribute_0001() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0002() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0003() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0004() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0005() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0006() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0007() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0008() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0009() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0010() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0010").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0011() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0011").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0011_fail() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0011_fail").unwrap();
    let result = Tokenizer::from_string(string).tokenize();
    assert!(result.is_err());
    assert_eq!(
        result.err().unwrap().msg(),
        "ErrorType::Tokenizer\nPipeline finished unhandled. Unexpected token \"c\".\n\
        State history: [Start, ParsingBlock, ParsedAttrColon, ExprParsedString].\n\
        Page {\n    \
        class: \"test\"\n    \
        class: \"test\"\n\
        }:3:5",
    );
    Ok(())
}

#[test]
fn attribute_0012() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0012").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0013() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0013").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0014() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0014").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0015() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0015").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0016() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0016").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0017() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0017").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0018() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0018").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn attribute_0019_fail() -> Result<(), ErrorType> {
    let string = file("attribute/attribute_0019_fail").unwrap();
    let result = Tokenizer::from_string(string).tokenize();
    assert!(result.is_err());
    assert_eq!(
        result.err().unwrap().msg(),
        "ErrorType::Tokenizer\nUnexpected token \":\" at line: 1, column: 5. State: \"ResolvingIdentifier\""
    );
    Ok(())
}
