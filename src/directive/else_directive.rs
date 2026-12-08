use crate::parser::tokenizer::token::ExprToken;

#[derive(Debug)]
pub struct ElseDirective {}

impl ElseDirective {
    pub fn new() -> Self {
        Self {}
    }

    fn add_expr_token(&mut self, _token: ExprToken) {
        panic!("Cannot add token to `else` directive since it takes no value.")
    }
}
