pub(crate) mod infix;
pub(crate) mod postfix;

use crate::expression::infix::Infix;
use crate::expression::postfix::Postfix;
use crate::tokenizer::token::{ExprToken, Operator};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(super) struct MethodCall {
    identifier: String,
    args: Vec<Postfix>,
    arg_buffer: Option<Infix>,
}

impl MethodCall {
    pub(super) fn new(id: String) -> Self {
        Self {
            identifier: id,
            args: vec![],
            arg_buffer: Some(Infix::new()),
        }
    }

    pub(super) fn consume_buffer(&mut self) {
        if let Some(postfix) = self
            .arg_buffer
            .replace(Infix::new())
            .unwrap()
            .convert_conditional()
        {
            self.args.push(postfix);
        }
    }

    pub(super) fn identifier(&self) -> &String {
        &self.identifier
    }

    pub(super) fn args_display(&self) -> String {
        self.args
            .iter()
            .map(|arg| "(postfix_expr)".to_owned())
            .collect::<Vec<String>>()
            .join(", ")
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

impl VarQueryPart {
    pub(super) fn get_identifier(&self) -> &String {
        match self {
            VarQueryPart::Var(str) => str,
            _ => unreachable!(),
        }
    }
}

#[derive(Debug)]
pub(crate) enum ValueType<'state> {
    Reference(&'state Value),
    New(Value),
}
