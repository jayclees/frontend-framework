use crate::tokenizer::token::Token;
use std::fmt::Formatter;
use axum::http::StatusCode;
use axum::Json;
use axum::response::IntoResponse;
use serde_json::{json, Value};

pub(crate) enum ErrorType {
    Generic(GenericError),
    Tokenizer(TokenizerError),
    TreeBuilder(TreeBuilderError),
    Transformer(TransformerError),
    Generator(GeneratorError),
    Expression(ExpressionError),
}

impl ErrorType {
    pub fn tokenizer(msg: String) -> ErrorType {
        Self::Tokenizer(TokenizerError::new(msg))
    }

    pub fn generic(msg: String) -> ErrorType {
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

    pub fn expression(msg: String) -> ErrorType {
        Self::Expression(ExpressionError::new(msg))
    }

    pub fn msg(&self) -> String {
        // todo give more detailed error messages
        match self {
            ErrorType::Generic(err) => format!("ErrorType::Generic\n{}", err.msg.to_owned()),
            ErrorType::Tokenizer(err) => format!("ErrorType::Tokenizer\n{}", err.msg.to_owned()),
            ErrorType::TreeBuilder(err) => format!("ErrorType::TreeBuilder\n{}", err.msg.to_owned()),
            ErrorType::Transformer(err) => format!("ErrorType::Transformer\n{}", err.msg.to_owned()),
            ErrorType::Generator(err) => format!("ErrorType::Generator\n{}", err.msg.to_owned()),
            ErrorType::Expression(err) => format!("ErrorType::Expression\n{}", err.msg.to_owned()),
        }
    }
}

impl IntoResponse for ErrorType {
    fn into_response(self) -> axum::response::Response {
        (StatusCode::INTERNAL_SERVER_ERROR, Json(json!({
            "status": StatusCode::INTERNAL_SERVER_ERROR.as_u16(),
            "message": self.msg(),
        }))).into_response()
    }
}

impl From<ErrorType> for axum::response::Response {
    fn from(value: ErrorType) -> Self {
        value.into_response()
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
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}

#[derive(Debug)]
pub struct GenericError {
    msg: String,
}

impl GenericError {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}

#[derive(Debug)]
pub struct TokenizerError {
    msg: String,
}

impl TokenizerError {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}

#[derive(Debug)]
pub struct TreeBuilderError {
    msg: String,
    token: Token,
}

impl TreeBuilderError {
    pub fn new(msg: String, token: Token) -> Self {
        Self { msg, token }
    }
}

#[derive(Debug)]
pub struct TransformerError {
    msg: String,
}

impl TransformerError {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}

#[derive(Debug)]
pub struct GeneratorError {
    msg: String,
}

impl GeneratorError {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}

#[derive(Debug)]
pub struct ExpressionError {
    msg: String,
}

impl ExpressionError {
    pub fn new(msg: String) -> Self {
        Self { msg }
    }
}
