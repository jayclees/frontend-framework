use crate::directive::set_string;
use crate::tokenizer::token::ExprToken;

#[derive(Debug, Clone)]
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

    pub fn add_expr_token(&mut self, token: ExprToken) {
        set_string(&mut self.target, token)
    }
}
