pub mod block;
pub(crate) mod infix;
mod item_builder;
pub(crate) mod postfix;
pub(crate) mod transformer;
pub(crate) mod tree;

use std::mem;
use crate::directive::Directive;
use crate::directive::for_directive::{ForDirective, Receiving};
use crate::error::ErrorType;
use crate::event_listener::EventListener;
use crate::function::Function;
use crate::tokenizer::token::{Kind, Token};
use crate::tree_builder::block::TreeItem;
use crate::tree_builder::item_builder::{AttrBuilder, BlockBuilder, PropBuilder, TreeItemBuilder};
use crate::tree_builder::tree::Tree;

pub struct TreeBuilder {
    items: Vec<TreeItem>,
    item_builders: Vec<TreeItemBuilder>,
    type_builder: Option<TypeBuilder>,
    for_component: bool,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            type_builder: None,
            for_component: false,
        }
    }

    pub fn for_component() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            type_builder: None,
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
                    let mut block_builder = self.item_builders.pop().expect("Should be set.");

                    self.build_active(&mut block_builder, token)?;

                    match self.item_builders.last_mut() {
                        Some(parent) => parent.add_child(block_builder),
                        None => self.items.push(block_builder.build()),
                    }
                }
                Kind::AttrIdentifier(id) => {
                    if self.type_builder.is_some() {
                        return Err(ErrorType::tree_builder(
                            "Unhandled type builder.".to_owned(),
                            token,
                        ));
                    }
                    self.type_builder = Some(TypeBuilder::Attr(AttrBuilder::new(id.to_owned())));
                }
                Kind::AttrColon => {}
                Kind::BlockItemSeparator => {
                    let mut block_builder = self.item_builders.pop().expect("Should be set.");

                    self.build_active(&mut block_builder, token)?;

                    self.item_builders.push(block_builder);
                }
                Kind::PropIdentifier(id) => {
                    self.type_builder = Some(TypeBuilder::Prop(PropBuilder::new(id)));
                }
                Kind::PropColon => {}
                Kind::ExprToken(expr_tok) => {
                    if let Some(type_builder) = self.type_builder.as_mut() {
                        match type_builder {
                            TypeBuilder::Attr(attr_builder) => {
                                attr_builder.infix.as_mut().unwrap().add(expr_tok);
                            }
                            TypeBuilder::Prop(prop_builder) => {
                                prop_builder.infix.as_mut().unwrap().add(expr_tok);
                            }
                            TypeBuilder::Directive(directive) => {
                                let mut option = Some(expr_tok);
                                if let Err(msg) = directive.process_expr_token(&mut option) {
                                    // If error occurred, reset kind into token for error handling.
                                    token.set_kind(Kind::ExprToken(option.take().unwrap()));
                                    return Err(ErrorType::tree_builder(msg, token));
                                }
                            }
                            TypeBuilder::Function(function) => {
                                let mut option = Some(expr_tok);
                                if let Err(msg) = function.process_expr_token(&mut option) {
                                    // If error occurred, reset kind into token for error handling.
                                    token.set_kind(Kind::ExprToken(option.take().unwrap()));
                                    return Err(ErrorType::tree_builder(msg, token));
                                }
                            }
                            TypeBuilder::Listener(_listener) => {}
                        }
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
                        self.type_builder = Some(TypeBuilder::Function(func))
                    } else {
                        return Err(ErrorType::tree_builder(
                            format!("Unknown function identifier \"@{id}(..)\"."),
                            token,
                        ));
                    }
                }
                Kind::FunctionParenthesisOpen => {}
                Kind::FunctionParenthesisClose => match self.type_builder.take() {
                    Some(TypeBuilder::Function(mut func)) => match self.item_builders.last_mut() {
                        Some(item_builder) => {
                            item_builder.add_child(TreeItemBuilder::Function(Some(func)));
                        }
                        None => {
                            func.build();
                            self.items.push(TreeItem::Function(func));
                        }
                    },
                    Some(_) => panic!("Unhandled builder."),
                    None => panic!("Should be set."),
                },
                Kind::FunctionArgSeparator => {}

                // Directives...
                Kind::DirectiveOpen => {}
                Kind::DirectiveClose => match self.type_builder.take() {
                    Some(TypeBuilder::Directive(directive)) => self
                        .item_builders
                        .last_mut()
                        .unwrap()
                        .add_directive(directive),
                    Some(_) => panic!("Unhandled builder."),
                    None => panic!("Should be set."),
                },
                Kind::DirectiveIdentifier(id) => {
                    self.type_builder = Some(TypeBuilder::Directive(Directive::from(id)));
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
                Kind::EventListenerClose => match self.type_builder.take() {
                    Some(TypeBuilder::Listener(listener)) => match self.item_builders.last_mut() {
                        Some(builder) => builder.add_listener(listener),
                        None => unreachable!(),
                    },
                    Some(_) => panic!("Unhandled builder."),
                    None => panic!("Should be set."),
                },
                Kind::EventListenerIdentifier(id) => {
                    self.type_builder = Some(TypeBuilder::Listener(EventListener::new(id)))
                }
                Kind::EventListenerColon => {}
                Kind::EventListenerHandlerIdentifier(id) => {
                    // todo change error msg to "only takes one argumenta as string"
                    match self.type_builder.as_mut() {
                        Some(TypeBuilder::Listener(listener)) => {
                            if let Err(msg) = listener.set_handler(id) {
                                return Err(ErrorType::tree_builder(msg.to_owned(), token));
                            }
                        }
                        Some(_) => panic!("Unhandled builder."),
                        None => panic!("Should be set."),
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

    fn build_active(
        &mut self,
        block_builder: &mut TreeItemBuilder,
        token: Token,
    ) -> Result<(), ErrorType> {
        match self.type_builder.take() {
            Some(TypeBuilder::Attr(mut attr_builder)) => {
                block_builder.add_attr(attr_builder.build());
            }
            Some(TypeBuilder::Prop(mut prop_builder)) => {
                block_builder.add_prop(prop_builder.build());
            }
            Some(_) => {
                return Err(ErrorType::tree_builder(
                    "Unhandled type builder.".to_owned(),
                    token,
                ));
            }
            None => {}
        };
        Ok(())
    }

    fn for_directive_mut(&mut self, token: Token) -> Result<&mut ForDirective, ErrorType> {
        match self.type_builder.as_mut() {
            Some(TypeBuilder::Directive(Directive::For(for_directive))) => Ok(for_directive),
            _ => Err(ErrorType::tree_builder(
                "For directive directive not set.".to_owned(),
                token,
            )),
        }
    }
}

enum TypeBuilder {
    Attr(AttrBuilder),
    Prop(PropBuilder),
    Directive(Directive),
    Function(Function),
    Listener(EventListener),
    // None,
}

// impl TypeBuilder {
//     fn take(&mut self) -> Self {
//         mem::replace(self, Self::None)
//     }
// }
