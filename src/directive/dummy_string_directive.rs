use crate::tokenizer::token::ExprToken;

/// This is for testing
#[derive(Debug, Clone)]
pub struct DummyStringDirective {}

impl DummyStringDirective {
    pub fn new() -> Self {
        Self {}
    }

    pub fn add_expr_token(&mut self, _token: ExprToken) {
        todo!()
    }
}
