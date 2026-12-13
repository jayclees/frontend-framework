use crate::tokenizer::token::Token;
use std::fmt::Formatter;

pub(crate) enum ErrorType {
    Generic(GenericError),
    Tokenizer(TokenizerError),
    TreeBuilder(TreeBuilderError),
    Transformer(TransformerError),
    Generator(GeneratorError),
}

impl ErrorType {
    pub fn tokenizer(msg: String) -> ErrorType {
        Self::Tokenizer(TokenizerError::new(msg))
    }

    pub(crate) fn generic(msg: String) -> ErrorType {
        Self::Generic(GenericError::new(msg))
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
            ErrorType::Generic(err) => format!("ErrorType::Generic\n{}", err.msg.to_owned()),
            ErrorType::Tokenizer(err) => format!("ErrorType::Tokenizer\n{}", err.msg.to_owned()),
            ErrorType::TreeBuilder(err) => format!("ErrorType::TreeBuilder\n{}", err.msg.to_owned()),
            ErrorType::Transformer(err) => format!("ErrorType::Transformer\n{}", err.msg.to_owned()),
            ErrorType::Generator(err) => format!("ErrorType::Generator\n{}", err.msg.to_owned()),
        }
    }
}

impl std::fmt::Display for ErrorType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg())
    }
}

impl std::fmt::Debug for ErrorType {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.msg())
    }
}

#[derive(Debug)]
pub struct InternalError {
    msg: String,
}

impl InternalError {
    pub fn new(msg: String) -> InternalError {
        InternalError { msg }
    }
}

#[derive(Debug)]
pub struct GenericError {
    msg: String,
}

impl GenericError {
    pub fn new(msg: String) -> GenericError {
        GenericError { msg }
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
