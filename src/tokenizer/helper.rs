use crate::tokenizer::token::{ExprToken, Kind, Operator, Token};

pub(crate) fn is_valid_var_start(char: char) -> bool {
    char.is_ascii_alphabetic() || char == '_'
}

pub(crate) fn is_valid_var_char(char: char) -> bool {
    char.is_ascii_alphanumeric() || char == '_'
}

pub(crate) fn most_recent_parenthesis_open(tokens: &[Token]) -> Option<&Kind> {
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
