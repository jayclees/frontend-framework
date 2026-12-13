use crate::error::ErrorType;
use crate::test::*;
use crate::tokenizer::Tokenizer;

#[test]
fn string_0001() -> Result<(), ErrorType> {
    let string = file("expression/string_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn string_0002() -> Result<(), ErrorType> {
    let string = file("expression/string_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn string_0003() -> Result<(), ErrorType> {
    let string = file("expression/string_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn string_0004() -> Result<(), ErrorType> {
    let string = file("expression/string_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn string_0005() -> Result<(), ErrorType> {
    let string = file("expression/string_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn string_0006() -> Result<(), ErrorType> {
    let string = file("expression/string_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn number_0001() -> Result<(), ErrorType> {
    let string = file("expression/number_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn number_0002() -> Result<(), ErrorType> {
    let string = file("expression/number_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn number_0003() -> Result<(), ErrorType> {
    let string = file("expression/number_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn number_0004() -> Result<(), ErrorType> {
    let string = file("expression/number_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn number_0005() -> Result<(), ErrorType> {
    let string = file("expression/number_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn number_0006() -> Result<(), ErrorType> {
    let string = file("expression/number_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0001() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0002() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0003() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0004() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0005() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0006() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_number_0007() -> Result<(), ErrorType> {
    let string = file("expression/neg_number_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0001() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0002() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0003() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0004() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0005() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0006() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0007() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0008() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0009() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn decimal_0010_fail() -> Result<(), ErrorType> {
    let string = file("expression/decimal_0010_fail").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    let result = tokenizer.tokenize();
    assert!(result.is_err());
    assert_eq!(
        result.err().unwrap().msg(),
        "ErrorType::Tokenizer\n\
        Pipeline finished unhandled. Unexpected token \".\".\n\
        State history: [Start, ParsingBlock, ParsedAttrColon, ExprParsedNumber].\n\
        p {\n    \
        text: 1.2.3\n\
        }:2:14"
    );
    Ok(())
}

#[test]
fn neg_decimal_0001() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0001").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0002() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0002").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0003() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0003").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0004() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0004").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0005() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0005").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0006() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0006").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0007() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0007").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0008() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0008").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0009() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0009").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    match_tokens_to_source(string, tokenizer.tokenize()?);
    Ok(())
}

#[test]
fn neg_decimal_0010_fail() -> Result<(), ErrorType> {
    let string = file("expression/neg_decimal_0010_fail").unwrap();
    let mut tokenizer = Tokenizer::from_string(string.clone());
    let result = tokenizer.tokenize();
    assert!(result.is_err());
    assert_eq!(
        result.err().unwrap().msg(),
        "ErrorType::Tokenizer\n\
        Pipeline finished unhandled. Unexpected token \".\".\n\
        State history: [Start, ParsingBlock, ParsedAttrColon, ExprParsedNumber].\n\
        p {\n    \
        text: -1.2.3\n\
        }:2:15"
    );
    Ok(())
}
