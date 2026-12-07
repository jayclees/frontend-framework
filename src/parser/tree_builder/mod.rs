pub mod block;
pub(crate) mod infix;
pub(crate) mod postfix;
pub(crate) mod transformer;

use super::tokenizer::token::{ExprToken, Kind, Token};
use super::tree_builder::block::{AttrBuilder, TreeItemBuilder};
use crate::parser::tokenizer::directive::for_directive::Receiving;
use crate::parser::tokenizer::directive::{Directive, DirectiveEnum};
use crate::parser::tokenizer::function::Function;
use block::{Block, BlockBuilder};

pub struct TreeBuilder {
    items: Vec<TreeItem>,
    item_builders: Vec<TreeItemBuilder>,
    attr_builder: Option<AttrBuilder>,
    active_directive: Option<DirectiveEnum>,
    active_function: Option<Function>,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            attr_builder: None,
            active_directive: None,
            active_function: None,
        }
    }

    pub fn build(&mut self, tokens: Vec<Token>) -> Vec<TreeItem> {
        for mut token in tokens.into_iter() {
            match token.kind_mut().take().unwrap() {
                Kind::BlockIdentifier(id) => {
                    self.item_builders
                        .push(TreeItemBuilder::BlockBuilder(BlockBuilder::new(
                            id.to_owned(),
                        )))
                }
                Kind::LineComment(_) => {}
                Kind::BlockComment(_) => {}
                Kind::BlockOpen => {}
                Kind::BlockClose => {
                    let mut item_builder = self.item_builders.pop().expect("Should be set.");

                    if self.attr_builder.is_some() {
                        let mut builder = self.attr_builder.take().expect("Should be set.");
                        item_builder.add_attr(builder.build());
                    }
                    
                    match self.item_builders.last_mut() {
                        Some(parent) => {
                            parent.add_child(item_builder)
                        }
                        None => {
                            self.items.push(item_builder.build())
                        }
                    }

                    // match self.item_builders.last_mut() {
                    //     None => match item_builder {
                    //         TreeItemBuilder::BlockBuilder(mut block_builder) => {
                    //             let mut content: Vec<TreeItem> = vec![];
                    // 
                    //             for child in &mut block_builder.children() {
                    //                 content.push(child.build());
                    //             }
                    // 
                    //             self.items.push(TreeItem::Block(Block::new(
                    //                 std::mem::take(&mut block_builder.tag()),
                    //                 std::mem::take(&mut block_builder.attributes()),
                    //                 content,
                    //                 std::mem::take(&mut block_builder.directives()),
                    //             )));
                    //         }
                    //         TreeItemBuilder::Function(mut func_builder) => {
                    //             self.items.push(TreeItem::Function(func_builder.take().unwrap()))
                    //         }
                    //     },
                    //     Some(parent) => match item_builder {
                    //         TreeItemBuilder::BlockBuilder(_) => parent.add_child(item_builder),
                    //         TreeItemBuilder::Function(_) => unreachable!("should be..."),
                    //     },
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
                    let mut block_builder = self.item_builders.pop().expect("Should be set.");
                    let mut builder = self.attr_builder.take().expect("Should be set.");
                    block_builder.add_attr(builder.build());
                    self.item_builders.push(block_builder);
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
                                if let ExprToken::String(_) = expr_tok {
                                    text.replace(expr_tok.string_trimmed())
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Html(html) => {
                                if let ExprToken::String(_) = expr_tok {
                                    html.replace(expr_tok.string_trimmed())
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Yield(func) => {
                                if let ExprToken::String(_) = expr_tok {
                                    func.set_name(expr_tok.string_trimmed());
                                } else {
                                    panic!("Arg must be string.");
                                };
                            }
                            Function::Include(func) => {
                                if let ExprToken::String(_) = expr_tok {
                                    func.set_source(expr_tok.string_trimmed());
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
                    self.item_builders
                        .last_mut()
                        .expect("Should be set.")
                        .add_child(TreeItemBuilder::Function(Some(
                            self.active_function.take().expect("Should be set."),
                        )));
                }
                Kind::FunctionArgComma => {}

                // Directives...
                Kind::DirectiveOpen => {}
                Kind::DirectiveClose => {
                    // todo validate directives. some might be able to have duplicates, others not.
                    self.item_builders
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

        std::mem::take(&mut self.items)
    }
}

#[derive(Debug)]
pub(crate) enum TreeItem {
    Block(Block),
    Function(Function),
}
