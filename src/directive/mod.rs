pub mod dummy_marker_directive;
pub mod dummy_string_directive;
pub mod else_directive;
pub mod else_if_directive;
pub mod flat_directive;
pub mod for_directive;
pub mod if_directive;
pub mod section_directive;
pub mod slot_directive;

use crate::directive::flat_directive::FlatDirective;
use crate::directive::section_directive::SectionDirective;
use crate::directive::slot_directive::SlotDirective;
use crate::error::ErrorType;
use crate::expression::infix::Infix;
use crate::expression::postfix::Postfix;
use crate::helper::value_as_bool;
use crate::tokenizer::token::ExprToken;
use dummy_marker_directive::DummyMarkerDirective;
use dummy_string_directive::DummyStringDirective;
use else_directive::ElseDirective;
use else_if_directive::ElseIfDirective;
use for_directive::ForDirective;
use if_directive::IfDirective;
use serde_json::Value;
use std::fmt::Debug;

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

fn add_expr_token(infix: &mut Infix, token: ExprToken) {
    infix.process(token);
}

fn set_string(string: &mut Option<String>, token: ExprToken) {
    if string.is_some() {
        panic!("Layout already set for `extends` directive.")
    }

    string.replace(token.string_trimmed());
}

fn evaluate_is_true(postfix_processor: &Postfix, states: &Vec<&Value>) -> Result<bool, ErrorType> {
    postfix_processor
        .evaluate(states)?
        .use_value(|val| Ok(value_as_bool(val)))
}
