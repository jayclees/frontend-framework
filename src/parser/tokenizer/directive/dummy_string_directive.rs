use crate::parser::tokenizer::directive::Directive;
use crate::parser::tokenizer::token::ExprToken;

/// This is for testing
#[derive(Debug)]
pub struct DummyStringDirective {}

impl DummyStringDirective {
    pub fn new() -> Self {
        Self {}
    }
}

impl<'token> Directive<'token> for DummyStringDirective {
    fn add_expr_token(&mut self, _token: &'token ExprToken) {
        todo!()
    }
}
