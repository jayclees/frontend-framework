use crate::parser::tokenizer::directive::{Directive, add_expr_token, evaluate_is_true};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::infix::Infix;
use crate::parser::tree_builder::postfix::Postfix;
use serde_json::Value;

#[derive(Debug)]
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

    pub fn evaluate_is_true(&self, state: &Vec<&Value>) -> bool {
        evaluate_is_true(self.postfix.as_ref().unwrap(), state)
    }
}

impl Directive for ElseIfDirective {
    fn add_expr_token(&mut self, token: ExprToken) {
        add_expr_token(&mut self.infix, token)
    }
}
