use crate::parser::tokenizer::directive::{Directive, set_string};
use crate::parser::tokenizer::token::ExprToken;

#[derive(Debug)]
pub struct ExtendsDirective {
    layout: Option<String>,
}

impl ExtendsDirective {
    pub fn new() -> Self {
        Self { layout: None }
    }

    pub fn layout(&self) -> &String {
        self.layout.as_ref().unwrap()
    }
}

impl Directive for ExtendsDirective {
    fn add_expr_token(&mut self, token: ExprToken) {
        set_string(&mut self.layout, token)
    }
}

#[derive(Debug)]
pub struct SectionDirective {
    target: Option<String>,
}

impl SectionDirective {
    pub fn new() -> Self {
        Self { target: None }
    }

    pub fn target(&self) -> &String {
        self.target.as_ref().unwrap()
    }
}

impl Directive for SectionDirective {
    fn add_expr_token(&mut self, token: ExprToken) {
        set_string(&mut self.target, token)
    }
}
