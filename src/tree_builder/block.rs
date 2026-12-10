use crate::component::ComponentInterface;
use crate::config::Config;
use crate::directive::Directive;
use crate::function::Function;
use crate::tokenizer::event_listener::EventListener;
use crate::tokenizer::token::ExprToken;
use crate::tree_builder::TreeItem;
use crate::tree_builder::infix::Infix;
use crate::tree_builder::postfix::{Postfix, ValueType};
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Block {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<TreeItem>,
    directives: Vec<Directive>,
    event_listeners: Vec<EventListener>,
}

impl Block {
    pub fn new(
        tag: String,
        attributes: Vec<Attr>,
        children: Vec<TreeItem>,
        directives: Vec<Directive>,
        event_listeners: Vec<EventListener>,
    ) -> Block {
        Block {
            tag,
            attributes,
            children,
            directives,
            event_listeners,
        }
    }

    pub fn component<'a>(&self, config: &'a Config) -> Option<&'a dyn ComponentInterface> {
        config.get_component(&self.tag)
    }

    pub fn tag(&self) -> &str {
        &self.tag
    }

    pub fn attributes(&self) -> &Vec<Attr> {
        &self.attributes
    }

    pub fn children(&self) -> &Vec<TreeItem> {
        &self.children
    }

    pub fn children_mut(&mut self) -> &mut Vec<TreeItem> {
        &mut self.children
    }

    pub fn children_take(&mut self) -> Vec<TreeItem> {
        std::mem::take(&mut self.children)
    }

    pub fn has_control_flow(&self) -> bool {
        for directive in &self.directives {
            match directive {
                Directive::If(_) | Directive::ElseIf(_) | Directive::Else(_) => {
                    return true;
                }
                _ => {}
            }
        }

        false
    }

    pub fn evaluate_if_directive(&self, states: &Vec<&Value>) -> ControlFlowResult {
        for directive in &self.directives {
            if let Directive::If(directive) = directive {
                return ControlFlowResult::If(directive.evaluate_is_true(states));
            }
            if let Directive::ElseIf(directive) = directive {
                return ControlFlowResult::Elseif(directive.evaluate_is_true(states));
            }
            if let Directive::Else(_) = directive {
                return ControlFlowResult::Else;
            }
        }

        ControlFlowResult::NoControl
    }

    pub fn for_directive(&self) -> Option<&Directive> {
        for directive in self.directives.iter() {
            if let Directive::For(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn section_directive(&self) -> Option<&Directive> {
        for directive in self.directives.iter() {
            if let Directive::Section(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn slot_directive(&self) -> Option<&Directive> {
        for directive in self.directives.iter() {
            if let Directive::Slot(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn flat_directive(&self) -> Option<&Directive> {
        for directive in self.directives.iter() {
            if let Directive::Flat(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub(crate) fn take_from(&mut self, other: &mut Block) {
        self.attributes = other.attributes_take();
        self.directives = other.directives_take();
        self.event_listeners = other.event_listeners_take();
    }

    fn attributes_take(&mut self) -> Vec<Attr> {
        std::mem::take(&mut self.attributes)
    }

    fn directives_take(&mut self) -> Vec<Directive> {
        std::mem::take(&mut self.directives)
    }

    fn event_listeners_take(&mut self) -> Vec<EventListener> {
        std::mem::take(&mut self.event_listeners)
    }
}

#[derive(Debug)]
pub(crate) enum TreeItemBuilder {
    BlockBuilder(BlockBuilder),
    Function(Option<Function>),
}

impl TreeItemBuilder {
    pub fn add_attr(&mut self, attr: Attr) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => {
                builder.attributes.push(attr);
            }
            TreeItemBuilder::Function(_) => panic!("Cannot add attribute to function."),
        }
    }

    pub fn add_child(&mut self, child: TreeItemBuilder) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.children.push(child),
            TreeItemBuilder::Function(_) => panic!("Cannot add child to function."),
        }
    }

    pub fn add_directive(&mut self, mut directive: Directive) {
        match &mut directive {
            Directive::If(dir) => dir.process_postfix(),
            Directive::ElseIf(dir) => dir.process_postfix(),
            Directive::For(dir) => dir.process_postfix(),
            Directive::Slot(_) => {}
            Directive::Section(_) => {}
            Directive::Flat(_) => {}
            _ => todo!(),
        }

        // todo allow certain directives for certain functions.
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.directives.push(directive),
            TreeItemBuilder::Function(_) => panic!("Cannot add child to function."),
        }
    }

    pub fn add_listener(&mut self, listener: EventListener) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.event_listeners.push(listener),
            TreeItemBuilder::Function(_) => unreachable!(),
        }
    }

    pub fn build(&mut self) -> TreeItem {
        match self {
            TreeItemBuilder::BlockBuilder(block_builder) => TreeItem::Block(block_builder.build()),
            TreeItemBuilder::Function(func_builder) => {
                TreeItem::Function(func_builder.take().unwrap())
            }
        }
    }
}

#[derive(Debug)]
pub struct BlockBuilder {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<TreeItemBuilder>,
    directives: Vec<Directive>,
    event_listeners: Vec<EventListener>,
}

impl BlockBuilder {
    pub fn new(tag: String) -> Self {
        BlockBuilder {
            tag,
            attributes: vec![],
            children: vec![],
            directives: vec![],
            event_listeners: vec![],
        }
    }

    pub fn build(&mut self) -> Block {
        let tag = std::mem::take(&mut self.tag);
        let attributes = std::mem::take(&mut self.attributes);

        // Validate directives
        for directive in &self.directives {
            if let Directive::Flat(_) = directive {
                let accompanying_directive = self
                    .directives
                    .iter()
                    .find(|dir| matches!(dir, Directive::Section(_) | Directive::Slot(_)));
                assert!(
                    accompanying_directive.is_some(),
                    "`flat` directive must have accompanying `section` or `slot` directive."
                );
            }
        }

        // todo more directive validation
        // todo validate attributes/etc against component

        Block::new(
            tag,
            attributes,
            self.children.iter_mut().map(|i| i.build()).collect(),
            std::mem::take(&mut self.directives),
            std::mem::take(&mut self.event_listeners),
        )
    }
}

#[derive(Debug, Clone)]
pub struct Attr {
    handle: String,
    postfix: Postfix,
}

impl Attr {
    pub fn new(handle: String, expr: Vec<ExprToken>) -> Attr {
        let mut infix = Infix::new();
        for token in expr {
            infix.add(token);
        }
        Attr {
            handle,
            postfix: infix.convert(),
        }
    }

    pub fn handle(&self) -> &String {
        &self.handle
    }

    pub fn evaluate<'state>(&self, states: &Vec<&'state Value>) -> ValueType<'state> {
        self.postfix.evaluate(states)
    }
}

#[derive(Debug)]
pub struct AttrBuilder {
    handle: String,
    pub(crate) infix: Option<Infix>,
}

impl AttrBuilder {
    pub fn new(handle: String) -> AttrBuilder {
        AttrBuilder {
            handle,
            infix: Some(Infix::new()),
        }
    }

    pub fn build(&mut self) -> Attr {
        Attr {
            handle: std::mem::take(&mut self.handle),
            postfix: self.infix.take().unwrap().convert(),
        }
    }
}

#[derive(Debug)]
pub enum ControlFlowResult {
    NoControl,
    If(bool),
    Elseif(bool),
    Else,
}
