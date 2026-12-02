use crate::parser::tokenizer::token::{ExprToken, Operator, Token, TokenType};

pub(super) fn is_valid_var_start(char: char) -> bool {
    char.is_ascii_alphabetic() || char == '_'
}

pub(super) fn is_valid_var_char(char: char) -> bool {
    char.is_ascii_alphanumeric() || char == '_'
}

pub(super) fn most_recent_parenthesis_open(tokens: &Vec<Token>) -> Option<&TokenType> {
    for token in tokens.iter().rev() {
        let r#type = token.r#type();
        match r#type {
            TokenType::ExprToken(ExprToken::Operator(Operator::ParenthesisOpen))
            | TokenType::FunctionParenthesisOpen
            | TokenType::ForDirectiveParenthesisOpen => return Some(r#type),
            _ => {}
        }
    }

    None
}
