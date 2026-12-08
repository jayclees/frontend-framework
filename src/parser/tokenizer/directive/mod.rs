pub mod dummy_marker_directive;
pub mod dummy_string_directive;
pub mod else_directive;
pub mod else_if_directive;
pub mod extends_directive;
pub mod for_directive;
pub mod if_directive;
pub mod slot_directive;

use crate::helper::value_as_bool;
use crate::parser::tokenizer::directive::extends_directive::SectionDirective;
use crate::parser::tokenizer::directive::slot_directive::SlotDirective;
use crate::parser::tokenizer::token::ExprToken;
use crate::parser::tree_builder::infix::Infix;
use crate::parser::tree_builder::postfix::{Postfix, ValueType};
use dummy_marker_directive::DummyMarkerDirective;
use dummy_string_directive::DummyStringDirective;
use else_directive::ElseDirective;
use else_if_directive::ElseIfDirective;
use extends_directive::ExtendsDirective;
use for_directive::ForDirective;
use if_directive::IfDirective;
use serde_json::Value;
use std::fmt::Debug;

#[derive(Debug)]
pub(crate) enum DirectiveEnum {
    If(IfDirective),
    ElseIf(ElseIfDirective),
    Else(ElseDirective),
    For(ForDirective),
    Extends(ExtendsDirective),
    Section(SectionDirective),
    Slot(SlotDirective),
    DummyMarker(DummyMarkerDirective),
    DummyString(DummyStringDirective),
}

impl DirectiveEnum {
    pub fn from(id: String) -> Self {
        match id.as_ref() {
            "if" => Self::If(IfDirective::new()),
            "elseif" => Self::ElseIf(ElseIfDirective::new()),
            "else" => Self::Else(ElseDirective::new()),
            "for" => Self::For(ForDirective::new()),
            "extends" => Self::Extends(ExtendsDirective::new()),
            "section" => Self::Section(SectionDirective::new()),
            "slot" => Self::Slot(SlotDirective::new()),
            "dummymarker" => Self::DummyMarker(DummyMarkerDirective::new()),
            "dummystring" => Self::DummyString(DummyStringDirective::new()),
            _ => todo!("Allow custom directives?"),
        }
    }

    pub fn value_type(&self) -> DirectiveValueType {
        match self {
            DirectiveEnum::If(_) => DirectiveValueType::Expression,
            DirectiveEnum::ElseIf(_) => DirectiveValueType::Expression,
            DirectiveEnum::Else(_) => DirectiveValueType::None,
            DirectiveEnum::For(_) => DirectiveValueType::ForStatement,
            DirectiveEnum::Extends(_) => DirectiveValueType::String,
            DirectiveEnum::Section(_) => DirectiveValueType::String,
            DirectiveEnum::Slot(_) => DirectiveValueType::String,
            DirectiveEnum::DummyMarker(_) => DirectiveValueType::None,
            DirectiveEnum::DummyString(_) => DirectiveValueType::String,
        }
    }
}

pub trait Directive: Debug {
    fn add_expr_token(&mut self, token: ExprToken);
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

fn evaluate_is_true(postfix_processor: &Postfix, states: &Vec<&Value>) -> bool {
    match postfix_processor.evaluate(states) {
        ValueType::Reference(val) => value_as_bool(val),
        ValueType::New(val) => value_as_bool(&val),
    }
}
