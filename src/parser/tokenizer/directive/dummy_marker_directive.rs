use crate::parser::tokenizer::directive::Directive;
use crate::parser::tokenizer::token::ExprToken;

/// This is for testing
#[derive(Debug, Clone)]
pub struct DummyMarkerDirective {}

impl DummyMarkerDirective {
    pub fn new() -> Self {
        Self {}
    }
}

impl Directive for DummyMarkerDirective {
    fn add_expr_token(&mut self, _: ExprToken) {
        panic!("Cannot add token to marker directive.")
    }
}
