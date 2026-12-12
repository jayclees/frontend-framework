use crate::tokenizer::token::Token;
use std::fmt::Formatter;

#[derive(Debug)]
pub(crate) enum ErrorType {
    Tokenizer(TokenizerError),
    TreeBuilder(TreeBuilderError),
    Transformer(TransformerError),
    Generator(GeneratorError),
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

    pub fn generator(msg: String) -> ErrorType {
        Self::Generator(GeneratorError::new(msg))
    }

    pub fn msg(&self) -> String {
        // todo give more detailed error messages
        match self {
            ErrorType::Tokenizer(err) => err.msg.to_owned(),
            ErrorType::TreeBuilder(err) => err.msg.to_owned(),
            ErrorType::Transformer(err) => err.msg.to_owned(),
            ErrorType::Generator(err) => err.msg.to_owned(),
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

#[derive(Debug)]
pub struct TransformerError {
    msg: String,
}

impl TransformerError {
    pub fn new(msg: String) -> TransformerError {
        TransformerError { msg }
    }
}

#[derive(Debug)]
pub struct GeneratorError {
    msg: String,
}

impl GeneratorError {
    pub fn new(msg: String) -> GeneratorError {
        GeneratorError { msg }
    }
}
