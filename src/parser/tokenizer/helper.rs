use crate::parser::tokenizer::token::{ExprToken, Kind, Operator, Token};

pub(super) fn is_valid_var_start(char: char) -> bool {
    char.is_ascii_alphabetic() || char == '_'
}

pub(super) fn is_valid_var_char(char: char) -> bool {
    char.is_ascii_alphanumeric() || char == '_'
}

pub(super) fn most_recent_parenthesis_open(tokens: &Vec<Token>) -> Option<&Kind> {
    for token in tokens.iter().rev() {
        let kind = token.kind();
        match kind {
            Kind::ExprToken(ExprToken::Operator(Operator::ParenthesisOpen))
            | Kind::FunctionParenthesisOpen
            | Kind::ForDirectiveParenthesisOpen => return Some(kind),
            _ => {}
        }
    }

    None
}
