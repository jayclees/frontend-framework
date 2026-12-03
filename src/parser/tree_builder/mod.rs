pub mod block;
pub(crate) mod infix;
pub(crate) mod postfix;

use super::tokenizer::token::{ExprToken, Kind, Token};
use super::tree_builder::block::AttrBuilder;
use crate::parser::tokenizer::directive::for_directive::Receiving;
use crate::parser::tokenizer::directive::{Directive, DirectiveEnum};
use crate::parser::tokenizer::function::Function;
use block::{Block, BlockBuilder};
use serde_json::{Number, Value};

pub struct TreeBuilder {
    blocks: Vec<Block>,
    block_builders: Vec<BlockBuilder>,
    attr_builder: Option<AttrBuilder>,
    active_directive: Option<DirectiveEnum>,
    active_function: Option<Function>,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            blocks: vec![],
            block_builders: vec![],
            attr_builder: None,
            active_directive: None,
            active_function: None,
        }
    }

    pub fn build(&mut self, tokens: Vec<Token>) -> Vec<Block> {
        for token in tokens.into_iter() {
            match token.kind() {
                Kind::BlockIdentifier(id) => {
                    self.block_builders.push(BlockBuilder::new(id.to_owned()))
                }
                Kind::LineComment(_) => {}
                Kind::BlockComment(_) => {}
                Kind::BlockOpen => {}
                Kind::BlockClose => {
                    let mut block_builder = self.block_builders.pop().expect("Should be set.");

                    if self.attr_builder.is_some() {
                        let mut builder = self.attr_builder.take().expect("Should be set.");
                        block_builder.add_attr(builder.build());
                    }

                    match self.block_builders.last_mut() {
                        None => self.blocks.push(block_builder.build()),
                        Some(parent) => parent.add_child(block_builder),
                    };
                }
                Kind::AttrIdentifier(id) => {
                    if self.attr_builder.is_some() {
                        panic!("Attr builder should have been built and reset at this point.")
                    }

                    self.attr_builder = Some(AttrBuilder::new(id.to_owned()));
                }
                Kind::AttrColon => {}
                Kind::AttrSeparator => {
                    let mut block_builder = self.block_builders.pop().expect("Should be set.");
                    let mut builder = self.attr_builder.take().expect("Should be set.");
                    block_builder.add_attr(builder.build());
                    self.block_builders.push(block_builder);
                }
                Kind::ExprToken(expr_tok) => {
                    // todo figure out way to avoid cloning here
                    // possibly use option in Kind::ExprToken and take it.
                    if let Some(directive) = self.active_directive.as_mut() {
                        match directive {
                            DirectiveEnum::If(dir) => dir.add_expr_token(expr_tok.clone()),
                            DirectiveEnum::ElseIf(dir) => dir.add_expr_token(expr_tok.clone()),
                            DirectiveEnum::Else(_) => panic!("Cannot add expression to else."),
                            DirectiveEnum::For(dir) => dir.add_expr_token(expr_tok.clone()),
                            DirectiveEnum::Extends(dir) => dir.add_expr_token(expr_tok.clone()),
                            DirectiveEnum::Section(dir) => dir.add_expr_token(expr_tok.clone()),
                            DirectiveEnum::DummyMarker(dir) => dir.add_expr_token(expr_tok.clone()),
                            DirectiveEnum::DummyString(dir) => dir.add_expr_token(expr_tok.clone()),
                        }
                    } else if let Some(function) = self.active_function.as_mut() {
                        match function {
                            Function::Text(text) => {
                                if let ExprToken::String(str) = expr_tok {
                                    text.replace(str.to_owned())
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Html(html) => {
                                if let ExprToken::String(str) = expr_tok {
                                    html.replace(str.to_owned())
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Yield(func) => {
                                if let ExprToken::String(str) = expr_tok {
                                    func.set_name(str.to_owned());
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Include(func) => {
                                if let ExprToken::String(str) = expr_tok {
                                    func.set_source(str.to_owned());
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                        }
                    } else {
                        self.attr_builder
                            .as_mut()
                            .expect("Should be set.")
                            .infix
                            .as_mut()
                            .unwrap()
                            .add(expr_tok.clone());
                    }
                }

                // Functions...
                Kind::FunctionIdentifierSymbol => {}
                Kind::FunctionIdentifier(id) => {
                    self.active_function = Some(Function::from(id))
                }
                Kind::FunctionParenthesisOpen => {}
                Kind::FunctionParenthesisClose => {
                    self.block_builders
                        .last_mut()
                        .expect("Should be set.")
                        .add_function(self.active_function.take().expect("Should be set."));
                }
                Kind::FunctionArgComma => {}

                // Directives...
                Kind::DirectiveOpen => {}
                Kind::DirectiveClose => {
                    // todo validate directives. some might be able to have duplicates, others not.
                    self.block_builders
                        .last_mut()
                        .unwrap()
                        .add_directive(self.active_directive.take().unwrap())
                }
                Kind::DirectiveIdentifier(id) => {
                    self.active_directive = Some(DirectiveEnum::from(id));
                }
                Kind::DirectiveColon => {}
                Kind::DirectiveValue(_) => {}

                // For directive...
                Kind::ForDirectiveParenthesisOpen => {
                    if let Some(DirectiveEnum::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::IndexVar);
                    } else {
                        panic!("Active directive should be set.")
                    }
                }
                Kind::ForDirectiveParenthesisClose => {}
                Kind::ForDirectiveInKeyword => {
                    if let Some(DirectiveEnum::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::IterExpr);
                    } else {
                        panic!("Active directive should be set.")
                    }
                }
                Kind::ForDirectiveIndexComma => {
                    if let Some(DirectiveEnum::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::ItemVar);
                    } else {
                        panic!("Active directive should be set.")
                    }
                }

                // Event listeners...
                Kind::EventListenerOpen => {}
                Kind::EventListenerClose => {}
                Kind::EventListenerIdentifier(_) => {}
                Kind::EventListenerColon => {}
                Kind::EventListenerHandler(_) => {}
            }
        }

        std::mem::take(&mut self.blocks)
    }
}

pub fn value_as_string(value: Value) -> String {
    match value {
        Value::String(s) => s.to_owned(),
        Value::Number(n) => n.to_string(),
        Value::Null => "null".to_string(),
        Value::Bool(bool) => bool.to_string(),
        Value::Array(_) => unimplemented!(),
        Value::Object(_) => unimplemented!(),
    }
}

pub(super) fn value_as_bool(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(bool) => *bool,
        Value::Number(n) => !n.eq(&Number::from_u128(0).unwrap()),
        Value::String(_) => panic!("String evaluation as boolean not supported."),
        Value::Array(_) => panic!("Array evaluation as boolean not supported."),
        Value::Object(_) => panic!("Object evaluation as boolean not supported."),
    }
}
