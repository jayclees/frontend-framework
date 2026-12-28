use crate::error::ErrorType;
use crate::expression::Carrier;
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
        states: &'state Vec<&Carrier<'state>>,
    ) -> Result<Carrier<'state>, ErrorType> {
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

    pub fn item<'state>(&self, index: usize, item: &Value) -> Carrier<'state> {
        let val = if let Some(index_handle) = self.index_var() {
            json!({
                self.item_var(): item,
                index_handle: index,
            })
        } else {
            json!({self.item_var(): item})
        };
        Carrier::Owned(val)
    }

    pub fn loop_items<'state, F, T>(
        &self,
        states: &Vec<&Carrier<'state>>,
        mut callback: F,
    ) -> Result<Option<T>, ErrorType>
    where
        F: FnMut(usize, &Value) -> Result<Option<T>, ErrorType>,
    {
        self.evaluate(states)?.use_value(|val| match val {
            Value::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    let option = callback(i, item)?;
                    if option.is_some() {
                        return Ok(option);
                    }
                }
                Ok(None)
            }
            Value::Null => Ok(None),
            _ => Err(ErrorType::expression(format!(
                "Expected array, found \"{val}\"."
            ))),
        })
    }

    // pub fn collect_items(&self, states: &Vec<&Value>) -> Result<Vec<&Value>, ErrorType> {
    //     let mut t = vec![];
    //     self.evaluate(states)?.use_value(|val| match val {
    //         Value::Array(items) => {
    //
    //         }
    //         _ => Err(ErrorType::expression(format!(
    //             "Expected array, found \"{val}\"."
    //         ))),
    //     });
    //     Ok(t)
    // }
}
