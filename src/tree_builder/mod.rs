pub mod block;
pub(crate) mod infix;
mod item_builder;
pub(crate) mod postfix;
pub(crate) mod transformer;
pub(crate) mod tree;

use crate::directive::Directive;
use crate::directive::for_directive::Receiving;
use crate::error::ErrorType;
use crate::function::Function;
use crate::tokenizer::event_listener::EventListener;
use crate::tokenizer::token::{ExprToken, Kind, Token};
use crate::tree_builder::block::TreeItem;
use crate::tree_builder::item_builder::{AttrBuilder, BlockBuilder, TreeItemBuilder};
use crate::tree_builder::tree::Tree;

pub struct TreeBuilder {
    items: Vec<TreeItem>,
    item_builders: Vec<TreeItemBuilder>,
    attr_builder: Option<AttrBuilder>,
    active_directive: Option<Directive>,
    active_function: Option<Function>,
    active_event_listener: Option<EventListener>,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            attr_builder: None,
            active_directive: None,
            active_function: None,
            active_event_listener: None,
        }
    }

    pub fn build(&mut self, tokens: Vec<Token>) -> Result<Tree, ErrorType> {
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
                        Some(parent) => parent.add_child(item_builder),
                        None => self.items.push(item_builder.build()),
                    }
                }
                Kind::AttrIdentifier(id) => {
                    if self.attr_builder.is_some() {
                        return Err(ErrorType::tree_builder(
                            "Attr builder should have been built and reset at this point."
                                .to_owned(),
                            token,
                        ));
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
                            Directive::If(dir) => dir.add_expr_token(expr_tok),
                            Directive::ElseIf(dir) => dir.add_expr_token(expr_tok),
                            Directive::Else(_) => {
                                return Err(ErrorType::tree_builder(
                                    "Cannot add expression to `else` directive.".to_owned(),
                                    token,
                                ));
                            }
                            Directive::For(dir) => dir.add_expr_token(expr_tok),
                            Directive::Section(dir) => dir.add_expr_token(expr_tok),
                            Directive::Slot(dir) => dir.add_expr_token(expr_tok),
                            Directive::Flat(_) => {
                                return Err(ErrorType::tree_builder(
                                    "Cannot add expression to `flat` directive".to_owned(),
                                    token,
                                ));
                            }
                            Directive::DummyMarker(dir) => dir.add_expr_token(expr_tok),
                            Directive::DummyString(dir) => dir.add_expr_token(expr_tok),
                        }
                    } else if let Some(function) = self.active_function.as_mut() {
                        match function {
                            Function::Text(text) => {
                                if let ExprToken::String(_) = expr_tok {
                                    text.replace(expr_tok.string_trimmed())
                                } else {
                                    return Err(ErrorType::tree_builder(
                                        "Arg must be string.".to_owned(),
                                        token,
                                    ));
                                };
                            }
                            Function::Raw(html) => {
                                if let ExprToken::String(_) = expr_tok {
                                    html.replace(expr_tok.string_trimmed())
                                } else {
                                    return Err(ErrorType::tree_builder(
                                        "Arg must be string.".to_owned(),
                                        token,
                                    ));
                                };
                            }
                            Function::Extend(func) => {
                                if let ExprToken::String(_) = expr_tok {
                                    func.set_layout(expr_tok.string_trimmed());
                                } else {
                                    return Err(ErrorType::tree_builder(
                                        "Arg must be string.".to_owned(),
                                        token,
                                    ));
                                };
                            }
                            Function::Yield(func) => {
                                if let ExprToken::String(_) = expr_tok {
                                    func.set_name(expr_tok.string_trimmed());
                                } else {
                                    return Err(ErrorType::tree_builder(
                                        "Arg must be string.".to_owned(),
                                        token,
                                    ));
                                };
                            }
                            Function::Slot(func) => {
                                if let ExprToken::String(_) = expr_tok {
                                    func.set_name(expr_tok.string_trimmed());
                                } else {
                                    return Err(ErrorType::tree_builder(
                                        "Arg must be string.".to_owned(),
                                        token,
                                    ));
                                };
                            }
                            Function::Include(func) => {
                                if let ExprToken::String(_) = expr_tok {
                                    func.set_source(expr_tok.string_trimmed());
                                } else {
                                    return Err(ErrorType::tree_builder(
                                        "Arg must be string.".to_owned(),
                                        token,
                                    ));
                                };
                            }
                        }
                    } else if let Some(_listener) = self.active_event_listener.as_mut() {
                        //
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

                // Functions...
                Kind::FunctionIdentifierSymbol => {}
                Kind::FunctionIdentifier(id) => {
                    if let Some(func) = Function::from(&id) {
                        self.active_function = Some(func)
                    } else {
                        return Err(ErrorType::tree_builder(
                            format!("Unknown function identifier \"@{id}(..)\"."),
                            token
                        ));
                    }
                }
                Kind::FunctionParenthesisOpen => {}
                Kind::FunctionParenthesisClose => {
                    if let Some(builder) = self.item_builders.last_mut() {
                        builder.add_child(TreeItemBuilder::Function(Some(
                            self.active_function.take().expect("Should be set."),
                        )));
                    } else {
                        self.items.push(TreeItem::Function(
                            self.active_function.take().expect("Should be set."),
                        ))
                    }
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
                    self.active_directive = Some(Directive::from(id));
                }
                Kind::DirectiveColon => {}
                Kind::DirectiveValue(_) => {}

                // For directive...
                Kind::ForDirectiveParenthesisOpen => {
                    if let Some(Directive::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::IndexVar);
                    } else {
                        return Err(ErrorType::tree_builder(
                            "Active directive should be set.".to_owned(),
                            token,
                        ));
                    }
                }
                Kind::ForDirectiveParenthesisClose => {}
                Kind::ForDirectiveInKeyword => {
                    if let Some(Directive::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::IterExpr);
                    } else {
                        return Err(ErrorType::tree_builder(
                            "Active directive should be set.".to_owned(),
                            token,
                        ));
                    }
                }
                Kind::ForDirectiveIndexComma => {
                    if let Some(Directive::For(directive)) = self.active_directive.as_mut() {
                        directive.set_state(Receiving::ItemVar);
                    } else {
                        return Err(ErrorType::tree_builder(
                            "Active directive should be set.".to_owned(),
                            token,
                        ));
                    }
                }

                // Event listeners...
                Kind::EventListenerOpen => {}
                Kind::EventListenerClose => match self.item_builders.last_mut() {
                    Some(builder) => {
                        builder.add_listener(self.active_event_listener.take().unwrap())
                    }
                    None => unreachable!(),
                },
                Kind::EventListenerIdentifier(id) => {
                    self.active_event_listener = Some(EventListener::new(id))
                }
                Kind::EventListenerColon => {}
                Kind::EventListenerHandler(id) => self
                    .active_event_listener
                    .as_mut()
                    .expect("Should be set")
                    .set_handler(id),

                // JavaScript...
                Kind::JavaScriptSectionSeparator => {}
                Kind::JavaScript(_) => {}
            }
        }

        Ok(Tree::new(std::mem::take(&mut self.items)))
    }
}
