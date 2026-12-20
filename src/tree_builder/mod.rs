pub mod block;
pub(crate) mod infix;
mod item_builder;
pub(crate) mod postfix;
pub(crate) mod transformer;
pub(crate) mod tree;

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
    type_builder: TypeBuilder,
    for_component: bool,
}

impl TreeBuilder {
    pub fn new() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            type_builder: TypeBuilder::None,
            for_component: false,
        }
    }

    pub fn for_component() -> TreeBuilder {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            type_builder: TypeBuilder::None,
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

                // Block...
                Kind::BlockComment(_) => {}
                Kind::BlockOpen => {}
                Kind::BlockClose => {
                    let mut block_builder = self.item_builders.pop().expect("Should be set.");

                    self.build_active(&mut block_builder);

                    match self.item_builders.last_mut() {
                        Some(parent) => parent.add_child(block_builder),
                        None => self.items.push(block_builder.build()),
                    }
                }

                // Attr...
                Kind::AttrIdentifier(id) => {
                    self.guard_builder_overwrite();
                    self.type_builder = TypeBuilder::Attr(AttrBuilder::new(id.to_owned()));
                }
                Kind::AttrColon => {}
                Kind::BlockItemSeparator => {
                    // Pop here and put back after to avoid multiple mutable borrows.
                    match self.item_builders.pop() {
                        Some(mut block_builder) => {
                            self.build_active(&mut block_builder);
                            self.item_builders.push(block_builder);
                        }
                        None => unreachable!(),
                    };
                }

                // Prop...
                Kind::PropIdentifier(id) => {
                    self.guard_builder_overwrite();
                    self.type_builder = TypeBuilder::Prop(PropBuilder::new(id));
                }
                Kind::PropColon => {}
                Kind::ExprToken(expr_tok) => {
                    match &mut self.type_builder {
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
                        TypeBuilder::None => unreachable!(),
                    }
                }

                // Function...
                Kind::FunctionIdentifierSymbol => {}
                Kind::FunctionIdentifier(id) => match Function::from(&id) {
                    Some(func) => {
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
                        self.guard_builder_overwrite();
                        self.type_builder = TypeBuilder::Function(func)
                    }
                    None => {
                        return Err(ErrorType::tree_builder(
                            format!("Unknown function identifier \"@{id}(..)\"."),
                            token,
                        ));
                    }
                },
                Kind::FunctionParenthesisOpen => {}
                Kind::FunctionParenthesisClose => {
                    let mut func = self.active_function_take();
                    match self.item_builders.last_mut() {
                        Some(item_builder) => {
                            item_builder.add_child(TreeItemBuilder::Function(Some(func)));
                        }
                        None => {
                            func.build();
                            self.items.push(TreeItem::Function(func));
                        }
                    }
                }
                Kind::FunctionArgSeparator => {}

                // Directive...
                Kind::DirectiveOpen => {}
                Kind::DirectiveClose => {
                    let directive = self.active_directive_take();
                    match self.item_builders.last_mut() {
                        Some(builder) => builder.add_directive(directive),
                        None => unreachable!(),
                    };
                }
                Kind::DirectiveIdentifier(id) => {
                    self.guard_builder_overwrite();
                    self.type_builder = TypeBuilder::Directive(Directive::from(id));
                }
                Kind::DirectiveColon => {}
                Kind::DirectiveValue(_) => {}

                // For directive...
                Kind::ForDirectiveParenthesisOpen => {
                    self.for_directive_mut().set_state(Receiving::IndexVar);
                }
                Kind::ForDirectiveParenthesisClose => {}
                Kind::ForDirectiveInKeyword => {
                    self.for_directive_mut().set_state(Receiving::IterExpr);
                }
                Kind::ForDirectiveIndexComma => {
                    self.for_directive_mut().set_state(Receiving::ItemVar);
                }

                // Event listener...
                Kind::EventListenerOpen => {}
                Kind::EventListenerClose => {
                    let listener = self.active_listener_take();
                    match self.item_builders.last_mut() {
                        Some(builder) => builder.add_listener(listener),
                        None => unreachable!(),
                    };
                }
                Kind::EventListenerIdentifier(id) => {
                    self.guard_builder_overwrite();
                    self.type_builder = TypeBuilder::Listener(EventListener::new(id));
                }
                Kind::EventListenerColon => {}
                Kind::EventListenerHandlerIdentifier(id) => {
                    if let Err(msg) = self.active_listener().set_handler(id) {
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

    // fn active_attr_builder(&mut self) -> &mut AttrBuilder {
    //     match &mut self.type_builder {
    //         TypeBuilder::Attr(attr_builder) => attr_builder,
    //         TypeBuilder::None => panic!("Should be set."),
    //         _ => panic!("Unhandled builder."),
    //     }
    // }

    // fn active_attr_builder_take(&mut self) -> AttrBuilder {
    //     match self.type_builder.take() {
    //         TypeBuilder::Attr(attr_builder) => attr_builder,
    //         TypeBuilder::None => panic!("Should be set."),
    //         _ => panic!("Unhandled builder."),
    //     }
    // }

    // fn active_prop_builder(&mut self) -> &mut PropBuilder {
    //     match &mut self.type_builder {
    //         TypeBuilder::Prop(prop_builder) => prop_builder,
    //         TypeBuilder::None => panic!("Should be set."),
    //         _ => panic!("Unhandled builder."),
    //     }
    // }

    // fn active_prop_builder_take(&mut self) -> PropBuilder {
    //     match self.type_builder.take() {
    //         TypeBuilder::Prop(prop_builder) => prop_builder,
    //         TypeBuilder::None => panic!("Should be set."),
    //         _ => panic!("Unhandled builder."),
    //     }
    // }

    fn active_directive(&mut self) -> &mut Directive {
        match &mut self.type_builder {
            TypeBuilder::Directive(directive) => directive,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_directive_take(&mut self) -> Directive {
        match self.type_builder.take() {
            TypeBuilder::Directive(directive) => directive,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_listener(&mut self) -> &mut EventListener {
        match &mut self.type_builder {
            TypeBuilder::Listener(listener) => listener,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_listener_take(&mut self) -> EventListener {
        match self.type_builder.take() {
            TypeBuilder::Listener(listener) => listener,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_function(&mut self) -> &mut Function {
        match &mut self.type_builder {
            TypeBuilder::Function(func) => func,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_function_take(&mut self) -> Function {
        match self.type_builder.take() {
            TypeBuilder::Function(mut func) => func,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn for_directive_mut(&mut self) -> &mut ForDirective {
        match &mut self.type_builder {
            TypeBuilder::Directive(Directive::For(for_directive)) => for_directive,
            _ => unreachable!(),
        }
    }

    fn build_active(&mut self, block_builder: &mut TreeItemBuilder) {
        match self.type_builder.take() {
            TypeBuilder::Attr(mut attr_builder) => {
                block_builder.add_attr(attr_builder.build());
            }
            TypeBuilder::Prop(mut prop_builder) => {
                block_builder.add_prop(prop_builder.build());
            }
            TypeBuilder::None => { /* Do nothing. */ }
            t => {
                dbg!(t);
                unreachable!()
            }
        };
    }

    /// Safety guard. Should be unreachable unless we make a mistake somewhere.
    /// Overwriting an unhandled type builder can lead to hard-to-debug cases.
    fn guard_builder_overwrite(&self) {
        if self.type_builder.is_some() {
            panic!("Unhandled type builder.")
        }
    }
}

#[derive(Debug)]
enum TypeBuilder {
    Attr(AttrBuilder),
    Prop(PropBuilder),
    Directive(Directive),
    Function(Function),
    Listener(EventListener),
    None,
}

impl TypeBuilder {
    fn take(&mut self) -> Self {
        std::mem::replace(self, Self::None)
    }

    fn is_none(&self) -> bool {
        matches!(self, Self::None)
    }

    fn is_some(&self) -> bool {
        !self.is_none()
    }
}
