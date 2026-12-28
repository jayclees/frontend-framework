pub(crate) mod infix;
pub(crate) mod postfix;

use crate::expression::postfix::{Postfix, query_display};
use crate::tokenizer::token::{ExprToken, Operator};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(super) struct MethodCall {
    identifier: String,
    args: Vec<Postfix>,
}

impl MethodCall {
    pub(super) fn new(id: String) -> Self {
        Self {
            identifier: id,
            args: vec![],
        }
    }

    pub(super) fn identifier(&self) -> &String {
        &self.identifier
    }

    pub(super) fn args_display(&self) -> String {
        self.args
            .iter()
            .map(|_| "<postfix_expr>".to_owned())
            .collect::<Vec<String>>()
            .join(", ")
    }
}

#[derive(Clone)]
pub(crate) enum Part {
    Operand(ExprToken),
    VarQuery(Vec<VarQueryPart>),
    ArrOperand(Vec<Postfix>),
    Operator(Operator),
}

impl std::fmt::Debug for Part {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Clean up tree debug dumps a bit.
        match self {
            Part::Operand(expr_tok) => write!(f, "{}", expr_tok.symbol()),
            Part::VarQuery(query) => write!(f, "{}", query_display(query)),
            Part::ArrOperand(arr) => arr.fmt(f),
            Part::Operator(op) => write!(f, "{}", op.symbol()),
        }
    }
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
pub(crate) enum Carrier<'state> {
    Reference(&'state Value),
    Owned(Value),
}

impl<'state> Clone for Carrier<'state> {
    fn clone(&self) -> Self {
        match self {
            Carrier::Reference(reference) => Carrier::Reference(reference),
            Carrier::Owned(_) => {
                panic!("Trying to clone value. Potential memory hog with big data.")
            }
        }
    }
}

impl<'state> Carrier<'state> {
    pub(crate) fn use_value<F, T>(&self, callback: F) -> T
    where
        F: FnOnce(&Value) -> T,
    {
        match self {
            Carrier::Reference(val) => callback(val),
            Carrier::Owned(val) => callback(val),
        }
    }

    pub(crate) fn into_owned(self) -> Value {
        match self {
            Carrier::Reference(val) => val.to_owned(),
            Carrier::Owned(val) => val,
        }
    }
}
