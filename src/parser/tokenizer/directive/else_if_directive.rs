use crate::parser::tokenizer::directive::{Directive, add_expr_token};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::postfix_processor::PostfixProcessor;

#[derive(Debug)]
pub struct ElseIfDirective<'token> {
    postfix_processor: PostfixProcessor<'token>,
}

impl<'token> ElseIfDirective<'token> {
    pub fn new() -> Self {
        Self {
            postfix_processor: PostfixProcessor::new(),
        }
    }
}

impl<'token> Directive<'token> for ElseIfDirective<'token> {
    fn add_expr_token(&mut self, token: &'token ExprToken) {
        add_expr_token(&mut self.postfix_processor, token)
    }
}
