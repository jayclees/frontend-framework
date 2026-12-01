use crate::parser::tokenizer::directive::Directive;
use crate::parser::tokenizer::token::ExprToken;

#[derive(Debug)]
pub struct ElseDirective {}

impl ElseDirective {
    pub fn new() -> Self {
        Self {}
    }
}

impl<'token> Directive<'token> for ElseDirective {
    fn add_expr_token(&mut self, _token: &'token ExprToken) {
        panic!("Cannot add token to `else` directive since it takes no value.")
    }
}
