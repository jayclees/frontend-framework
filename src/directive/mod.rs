pub mod else_if_directive;
pub mod for_directive;
pub mod if_directive;

use crate::error::ErrorType;
use crate::expression::postfix::Postfix;
use crate::helper::value_as_bool;
use else_if_directive::ElseIfDirective;
use for_directive::ForDirective;
use if_directive::IfDirective;
use serde_json::Value;
use std::fmt::Debug;
use crate::expression::Carrier;

#[derive(Debug, Clone)]
pub(crate) enum Directive {
    If(IfDirective),
    ElseIf(ElseIfDirective),
    Else,
    For(ForDirective),
    Section(String),
    Slot(String),
    Flat,
    DummyMarker,
    DummyString(String),
}

pub(crate) enum DirectiveValueType {
    Expression,
    String,
    ForStatement,
    None,
}

fn evaluate_is_true(postfix_processor: &Postfix, states: &Vec<&Carrier>) -> Result<bool, ErrorType> {
    postfix_processor
        .evaluate(states)?
        .use_value(|val| Ok(value_as_bool(val)))
}
