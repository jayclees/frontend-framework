use crate::error::ErrorType;
use crate::expression::ValueType;
use crate::expression::postfix::Postfix;
use crate::tokenizer::token::ExprToken;
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct ForDirective {
    index_var: Option<ExprToken>,
    item_var: ExprToken,
    iter_postfix: Postfix,
}

impl ForDirective {
    pub(crate) fn new(
        index_var: Option<ExprToken>,
        item_var: ExprToken,
        iter_postfix: Postfix,
    ) -> Self {
        Self {
            index_var,
            item_var,
            iter_postfix,
        }
    }

    pub fn evaluate<'state>(
        &self,
        states: &Vec<&'state Value>,
    ) -> Result<ValueType<'state>, ErrorType> {
        self.iter_postfix.evaluate(states)
    }

    pub fn item_var(&self) -> &String {
        match &self.item_var {
            ExprToken::Var(str) => str,
            _ => unreachable!(),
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
