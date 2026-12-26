use crate::directive::{add_expr_token, evaluate_is_true};
use crate::error::ErrorType;
use crate::expression::postfix::Postfix;
use crate::tokenizer::token::ExprToken;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct IfDirective {
    postfix: Postfix,
}

impl IfDirective {
    pub fn new(postfix: Postfix) -> Self {
        Self { postfix }
    }

    pub fn evaluate_is_true(&self, state: &Vec<&Value>) -> Result<bool, ErrorType> {
        evaluate_is_true(&self.postfix, state)
    }
}
