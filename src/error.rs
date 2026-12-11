use crate::tokenizer::token::Token;
use std::fmt::Formatter;

#[derive(Debug)]
pub(crate) enum ErrorType {
    TokenizerError(TokenizerError),
    TreeBuilderError(TreeBuilderError),
    TransformerError(TransformerError),
    GeneratorError,
}

impl ErrorType {
    pub fn tokenizer(msg: String) -> ErrorType {
        Self::TokenizerError(TokenizerError::new(msg))
    }

    pub fn tree_builder(msg: String, token: Token) -> ErrorType {
        Self::TreeBuilderError(TreeBuilderError::new(msg, token))
    }

    pub fn transformer(msg: String) -> ErrorType {
        Self::TransformerError(TransformerError::new(msg))
    }

    pub fn msg(&self) -> String {
        match self {
            ErrorType::TokenizerError(err) => err.msg.to_owned(),
            ErrorType::TreeBuilderError(err) => err.msg.to_owned(),
            ErrorType::TransformerError(err) => err.msg.to_owned(),
            ErrorType::GeneratorError => "Generator error.".to_owned(),
        }
    }
}

impl std::fmt::Display for ErrorType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg())
    }
}

#[derive(Debug)]
pub struct TokenizerError {
    msg: String,
}

impl TokenizerError {
    pub fn new(msg: String) -> TokenizerError {
        TokenizerError { msg }
    }
}

impl std::fmt::Display for TokenizerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "invalid first item to double")
    }
}

#[derive(Debug)]
pub struct TreeBuilderError {
    msg: String,
    token: Token,
}

impl TreeBuilderError {
    pub fn new(msg: String, token: Token) -> TreeBuilderError {
        TreeBuilderError { msg, token }
    }
}

impl std::fmt::Display for TreeBuilderError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "invalid first item to double")
    }
}

#[derive(Debug)]
pub struct TransformerError {
    msg: String,
}

impl TransformerError {
    pub fn new(msg: String) -> TransformerError {
        TransformerError { msg }
    }
}

impl std::fmt::Display for TransformerError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "invalid first item to double")
    }
}
