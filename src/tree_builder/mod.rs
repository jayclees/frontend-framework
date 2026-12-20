pub mod block;
pub(crate) mod infix;
mod item_builder;
pub(crate) mod postfix;
pub(crate) mod transformer;
pub(crate) mod tree;

use crate::config::Config;
use crate::directive::Directive;
use crate::directive::for_directive::{ForDirective, Receiving};
use crate::error::ErrorType;
use crate::function::{Function, PropsFunction};
use crate::tokenizer::event_listener::EventListener;
use crate::tokenizer::token::{Kind, Token};
use crate::tree_builder::block::TreeItem;
use crate::tree_builder::item_builder::{AttrBuilder, BlockBuilder, PropBuilder, TreeItemBuilder};
use crate::tree_builder::tree::Tree;

pub struct TreeBuilder {
    items: Vec<TreeItem>,
    item_builders: Vec<TreeItemBuilder>,
    attr_builder: Option<AttrBuilder>,
    prop_builder: Option<PropBuilder>,
    active_directive: Option<Directive>,
    active_function: Option<Function>,
    active_event_listener: Option<EventListener>,
    for_component: bool,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            attr_builder: None,
            prop_builder: None,
            active_directive: None,
            active_function: None,
            active_event_listener: None,
            for_component: false,
        }
    }

    pub fn for_component() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            attr_builder: None,
            prop_builder: None,
            active_directive: None,
            active_function: None,
            active_event_listener: None,
            for_component: true,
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

                    if let Some(mut attr_builder) = self.attr_builder.take() {
                        item_builder.add_attr(attr_builder.build());
                    } else if let Some(mut prop_builder) = self.prop_builder.take() {
                        item_builder.add_prop(prop_builder.build());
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
                Kind::BlockItemSeparator => {
                    let mut block_builder = self.item_builders.pop().expect("Should be set.");

                    if let Some(mut prop_builder) = self.prop_builder.take() {
                        block_builder.add_prop(prop_builder.build());
                    } else if let Some(mut attr_builder) = self.attr_builder.take() {
                        block_builder.add_attr(attr_builder.build());
                    }

                    // let mut builder = self.attr_builder.take().expect("Should be set.");
                    self.item_builders.push(block_builder);
                }
                Kind::PropIdentifier(id) => {
                    self.prop_builder = Some(PropBuilder::new(id));
                }
                Kind::PropColon => {}
                Kind::ExprToken(expr_tok) => {
                    // todo refactor this into a TypeBuilder enum since
                    // todo only one of these can be active at a time.
                    if let Some(directive) = self.active_directive.as_mut() {
                        let mut option = Some(expr_tok);
                        if let Err(msg) = directive.process_expr_token(&mut option) {
                            // If error occurred, reset kind into token for error handling.
                            token.set_kind(Kind::ExprToken(option.take().unwrap()));
                            return Err(ErrorType::tree_builder(msg, token));
                        }
                    } else if let Some(function) = self.active_function.as_mut() {
                        let mut option = Some(expr_tok);
                        if let Err(msg) = function.process_expr_token(&mut option) {
                            // If error occurred, reset kind into token for error handling.
                            token.set_kind(Kind::ExprToken(option.take().unwrap()));
                            return Err(ErrorType::tree_builder(msg, token));
                        }
                    } else if let Some(_listener) = self.active_event_listener.as_mut() {
                        //
                    } else if let Some(prop_builder) = self.prop_builder.as_mut() {
                        prop_builder.infix.as_mut().unwrap().add(expr_tok);
                    } else if let Some(attr_builder) = self.attr_builder.as_mut() {
                        attr_builder.infix.as_mut().unwrap().add(expr_tok);
                    }
                }

                // Functions...
                Kind::FunctionIdentifierSymbol => {}
                Kind::FunctionIdentifier(id) => {
                    if let Some(func) = Function::from(&id) {
                        if let Function::Props(_) = func {
                            if self
                                .item_builders
                                .iter()
                                .filter(|i| matches!(i, TreeItemBuilder::BlockBuilder(_)))
                                .count()
                                > 0
                            {
                                return Err(ErrorType::tree_builder(
                                    "Props function must be declared before blocks.".to_owned(),
                                    token,
                                ));
                            }
                            if !self.for_component {
                                return Err(ErrorType::tree_builder(
                                    "Props function can only be declared for components."
                                        .to_owned(),
                                    token,
                                ));
                            }
                        }
                        self.active_function = Some(func)
                    } else {
                        return Err(ErrorType::tree_builder(
                            format!("Unknown function identifier \"@{id}(..)\"."),
                            token,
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
                        self.items.push(TreeItem::Function({
                            let mut function = self.active_function.take().expect("Should be set.");
                            function.build();
                            function
                        }))
                    }
                }
                Kind::FunctionArgSeparator => {}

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
                    self.for_directive_mut(token)?
                        .set_state(Receiving::IndexVar);
                }
                Kind::ForDirectiveParenthesisClose => {}
                Kind::ForDirectiveInKeyword => {
                    self.for_directive_mut(token)?
                        .set_state(Receiving::IterExpr);
                }
                Kind::ForDirectiveIndexComma => {
                    self.for_directive_mut(token)?.set_state(Receiving::ItemVar);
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
                Kind::EventListenerHandlerIdentifier(id) => {
                    // todo change error msg to "only takes one argumenta as string"
                    let event_listener =
                        self.active_event_listener.as_mut().expect("Should be set");
                    if let Err(msg) = event_listener.set_handler(id) {
                        return Err(ErrorType::tree_builder(msg.to_owned(), token));
                    }
                }
                Kind::EventListenerHandlerOpen => {}
                Kind::EventListenerHandlerArgSeparator => {}
                Kind::EventListenerHandlerClose => {}

                // JavaScript...
                Kind::JavaScriptSectionSeparator => {}
                Kind::JavaScript(_) => {}
            }
        }

        Ok(Tree::new(std::mem::take(&mut self.items)))
    }

    fn for_directive_mut(&mut self, token: Token) -> Result<&mut ForDirective, ErrorType> {
        if let Some(Directive::For(for_directive)) = self.active_directive.as_mut() {
            Ok(for_directive)
        } else {
            Err(ErrorType::tree_builder(
                "For directive directive not set.".to_owned(),
                token,
            ))
        }
    }
}
