use crate::directive::{add_expr_token, evaluate_is_true};
use crate::error::ErrorType;
use crate::tokenizer::token::ExprToken;
use crate::tree_builder::infix::Infix;
use crate::tree_builder::postfix::Postfix;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct ElseIfDirective {
    infix: Infix,
    postfix: Option<Postfix>,
}

impl ElseIfDirective {
    pub fn new() -> Self {
        Self {
            infix: Infix::new(),
            postfix: None,
        }
    }

    pub fn process_postfix(&mut self) {
        self.postfix = Some(self.infix.convert());
    }

    pub fn evaluate_is_true(&self, state: &Vec<&Value>) -> Result<bool, ErrorType> {
        evaluate_is_true(self.postfix.as_ref().unwrap(), state)
    }

    pub fn add_expr_token(&mut self, token: ExprToken) {
        add_expr_token(&mut self.infix, token)
    }
}
