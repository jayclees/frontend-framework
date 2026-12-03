use crate::parser::tokenizer::directive::Directive;
use crate::parser::tokenizer::token::ExprToken;

/// This is for testing
#[derive(Debug, Clone)]
pub struct DummyStringDirective {}

impl DummyStringDirective {
    pub fn new() -> Self {
        Self {}
    }
}

impl Directive for DummyStringDirective {
    fn add_expr_token(&mut self, _token: ExprToken) {
        todo!()
    }
}
