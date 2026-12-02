use crate::parser::tokenizer::directive::{add_expr_token, evaluate_is_true, Directive};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::postfix_processor::{PostfixProcessor, ValueType};
use crate::parser::tree_builder::value_as_bool;
use serde_json::Value;

#[derive(Debug)]
pub struct IfDirective<'token> {
    expr: PostfixProcessor<'token>,
}

impl<'token> IfDirective<'token> {
    pub fn new() -> Self {
        Self {
            expr: PostfixProcessor::new(),
        }
    }

    fn add_expr_token(&mut self, token: &'token ExprToken) {
        add_expr_token(&mut self.expr, token)
    }

    pub fn evaluate_is_true(&mut self, state: &Vec<&Value>) -> bool {
        evaluate_is_true(&mut self.expr, state)
    }
}

impl<'token> Directive<'token> for IfDirective<'token> {
    fn add_expr_token(&mut self, token: &'token ExprToken) {
        add_expr_token(&mut self.expr, token)
    }
}

impl<'token> PartialEq for IfDirective<'token> {
    fn eq(&self, _other: &Self) -> bool {
        todo!()
    }
}
