use crate::error::ErrorType;
use crate::expression::ValueType;
use crate::expression::infix::Infix;
use crate::expression::postfix::Postfix;
use crate::tokenizer::token::ExprToken;
use serde_json::{Value, json};
use std::assert_matches;

#[derive(Debug, Clone)]
pub struct ForDirective {
    state: Receiving,
    item_var: Option<ExprToken>,
    index_var: Option<ExprToken>,
    infix: Infix,
    iter_postfix: Option<Postfix>,
}

impl ForDirective {
    pub fn new() -> Self {
        Self {
            state: Receiving::ItemVar,
            item_var: None,
            index_var: None,
            infix: Infix::new(),
            iter_postfix: None,
        }
    }

    pub fn set_state(&mut self, state: Receiving) {
        self.state = state;
    }

    pub fn add_expr_token(&mut self, token: ExprToken) {
        match self.state {
            Receiving::IndexVar => {
                assert_matches!(token, ExprToken::Var(_));
                self.index_var = Some(token);
            }
            Receiving::ItemVar => {
                assert_matches!(token, ExprToken::Var(_));
                self.item_var = Some(token);
            }
            Receiving::IterExpr => {
                self.infix.process(token);
            }
        }
    }

    pub fn process_postfix(&mut self) {
        self.iter_postfix = Some(self.infix.convert());
    }

    pub fn evaluate<'state>(
        &self,
        states: &Vec<&'state Value>,
    ) -> Result<ValueType<'state>, ErrorType> {
        self.iter_postfix.as_ref().unwrap().evaluate(states)
    }

    pub fn item_var(&self) -> &String {
        match &self.item_var {
            Some(ExprToken::Var(str)) => str,
            _ => panic!("Should not be reached."),
        }
    }

    pub fn index_var(&self) -> Option<&String> {
        match &self.index_var {
            Some(ExprToken::Var(str)) => Some(str),
            None => None,
            _ => unimplemented!("Should be unreachable."),
        }
    }

    pub fn item(&self, index: usize, item: &Value) -> Value {
        if let Some(index_handle) = self.index_var() {
            json!({
                self.item_var(): item,
                index_handle: index
            })
        } else {
            json!({self.item_var(): item})
        }
    }

    pub fn loop_items<F>(&self, states: &Vec<&Value>, callback: F) -> Result<(), ErrorType>
    where
        F: FnMut(&Value) -> Result<(), ErrorType>,
    {
        self.evaluate(states)?.use_value(callback)
    }
}

#[derive(Debug, Clone)]
pub enum Receiving {
    IndexVar,
    ItemVar,
    IterExpr,
}
