use crate::directive::evaluate_is_true;
use crate::error::ErrorType;
use crate::expression::postfix::Postfix;
use serde_json::Value;
use crate::expression::Carrier;

#[derive(Debug, Clone)]
pub struct ElseIfDirective {
    postfix: Postfix,
}

impl ElseIfDirective {
    pub fn new(postfix: Postfix) -> Self {
        Self { postfix }
    }

    pub fn evaluate_is_true<'state>(&self, state: &Vec<&Carrier<'state>>) -> Result<bool, ErrorType> {
        evaluate_is_true(&self.postfix, state)
    }
}
