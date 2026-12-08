use crate::parser::tokenizer::directive::{Directive, set_string};
use crate::parser::tokenizer::token::ExprToken;

#[derive(Debug)]
pub struct SectionDirective {
    target: Option<String>,
}

impl SectionDirective {
    pub fn new() -> Self {
        Self { target: None }
    }

    pub fn target(&self) -> &String {
        self.target.as_ref().unwrap()
    }
}

impl Directive for SectionDirective {
    fn add_expr_token(&mut self, token: ExprToken) {
        set_string(&mut self.target, token)
    }
}
