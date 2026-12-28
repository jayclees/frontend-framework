use crate::directive::else_if_directive::ElseIfDirective;
use crate::directive::for_directive::ForDirective;
use crate::directive::if_directive::IfDirective;
use crate::directive::{Directive, DirectiveValueType};
use crate::error::ErrorType;
use crate::event_listener::EventListener;
use crate::expression::infix::Infix;
use crate::function::Function;
use crate::tokenizer::token::{ExprToken, Kind, Token};
use crate::tree_builder::item_builder::{AttrBuilder, BlockBuilder, PropBuilder, TreeItemBuilder};
use crate::tree_builder::tree::{Tree, TreeItem};
use std::assert_matches;

pub struct TreeBuilder<'cfg, 'state> {
    items: Vec<TreeItem<'cfg, 'state>>,
    item_builders: Vec<TreeItemBuilder>,
    type_builder: TypeBuilder,
    for_component: bool,
}

impl<'cfg, 'state> TreeBuilder<'cfg, 'state> {
    pub fn new() -> Self {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            type_builder: TypeBuilder::None,
            for_component: false,
        }
    }

    pub fn for_component() -> Self {
        TreeBuilder {
            items: vec![],
            item_builders: vec![],
            type_builder: TypeBuilder::None,
            for_component: true,
        }
    }

    pub fn build(&mut self, tokens: Vec<Token>) -> Result<Tree<'cfg, 'state>, ErrorType> {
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

                // Direct expr token...
                Kind::ExprToken(expr_tok) => {
                    match &mut self.type_builder {
                        TypeBuilder::Attr(attr_builder) => {
                            attr_builder.infix.as_mut().unwrap().process(expr_tok);
                        }
                        TypeBuilder::Prop(prop_builder) => {
                            prop_builder.infix.as_mut().unwrap().process(expr_tok);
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
                Kind::FunctionIdentifier(id) => match FunctionBuilder::from(&id) {
                    Some(func) => {
                        if let FunctionBuilder::Props { .. } = func {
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
                    let mut builder = self.active_function_take();
                    match self.item_builders.last_mut() {
                        Some(item_builder) => {
                            item_builder.add_child(TreeItemBuilder::Function(builder))
                        }
                        None => self.items.push(TreeItem::Function(builder.build())),
                    }
                }
                Kind::FunctionArgSeparator => {}

                // Directive...
                Kind::DirectiveOpen => {}
                Kind::DirectiveClose => {
                    let mut builder = self.active_directive_take();
                    match self.item_builders.last_mut() {
                        Some(item_builder) => item_builder.add_directive(builder.build()),
                        None => unreachable!(),
                    };
                }
                Kind::DirectiveIdentifier(id) => {
                    self.guard_builder_overwrite();
                    self.type_builder = TypeBuilder::Directive(DirectiveBuilder::from(id));
                }
                Kind::DirectiveColon => {}
                Kind::DirectiveValue(_) => {}

                // For directive...
                Kind::ForDirectiveParenthesisOpen => {
                    self.active_directive()
                        .for_directive_set_state(ForDirectiveReceiving::IndexVar);
                }
                Kind::ForDirectiveParenthesisClose => {}
                Kind::ForDirectiveInKeyword => {
                    self.active_directive()
                        .for_directive_set_state(ForDirectiveReceiving::IterExpr);
                }
                Kind::ForDirectiveIndexComma => {
                    self.active_directive()
                        .for_directive_set_state(ForDirectiveReceiving::ItemVar);
                }

                // Event listener...
                Kind::EventListenerOpen => {}
                Kind::EventListenerClose => {
                    let mut builder = self.active_listener_take();
                    match self.item_builders.last_mut() {
                        Some(item_builder) => item_builder.add_listener(builder.build()),
                        None => unreachable!(),
                    };
                }
                Kind::EventListenerIdentifier(id) => {
                    self.guard_builder_overwrite();
                    self.type_builder = TypeBuilder::Listener(ListenerBuilder::new(id));
                }
                Kind::EventListenerColon => {}
                Kind::EventListenerHandlerIdentifier(id) => {
                    if let Err(msg) = self.active_listener().set_handler_id(id) {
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

    fn active_directive(&mut self) -> &mut DirectiveBuilder {
        match &mut self.type_builder {
            TypeBuilder::Directive(builder) => builder,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_directive_take(&mut self) -> DirectiveBuilder {
        match self.type_builder.take() {
            TypeBuilder::Directive(builder) => builder,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_listener(&mut self) -> &mut ListenerBuilder {
        match &mut self.type_builder {
            TypeBuilder::Listener(builder) => builder,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_listener_take(&mut self) -> ListenerBuilder {
        match self.type_builder.take() {
            TypeBuilder::Listener(builder) => builder,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
        }
    }

    fn active_function_take(&mut self) -> FunctionBuilder {
        match self.type_builder.take() {
            TypeBuilder::Function(builder) => builder,
            TypeBuilder::None => panic!("Should be set."),
            _ => panic!("Unhandled builder."),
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
    Directive(DirectiveBuilder),
    Function(FunctionBuilder),
    Listener(ListenerBuilder),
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

#[derive(Debug)]
pub(super) enum FunctionBuilder {
    Text(Infix),
    Raw(Infix),
    Extend(Option<String>),
    Yield(Option<String>),
    Slot(Option<String>),
    Include(Option<String>),
    Props {
        receiving: PropsReceiving,
        props: Vec<String>,
    },
}

impl FunctionBuilder {
    fn from(str: &str) -> Option<Self> {
        match str {
            "text" => Some(Self::Text(Infix::new())),
            "raw" => Some(Self::Raw(Infix::new())),
            "extend" => Some(Self::Extend(None)),
            "yield" => Some(Self::Yield(None)),
            "include" => Some(Self::Include(None)),
            "slot" => Some(Self::Slot(None)),
            "props" => Some(Self::Props {
                receiving: PropsReceiving::ArrayOpen,
                props: vec![],
            }),
            _ => None,
        }
    }

    fn process_expr_token(&mut self, option: &mut Option<ExprToken>) -> Result<(), String> {
        self.validate_single_string_fns(option.as_ref().unwrap())?;
        match self {
            FunctionBuilder::Text(infix) | FunctionBuilder::Raw(infix) => {
                infix.process(option.take().unwrap())
            }
            FunctionBuilder::Extend(string_opt)
            | FunctionBuilder::Yield(string_opt)
            | FunctionBuilder::Slot(string_opt)
            | FunctionBuilder::Include(string_opt) => {
                *string_opt = Some(option.take().unwrap().string_trimmed())
            }
            FunctionBuilder::Props { .. } => self.process_props_expr(option)?,
        }
        Ok(())
    }

    pub(super) fn build(&mut self) -> Function {
        match self {
            FunctionBuilder::Text(infix) => Function::Text(infix.convert()),
            FunctionBuilder::Raw(infix) => Function::Raw(infix.convert()),
            FunctionBuilder::Extend(str) => Function::Extend(str.take().unwrap()),
            FunctionBuilder::Yield(str) => Function::Yield(str.take().unwrap()),
            FunctionBuilder::Slot(str) => Function::Slot(str.take().unwrap()),
            FunctionBuilder::Include(str) => Function::Include(str.take().unwrap()),
            FunctionBuilder::Props { props, .. } => Function::Props(std::mem::take(props)),
        }
    }

    fn validate_single_string_fns(&self, expr_tok: &ExprToken) -> Result<(), String> {
        fn fn_name(builder: &FunctionBuilder) -> &'static str {
            match builder {
                FunctionBuilder::Extend(_) => "extend",
                FunctionBuilder::Yield(_) => "yield",
                FunctionBuilder::Slot(_) => "slot",
                FunctionBuilder::Include(_) => "include",
                _ => unreachable!(),
            }
        }
        let is_filled = match self {
            FunctionBuilder::Extend(option)
            | FunctionBuilder::Yield(option)
            | FunctionBuilder::Slot(option)
            | FunctionBuilder::Include(option) => option.is_some(),
            _ => return Ok(()),
        };

        if is_filled {
            return Err(format!(
                "The `{}` function takes only one string as an argument.",
                fn_name(self)
            ));
        }

        if !matches!(expr_tok, ExprToken::String(_)) {
            return Err(format!(
                "The `{}` function must take a string as an argument.",
                fn_name(self)
            ));
        }

        Ok(())
    }

    fn process_props_expr(&mut self, option: &mut Option<ExprToken>) -> Result<(), String> {
        let expr_tok = option.take().unwrap();
        let (receiving, props) = match self {
            FunctionBuilder::Props { receiving, props } => (receiving, props),
            _ => unreachable!(),
        };

        if matches!(expr_tok, ExprToken::ArrayClose) {
            if matches!(receiving, PropsReceiving::ArrayOpen) {
                return Err("Invalid state".to_owned());
            }
            *receiving = PropsReceiving::Done;
            return Ok(());
        }

        match receiving {
            PropsReceiving::ArrayOpen => {
                if !matches!(expr_tok, ExprToken::ArrayOpen) {
                    return Err("Props function must take array of strings.".to_owned());
                }
                *receiving = PropsReceiving::Strings;
            }
            PropsReceiving::Strings => match expr_tok {
                ExprToken::String(_) => props.push(expr_tok.string_trimmed()),
                ExprToken::ArrayItemSeparator => {}
                _ => return Err("Invalid state".to_owned()),
            },
            PropsReceiving::Done => {
                return Err("Props function takes a single array as an argument.".to_owned());
            }
        };

        Ok(())
    }
}

#[derive(Debug)]
pub(super) enum PropsReceiving {
    ArrayOpen,
    Strings,
    Done,
}

#[derive(Debug)]
pub(crate) enum DirectiveBuilder {
    If(Infix),
    ElseIf(Infix),
    Else,
    For {
        state: ForDirectiveReceiving,
        item_var: Option<ExprToken>,
        index_var: Option<ExprToken>,
        iter_infix: Infix,
    },
    Section(Option<String>),
    Slot(Option<String>),
    Flat,
    DummyMarker,
    DummyString(Option<String>),
}

impl DirectiveBuilder {
    pub fn from(id: String) -> Self {
        match id.as_ref() {
            "if" => Self::If(Infix::new()),
            "elseif" => Self::ElseIf(Infix::new()),
            "else" => Self::Else,
            "for" => Self::For {
                state: ForDirectiveReceiving::ItemVar,
                item_var: None,
                index_var: None,
                iter_infix: Infix::new(),
            },
            "section" => Self::Section(None),
            "slot" => Self::Slot(None),
            "flat" => Self::Flat,
            "dummymarker" => Self::DummyMarker,
            "dummystring" => Self::DummyString(None),
            _ => todo!("Allow custom directives?"),
        }
    }

    pub(crate) fn process_expr_token(&mut self, opt: &mut Option<ExprToken>) -> Result<(), String> {
        match self {
            Self::If(infix) | Self::ElseIf(infix) => infix.process(opt.take().unwrap()),
            Self::Section(str_opt) | Self::Slot(str_opt) | Self::DummyString(str_opt) => {
                *str_opt = Some(opt.take().unwrap().string_trimmed())
            }
            Self::For { .. } => {
                // dir.add_expr_token(expr_tok.take().unwrap())
                self.process_for_dir_expr(opt)
            }
            Self::DummyMarker => return Err("Cannot add token to marker directive.".to_owned()),
            Self::Else => {
                return Err("Cannot add expression to `else` directive.".to_owned());
            }
            Self::Flat => {
                return Err("Cannot add expression to `flat` directive".to_owned());
            }
        }

        Ok(())
    }

    fn process_for_dir_expr(&mut self, opt: &mut Option<ExprToken>) {
        match self {
            DirectiveBuilder::For {
                state,
                item_var,
                index_var,
                iter_infix,
            } => {
                let token = opt.take().unwrap();
                match state {
                    ForDirectiveReceiving::IndexVar => {
                        assert_matches!(token, ExprToken::Var(_));
                        *index_var = Some(token);
                    }
                    ForDirectiveReceiving::ItemVar => {
                        assert_matches!(token, ExprToken::Var(_));
                        *item_var = Some(token);
                    }
                    ForDirectiveReceiving::IterExpr => {
                        iter_infix.process(token);
                    }
                }
            }
            _ => unreachable!(),
        }
    }

    fn for_directive_set_state(&mut self, state2: ForDirectiveReceiving) {
        match self {
            DirectiveBuilder::For { state, .. } => *state = state2,
            _ => unreachable!(),
        }
    }

    fn build(&mut self) -> Directive {
        match self {
            DirectiveBuilder::If(infix) => Directive::If(IfDirective::new(infix.convert())),
            DirectiveBuilder::ElseIf(infix) => {
                Directive::ElseIf(ElseIfDirective::new(infix.convert()))
            }
            DirectiveBuilder::Else => Directive::Else,
            DirectiveBuilder::For {
                item_var,
                index_var,
                iter_infix,
                ..
            } => Directive::For(ForDirective::new(
                index_var.take(),
                item_var.take().unwrap(),
                iter_infix.convert(),
            )),
            DirectiveBuilder::Section(str) => Directive::Section(str.take().unwrap()),
            DirectiveBuilder::Slot(str) => Directive::Slot(str.take().unwrap()),
            DirectiveBuilder::Flat => Directive::Flat,
            DirectiveBuilder::DummyMarker => Directive::DummyMarker,
            DirectiveBuilder::DummyString(str) => Directive::DummyString(str.take().unwrap()),
        }
    }

    pub fn value_type(&self) -> DirectiveValueType {
        match self {
            Self::If(_) => DirectiveValueType::Expression,
            Self::ElseIf(_) => DirectiveValueType::Expression,
            Self::Else => DirectiveValueType::None,
            Self::For { .. } => DirectiveValueType::ForStatement,
            Self::Section(_) => DirectiveValueType::String,
            Self::Slot(_) => DirectiveValueType::String,
            Self::DummyMarker => DirectiveValueType::None,
            Self::DummyString(_) => DirectiveValueType::String,
            Self::Flat => DirectiveValueType::None,
        }
    }
}

#[derive(Debug)]
pub(crate) enum ForDirectiveReceiving {
    IndexVar,
    ItemVar,
    IterExpr,
}

#[derive(Debug)]
pub(super) struct ListenerBuilder {
    id: String,
    // handler: ..
}

impl ListenerBuilder {
    fn new(id: String) -> Self {
        Self { id }
    }

    fn set_handler_id(&mut self, id: String) -> Result<(), String> {
        Ok(())
    }

    fn build(&mut self) -> EventListener {
        EventListener::new(std::mem::take(&mut self.id))
    }
}
