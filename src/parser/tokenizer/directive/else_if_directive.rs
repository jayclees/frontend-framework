use serde_json::Value;
use crate::parser::tokenizer::directive::{add_expr_token, evaluate_is_true, Directive};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::postfix_processor::PostfixProcessor;

#[derive(Debug)]
pub struct ElseIfDirective<'token> {
    expr: PostfixProcessor<'token>,
}

impl<'token> ElseIfDirective<'token> {
    pub fn new() -> Self {
        Self {
            expr: PostfixProcessor::new(),
        }
    }

    pub fn evaluate_is_true(&mut self, state: &Vec<&Value>) -> bool {
        evaluate_is_true(&mut self.expr, state)
    }
}

impl<'token> Directive<'token> for ElseIfDirective<'token> {
    fn add_expr_token(&mut self, token: &'token ExprToken) {
        add_expr_token(&mut self.expr, token)
    }
}
