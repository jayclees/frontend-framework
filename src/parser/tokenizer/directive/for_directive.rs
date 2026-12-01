use crate::parser::tokenizer::directive::{Directive, DirectiveValueType};
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::postfix_processor::{PostfixProcessor, ValueType};
use serde_json::{Value, json};
use std::assert_matches;

#[derive(Debug)]
pub struct ForDirective<'token> {
    state: ForDirectiveReceiving,
    item_var: Option<&'token ExprToken>,
    index_var: Option<&'token ExprToken>,
    expr_processor: PostfixProcessor<'token>,
}

impl<'token> ForDirective<'token> {
    pub fn new() -> Self {
        Self {
            state: ForDirectiveReceiving::ItemVar,
            item_var: None,
            index_var: None,
            expr_processor: PostfixProcessor::new(),
        }
    }

    pub fn set_state(&mut self, state: ForDirectiveReceiving) {
        self.state = state;
    }

    pub fn evaluate<'state>(&mut self, state: &'state Value) -> ValueType<'state> {
        self.expr_processor.convert().evaluate(vec![state])
    }

    pub fn item_var(&self) -> &'token String {
        match self.item_var {
            Some(ExprToken::Var(str)) => str,
            _ => panic!("Should not be reached."),
        }
    }

    pub fn index_var(&self) -> Option<&'token String> {
        match self.index_var {
            Some(ExprToken::Var(str)) => Some(str),
            None => None,
            _ => unimplemented!("Should be unreachable."),
        }
    }

    pub fn to_item<'state>(&self, item: &'state Value, index: usize) -> ForItem<'token, 'state> {
        ForItem {
            item_handle: self.item_var(),
            item,
            index_handle: self.index_var(),
            index,
        }
    }
}

impl<'token> Directive<'token> for ForDirective<'token> {
    fn value_type(&self) -> DirectiveValueType {
        DirectiveValueType::ForStatement
    }

    fn add_expr_token(&mut self, token: &'token ExprToken) {
        match self.state {
            ForDirectiveReceiving::IndexVar => {
                assert_matches!(token, ExprToken::Var(_));
                self.index_var = Some(token);
            }
            ForDirectiveReceiving::ItemVar => {
                assert_matches!(token, ExprToken::Var(_));
                self.item_var = Some(token);
            }
            ForDirectiveReceiving::IterExpr => self.expr_processor.add(token),
        }
    }
}

#[derive(Debug)]
pub enum ForDirectiveReceiving {
    IndexVar,
    ItemVar,
    IterExpr,
}

#[derive(Debug)]
pub struct ForItem<'token, 'state> {
    item_handle: &'token String,
    item: &'state Value,
    index_handle: Option<&'token String>,
    index: usize,
}

impl<'token, 'state> ForItem<'token, 'state> {
    pub fn to_value(&self) -> Value {
        if let Some(index_handle) = self.index_handle {
            json!({
                self.item_handle: self.item,
                index_handle: self.index
            })
        } else {
            json!({
                self.item_handle: self.item,
            })
        }
    }
}
