use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::directive::extends_directive::{ExtendsDirective, SectionDirective};
use crate::parser::tokenizer::event_listener::EventListener;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::TreeItem;
use crate::parser::tree_builder::component::{AppComponent, ComponentInterface};
use crate::parser::tree_builder::infix::Infix;
use crate::parser::tree_builder::postfix::{Postfix, ValueType};
use serde_json::Value;

#[derive(Debug)]
pub struct Block {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<TreeItem>,
    directives: Vec<DirectiveEnum>,
    event_listeners: Vec<EventListener>,
    component: Option<Box<dyn ComponentInterface>>,
}

impl Block {
    pub fn new(
        tag: String,
        attributes: Vec<Attr>,
        children: Vec<TreeItem>,
        directives: Vec<DirectiveEnum>,
        event_listeners: Vec<EventListener>,
        component: Option<Box<dyn ComponentInterface>>,
    ) -> Block {
        Block {
            tag,
            attributes,
            children,
            directives,
            event_listeners,
            component,
        }
    }

    pub fn component(&self) -> Option<&Box<dyn ComponentInterface>> {
        self.component.as_ref()
    }

    pub fn tag(&self) -> &str {
        if let Some(component) = &self.component {
            return component.tag();
        }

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

    pub fn child(&mut self, index: usize) -> TreeItem {
        self.children.remove(index)
    }

    pub fn has_control_flow(&self) -> bool {
        for directive in &self.directives {
            match directive {
                DirectiveEnum::If(_) | DirectiveEnum::ElseIf(_) | DirectiveEnum::Else(_) => {
                    return true;
                }
                _ => {}
            }
        }

        false
    }

    pub fn evaluate_if_directive(&self, states: &Vec<&Value>) -> ControlFlowResult {
        for directive in &self.directives {
            if let DirectiveEnum::If(directive) = directive {
                return ControlFlowResult::If(directive.evaluate_is_true(states));
            }
            if let DirectiveEnum::ElseIf(directive) = directive {
                return ControlFlowResult::Elseif(directive.evaluate_is_true(states));
            }
            if let DirectiveEnum::Else(_) = directive {
                return ControlFlowResult::Else;
            }
        }

        ControlFlowResult::NoControl
    }

    pub fn for_directive(&self) -> Option<&DirectiveEnum> {
        for directive in self.directives.iter() {
            if let DirectiveEnum::For(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn extends_directive(&self) -> Option<&ExtendsDirective> {
        for directive in self.directives.iter() {
            if let DirectiveEnum::Extends(dir) = directive {
                return Some(dir);
            }
        }
        None
    }

    pub fn section_directive(&self) -> Option<&SectionDirective> {
        for directive in self.directives.iter() {
            if let DirectiveEnum::Section(dir) = directive {
                return Some(dir);
            }
        }
        None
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

    pub fn add_directive(&mut self, mut directive: DirectiveEnum) {
        match &mut directive {
            DirectiveEnum::If(dir) => {
                dir.process_postfix();
            }
            DirectiveEnum::ElseIf(dir) => {
                dir.process_postfix();
            }
            DirectiveEnum::For(dir) => {
                dir.process_postfix();
            }
            DirectiveEnum::Extends(dir) => {
                // do nothing?
            }
            DirectiveEnum::Section(dir) => {
                // do nothing?
            }
            _ => todo!(),
        }

        // todo allow certain directives for certain functions.
        match self {
            TreeItemBuilder::BlockBuilder(builder) => {
                builder.directives.push(directive);
            }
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
    directives: Vec<DirectiveEnum>,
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
        let mut attributes = std::mem::take(&mut self.attributes);
        let component: Option<Box<dyn ComponentInterface>> = match tag.as_str() {
            "App" => {
                let mut component = Box::new(AppComponent::new());
                component.consume_attributes(&mut attributes);
                Some(component)
            }
            _ => None,
        };

        // todo validate attributes/etc against component
        Block::new(
            tag,
            attributes,
            self.children.iter_mut().map(|i| i.build()).collect(),
            std::mem::take(&mut self.directives),
            std::mem::take(&mut self.event_listeners),
            component,
        )
    }
}

#[derive(Debug)]
pub struct Attr {
    handle: String,
    postfix: Postfix,
}

impl Attr {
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
    pub(super) infix: Option<Infix>,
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
