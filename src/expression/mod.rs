pub(crate) mod infix;
pub(crate) mod postfix;

use crate::expression::infix::Infix;
use crate::expression::postfix::Postfix;
use crate::tokenizer::token::{ExprToken, Operator};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) struct MethodCall {
    identifier: String,
    args: Vec<Postfix>,
    arg_buffer: Option<Infix>,
}

impl MethodCall {
    pub(crate) fn identifier(&self) -> &String {
        &self.identifier
    }

    pub(crate) fn _args_display(&self) -> String {
        let str = String::new();
        for vec in &self.args {
            // todo
        }
        str
    }
}

#[derive(Debug, Clone)]
pub(crate) enum Part {
    Operand(ExprToken),
    VarQuery(Vec<VarQueryPart>),
    ArrOperand(Vec<Postfix>),
    Operator(Operator),
}

#[derive(Debug, Clone)]
pub(crate) enum VarQueryPart {
    Var(String),
    MethodCall(MethodCall),
}

#[derive(Debug)]
pub(crate) enum ValueType<'state> {
    Reference(&'state Value),
    New(Value),
}
