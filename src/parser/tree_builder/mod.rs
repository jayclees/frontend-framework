pub mod block;
pub(crate) mod infix;
pub(crate) mod postfix;

use super::tokenizer::token::{ExprToken, Token, TokenType};
use super::tree_builder::block::AttrBuilder;
use crate::parser::tokenizer::directive::for_directive::Receiving;
use crate::parser::tokenizer::directive::{Directive, DirectiveEnum};
use crate::parser::tokenizer::function::Function;
use block::{Block, BlockBuilder};
use serde_json::{Number, Value};

pub struct TreeBuilder<'token> {
    blocks: Vec<Block<'token>>,
    block_builders: Vec<BlockBuilder<'token>>,
    attr_builder: Option<AttrBuilder<'token>>,
    active_directive: Option<DirectiveEnum<'token>>,
    active_function: Option<Function<'token>>,
}

impl<'token> TreeBuilder<'token> {
    pub fn new() -> TreeBuilder<'token> {
        TreeBuilder {
            blocks: vec![],
            block_builders: vec![],
            attr_builder: None,
            active_directive: None,
            active_function: None,
        }
    }

    pub fn build(&mut self, tokens: &'token Vec<Token>) -> Vec<Block<'token>> {
        for token in tokens {
            match token.r#type() {
                TokenType::BlockIdentifier(id) => {
                    self.block_builders.push(BlockBuilder::new(id.to_owned()))
                }
                TokenType::LineComment(_) => {}
                TokenType::BlockComment(_) => {}
                TokenType::BlockOpen => {}
                TokenType::BlockClose => {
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
                TokenType::AttrIdentifier(id) => {
                    if self.attr_builder.is_some() {
                        panic!("Attr builder should have been built and reset at this point.")
                    }

                    self.attr_builder = Some(AttrBuilder::new(id.to_owned()));
                }
                TokenType::AttrColon => {}
                TokenType::AttrSeparator => {
                    let mut block_builder = self.block_builders.pop().expect("Should be set.");
                    let mut builder = self.attr_builder.take().expect("Should be set.");
                    block_builder.add_attr(builder.build());
                    self.block_builders.push(block_builder);
                }
                TokenType::ExprToken(expr_tok) => {
                    if let Some(directive) = self.active_directive.as_mut() {
                        match directive {
                            DirectiveEnum::If(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::ElseIf(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::Else(_) => panic!("Cannot add expression to else."),
                            DirectiveEnum::For(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::Extends(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::DummyMarker(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::DummyString(dir) => dir.add_expr_token(expr_tok),
                        }
                    } else if let Some(function) = self.active_function.as_mut() {
                        match function {
                            Function::Text(text) => {
                                if let ExprToken::String(str) = expr_tok {
                                    text.replace(str)
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Html(html) => {
                                if let ExprToken::String(str) = expr_tok {
                                    html.replace(str)
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Yield(func) => {
                                if let ExprToken::String(str) = expr_tok {
                                    func.set_name(str);
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Include(func) => {
                                if let ExprToken::String(str) = expr_tok {
                                    func.set_source(str);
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
                            .add(expr_tok);
                    }
                }

                // Functions
                TokenType::FunctionIdentifierSymbol => {}
                TokenType::FunctionIdentifier(id) => {
                    self.active_function = Some(Function::from(id))
                }
                TokenType::FunctionParenthesisOpen => {}
                TokenType::FunctionParenthesisClose => {
                    self.block_builders
                        .last_mut()
                        .expect("Should be set.")
                        .add_function(self.active_function.take().expect("Should be set."));
                }
                TokenType::FunctionArgComma => {}

                // Directives...
                TokenType::DirectiveOpen => {}
                TokenType::DirectiveClose => {
                    // todo validate directives. some might be able to have duplicates, others not.
                    self.block_builders
                        .last_mut()
                        .unwrap()
                        .add_directive(self.active_directive.take().unwrap())
                }
                TokenType::DirectiveIdentifier(id) => {
                    self.active_directive = Some(DirectiveEnum::from(id));
                }
                TokenType::DirectiveColon => {}
                TokenType::DirectiveValue(_) => {}

                // For directive...
                TokenType::ForDirectiveParenthesisOpen => {
                    if let Some(DirectiveEnum::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::IndexVar);
                    } else {
                        panic!("Active directive should be set.")
                    }
                }
                TokenType::ForDirectiveParenthesisClose => {}
                TokenType::ForDirectiveInKeyword => {
                    if let Some(DirectiveEnum::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::IterExpr);
                    } else {
                        panic!("Active directive should be set.")
                    }
                }
                TokenType::ForDirectiveIndexComma => {
                    if let Some(DirectiveEnum::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::ItemVar);
                    } else {
                        panic!("Active directive should be set.")
                    }
                }

                // Event listeners...
                TokenType::EventListenerOpen => {}
                TokenType::EventListenerClose => {}
                TokenType::EventListenerIdentifier(_) => {}
                TokenType::EventListenerColon => {}
                TokenType::EventListenerHandler(_) => {}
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
