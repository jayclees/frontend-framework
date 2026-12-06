pub mod block;
pub(crate) mod infix;
pub(crate) mod postfix;
mod tree;

use super::tokenizer::token::{ExprToken, Kind, Token};
use super::tree_builder::block::AttrBuilder;
use crate::parser::tokenizer::directive::for_directive::Receiving;
use crate::parser::tokenizer::directive::{Directive, DirectiveEnum};
use crate::parser::tokenizer::function::{Function, Yield};
use block::{Block, TreeItemBuilder};
use std::collections::HashMap;

pub struct TreeBuilder {
    // blocks: Vec<TreeItem>,
    block_builders: Vec<TreeItemBuilder>,
    attr_builder: Option<AttrBuilder>,
    active_directive: Option<DirectiveEnum>,
    active_function: Option<Function>,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            // blocks: vec![],
            block_builders: vec![],
            attr_builder: None,
            active_directive: None,
            active_function: None,
        }
    }

    pub fn build(&mut self, tokens: Vec<Token>) -> TreeBuilderResult {
        let mut extends: HashMap<String, Vec<TreeItem>> = HashMap::new();
        let mut default: Vec<TreeItem> = vec![];

        for mut token in tokens.into_iter() {
            match token.kind_mut().take().unwrap() {
                Kind::BlockIdentifier(id) => self
                    .block_builders
                    .push(TreeItemBuilder::new(id.to_owned())),
                Kind::LineComment(_) => {}
                Kind::BlockComment(_) => {}
                Kind::BlockOpen => {}
                Kind::BlockClose => {
                    let mut block_builder = self.block_builders.pop().expect("Should be set.");

                    if self.attr_builder.is_some() {
                        let mut builder = self.attr_builder.take().expect("Should be set.");
                        block_builder.add_attr(builder.build());
                    }

                    // todo validate directives. some might be able to have duplicates, others not.

                    if block_builder.section_directive().is_some()
                        && !block_builder.extends_directive().is_some()
                    {
                        let mut has_extends = false;
                        for builder in self.block_builders.iter().rev() {
                            if builder.extends_directive().is_some() {
                                has_extends = true;
                                break;
                            }
                        }
                        if !has_extends {
                            panic!(
                                "`section` directive must have accompanying `extends` directive."
                            )
                        }
                    }

                    if let Some(dir) = block_builder.section_directive() {
                        if let Some(vec) = extends.get_mut(dir.layout()) {
                            vec.push(block_builder.build())
                        } else {
                            extends.insert(dir.layout().to_owned(), vec![block_builder.build()]);
                        }
                    } else if let Some(parent) = self.block_builders.last_mut() {
                        parent.add_child(block_builder)
                    } else {
                        default.push(block_builder.build())
                    }

                    // match self.block_builders.last_mut() {
                    //     None => self.blocks.push(block_builder.build()),
                    //     Some(parent) => parent.add_child(block_builder),
                    // };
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
                    if let Some(directive) = self.active_directive.as_mut() {
                        match directive {
                            DirectiveEnum::If(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::ElseIf(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::Else(_) => panic!("Cannot add expression to else."),
                            DirectiveEnum::For(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::Extends(dir) => dir.add_expr_token(expr_tok),
                            DirectiveEnum::Section(dir) => dir.add_expr_token(expr_tok),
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
                            .add(expr_tok.clone());
                    }
                }

                // Functions...
                Kind::FunctionIdentifierSymbol => {}
                Kind::FunctionIdentifier(id) => self.active_function = Some(Function::from(id)),
                Kind::FunctionParenthesisOpen => {}
                Kind::FunctionParenthesisClose => {
                    let function = self.active_function.take().expect("Should be set.");

                    // match &function {
                    //     Function::Yield(func) => {}
                    //     Function::Text(str) => {}
                    //     Function::Html(str) => {}
                    //     Function::Include(func) => {}
                    // }

                    self.block_builders
                        .last_mut()
                        .expect("Should be set.")
                        .add_function(function);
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

        TreeBuilderResult::Done(default)
    }
}

#[derive(Debug)]
pub(crate) enum TreeBuilderResult {
    Done(Vec<TreeItem>),
    Extends {
        layout: String,
        sections: HashMap<String, Vec<TreeItem>>,
    },
}

pub(crate) struct Extends {
    layout: String,
    sections: HashMap<String, Vec<TreeItem>>,
}

#[derive(Debug)]
pub(crate) enum TreeItem {
    Block(Block),
    Yield(Yield),
}
