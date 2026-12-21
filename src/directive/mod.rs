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
use crate::helper::value_as_bool;
use crate::tokenizer::token::ExprToken;
use crate::tree_builder::infix::Infix;
use crate::tree_builder::postfix::{Postfix, ValueType};
use dummy_marker_directive::DummyMarkerDirective;
use dummy_string_directive::DummyStringDirective;
use else_directive::ElseDirective;
use else_if_directive::ElseIfDirective;
use for_directive::ForDirective;
use if_directive::IfDirective;
use serde::Serialize;
use serde_json::Value;
use std::fmt::Debug;

#[derive(Debug, Clone)]
pub(crate) enum Directive {
    If(IfDirective),
    ElseIf(ElseIfDirective),
    Else(ElseDirective),
    For(ForDirective),
    Section(SectionDirective),
    Slot(SlotDirective),
    Flat(FlatDirective),
    DummyMarker(DummyMarkerDirective),
    DummyString(DummyStringDirective),
}

impl Directive {
    pub fn from(id: String) -> Self {
        match id.as_ref() {
            "if" => Self::If(IfDirective::new()),
            "elseif" => Self::ElseIf(ElseIfDirective::new()),
            "else" => Self::Else(ElseDirective::new()),
            "for" => Self::For(ForDirective::new()),
            "section" => Self::Section(SectionDirective::new()),
            "slot" => Self::Slot(SlotDirective::new()),
            "flat" => Self::Flat(FlatDirective::new()),
            "dummymarker" => Self::DummyMarker(DummyMarkerDirective::new()),
            "dummystring" => Self::DummyString(DummyStringDirective::new()),
            _ => todo!("Allow custom directives?"),
        }
    }

    pub fn value_type(&self) -> DirectiveValueType {
        match self {
            Directive::If(_) => DirectiveValueType::Expression,
            Directive::ElseIf(_) => DirectiveValueType::Expression,
            Directive::Else(_) => DirectiveValueType::None,
            Directive::For(_) => DirectiveValueType::ForStatement,
            Directive::Section(_) => DirectiveValueType::String,
            Directive::Slot(_) => DirectiveValueType::String,
            Directive::DummyMarker(_) => DirectiveValueType::None,
            Directive::DummyString(_) => DirectiveValueType::String,
            Directive::Flat(_) => DirectiveValueType::None,
        }
    }

    pub(crate) fn process_expr_token(
        &mut self,
        expr_tok: &mut Option<ExprToken>,
    ) -> Result<(), String> {
        match self {
            Directive::If(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
            Directive::ElseIf(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
            Directive::Else(_) => {
                return Err("Cannot add expression to `else` directive.".to_owned());
            }
            Directive::For(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
            Directive::Section(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
            Directive::Slot(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
            Directive::Flat(_) => {
                return Err("Cannot add expression to `flat` directive".to_owned());
            }
            Directive::DummyMarker(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
            Directive::DummyString(dir) => dir.add_expr_token(expr_tok.take().unwrap()),
        }

        Ok(())
    }
}

pub(crate) enum DirectiveValueType {
    Expression,
    String,
    ForStatement,
    None,
}

fn add_expr_token(infix: &mut Infix, token: ExprToken) {
    infix.add(token);
}

fn set_string(string: &mut Option<String>, token: ExprToken) {
    if string.is_some() {
        panic!("Layout already set for `extends` directive.")
    }

    string.replace(token.string_trimmed());
}

fn evaluate_is_true(postfix_processor: &Postfix, states: &Vec<&Value>) -> Result<bool, ErrorType> {
    match postfix_processor.evaluate(states)? {
        ValueType::Reference(val) => Ok(value_as_bool(val)),
        ValueType::New(val) => Ok(value_as_bool(&val)),
    }
}
