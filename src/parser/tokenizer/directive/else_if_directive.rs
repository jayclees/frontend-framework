use crate::parser::tokenizer::directive::{Directive, add_expr_token, evaluate_is_true};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::postfix_processor::PostfixProcessor;
use serde_json::Value;
use crate::parser::tree_builder::infix::Infix;

#[derive(Debug)]
pub struct ElseIfDirective<'token> {
    infix: Infix<'token>,
}

impl<'token> ElseIfDirective<'token> {
    pub fn new() -> Self {
        Self {
            infix: Infix::new(),
        }
    }

    pub fn evaluate_is_true(&mut self, state: &Vec<&Value>) -> bool {
        evaluate_is_true(&mut self.infix.convert(), state)
    }
}

impl<'token> Directive<'token> for ElseIfDirective<'token> {
    fn add_expr_token(&mut self, token: &'token ExprToken) {
        add_expr_token(&mut self.infix, token)
    }
}
