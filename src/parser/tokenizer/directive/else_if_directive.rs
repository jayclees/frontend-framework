use crate::parser::tokenizer::directive::{Directive, add_expr_token, evaluate_is_true};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::infix::Infix;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct ElseIfDirective {
    infix: Infix,
}

impl ElseIfDirective {
    pub fn new() -> Self {
        Self {
            infix: Infix::new(),
        }
    }

    pub fn evaluate_is_true(&mut self, state: &Vec<&Value>) -> bool {
        evaluate_is_true(&mut self.infix.convert(), state)
    }
}

impl Directive for ElseIfDirective {
    fn add_expr_token(&mut self, token: ExprToken) {
        add_expr_token(&mut self.infix, token)
    }
}
