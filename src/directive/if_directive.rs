use crate::directive::evaluate_is_true;
use crate::error::ErrorType;
use crate::expression::postfix::Postfix;
use serde_json::Value;
use crate::expression::Carrier;

#[derive(Debug, Clone)]
pub struct IfDirective {
    postfix: Postfix,
}

impl IfDirective {
    pub fn new(postfix: Postfix) -> Self {
        Self { postfix }
    }

    pub fn evaluate_is_true(&self, state: &Vec<&Carrier>) -> Result<bool, ErrorType> {
        evaluate_is_true(&self.postfix, state)
    }
}
