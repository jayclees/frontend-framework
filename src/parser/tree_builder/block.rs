use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::directive::extends_directive::{ExtendsDirective, SectionDirective};
use crate::parser::tokenizer::event_listener::EventListener;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::TreeItem;
use crate::parser::tree_builder::component::{AppComponent, ComponentInterface, CustomComponent};
use crate::parser::tree_builder::infix::Infix;
use crate::parser::tree_builder::postfix::{Postfix, ValueType};
use serde_json::Value;
use std::path::PathBuf;
use crate::parser::tokenizer::token::ExprToken;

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

    pub fn extends_directive(&self) -> Option<&DirectiveEnum> {
        for directive in self.directives.iter() {
            if let DirectiveEnum::Extends(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn section_directive(&self) -> Option<&DirectiveEnum> {
        for directive in self.directives.iter() {
            if let DirectiveEnum::Section(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn slot_directive(&self) -> Option<&DirectiveEnum> {
        for directive in self.directives.iter() {
            if let DirectiveEnum::Slot(_) = directive {
                return Some(directive);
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
            DirectiveEnum::Extends(_) => {}
            DirectiveEnum::Slot(_) => {}
            DirectiveEnum::Section(_) => {}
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

    pub fn build(&mut self, component_registry: &Vec<(String, String)>) -> TreeItem {
        match self {
            TreeItemBuilder::BlockBuilder(block_builder) => {
                TreeItem::Block(block_builder.build(component_registry))
            }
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

    pub fn build(&mut self, component_registry: &Vec<(String, String)>) -> Block {
        let tag = std::mem::take(&mut self.tag);
        let mut attributes = std::mem::take(&mut self.attributes);
        let component: Option<Box<dyn ComponentInterface>> = match tag.as_str() {
            "App" => {
                let mut component = Box::new(AppComponent::new());
                component.consume_attributes(&mut attributes);
                Some(component)
            }
            tag => {
                let found = component_registry
                    .iter()
                    .find(|(tag2, _)| tag2.to_lowercase() == tag.to_lowercase());
                if let Some((tag, path)) = found {
                    let mut component = Box::new(CustomComponent::new(
                        tag.to_owned(),
                        PathBuf::from(path),
                    ));
                    Some(component)
                } else {
                    None
                }
            }
        };

        // todo validate attributes/etc against component
        Block::new(
            tag,
            attributes,
            self.children
                .iter_mut()
                .map(|i| i.build(component_registry))
                .collect(),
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
    pub fn new(handle: String, expr: Vec<ExprToken>) -> Attr {
        let mut infix = Infix::new();
        for token in expr {
            infix.add(token);
        }
        Attr {
            handle,
            postfix: infix.convert()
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
