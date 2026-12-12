use crate::tokenizer::token::Token;
use std::fmt::Formatter;

#[derive(Debug)]
pub(crate) enum ErrorType {
    Tokenizer(TokenizerError),
    TreeBuilder(TreeBuilderError),
    Transformer(TransformerError),
    GeneratorError,
}

impl ErrorType {
    pub fn tokenizer(msg: String) -> ErrorType {
        Self::Tokenizer(TokenizerError::new(msg))
    }

    pub fn tree_builder(msg: String, token: Token) -> ErrorType {
        Self::TreeBuilder(TreeBuilderError::new(msg, token))
    }

    pub fn transformer(msg: String) -> ErrorType {
        Self::Transformer(TransformerError::new(msg))
    }

    pub fn msg(&self) -> String {
        match self {
            ErrorType::Tokenizer(err) => err.msg.to_owned(),
            ErrorType::TreeBuilder(err) => err.msg.to_owned(),
            ErrorType::Transformer(err) => err.msg.to_owned(),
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
