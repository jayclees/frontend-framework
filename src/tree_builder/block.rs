use crate::component::{Component, ComponentType};
use crate::config::Config;
use crate::directive::Directive;
use crate::directive::for_directive::ForDirective;
use crate::error::ErrorType;
use crate::event_listener::EventListener;
use crate::expression::Carrier;
use crate::expression::postfix::Postfix;
use crate::tree_builder::tree::TreeItem;

#[derive(Debug, Clone)]
pub struct Block {
    tag: String,
    original_tag: String,
    attributes: Vec<Attr>,
    props: Vec<Prop>,
    children: Vec<TreeItem>,
    directives: Vec<Directive>,
    event_listeners: Vec<EventListener>,
    transmutable: bool,
    component_transmuted: bool,
    is_phantom: bool,
    replaced_slot: Option<String>,
}

impl Block {
    pub fn new(
        tag: String,
        original_tag: String,
        attributes: Vec<Attr>,
        props: Vec<Prop>,
        children: Vec<TreeItem>,
        directives: Vec<Directive>,
        event_listeners: Vec<EventListener>,
    ) -> Self {
        Block {
            tag,
            original_tag,
            attributes,
            props,
            children,
            directives,
            event_listeners,
            transmutable: true,
            component_transmuted: false,
            is_phantom: false,
            replaced_slot: None,
        }
    }

    pub fn phantom(original_tag: Option<String>) -> Self {
        Block {
            tag: "".to_owned(),
            original_tag: original_tag.unwrap_or("".to_owned()),
            attributes: vec![],
            props: vec![],
            children: vec![],
            directives: vec![],
            event_listeners: vec![],
            transmutable: false,
            component_transmuted: false,
            is_phantom: true,
            replaced_slot: None,
        }
    }

    pub fn component_type<'a>(
        &self,
        config: &'a mut Config,
    ) -> Result<Option<&'a ComponentType>, ErrorType> {
        Ok(config.get_component_type(&self.original_tag))?
    }

    pub fn tag(&self) -> &String {
        &self.tag
    }

    pub fn original_tag(&self) -> &String {
        &self.original_tag
    }

    pub fn original_tag_take(&mut self) -> String {
        std::mem::take(&mut self.original_tag)
    }

    pub fn set_original_tag(&mut self, tag: String) {
        self.original_tag = tag;
    }

    pub fn attributes(&self) -> &Vec<Attr> {
        &self.attributes
    }

    pub fn attributes_take(&mut self) -> Vec<Attr> {
        std::mem::take(&mut self.attributes)
    }

    pub fn props(&self) -> &Vec<Prop> {
        &self.props
    }

    pub fn props_take(&mut self) -> Vec<Prop> {
        std::mem::take(&mut self.props)
    }

    pub fn set_props(&mut self, props: Vec<Prop>) {
        self.props = props;
    }

    pub fn directives_take(&mut self) -> Vec<Directive> {
        std::mem::take(&mut self.directives)
    }

    pub fn event_listeners_take(&mut self) -> Vec<EventListener> {
        std::mem::take(&mut self.event_listeners)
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

    pub fn set_children(&mut self, children: Vec<TreeItem>) {
        self.children = children
    }

    pub fn has_control_flow(&self) -> bool {
        for directive in &self.directives {
            if matches!(
                directive,
                Directive::If(_) | Directive::ElseIf(_) | Directive::Else
            ) {
                return true;
            }
        }

        false
    }

    pub fn evaluate_if_directive(
        &self,
        states: &Vec<&Carrier>,
    ) -> Result<ControlFlowResult, ErrorType> {
        for directive in &self.directives {
            match directive {
                Directive::If(directive) => {
                    return Ok(ControlFlowResult::If(directive.evaluate_is_true(states)?));
                }
                Directive::ElseIf(directive) => {
                    return Ok(ControlFlowResult::Elseif(
                        directive.evaluate_is_true(states)?,
                    ));
                }
                Directive::Else => {
                    return Ok(ControlFlowResult::Else);
                }
                _ => {}
            }
        }

        Ok(ControlFlowResult::NoControl)
    }

    pub fn for_directive(&self) -> Option<&ForDirective> {
        for directive in self.directives.iter() {
            if let Directive::For(dir) = directive {
                return Some(dir);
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

    pub fn slot_target(&self) -> Result<&String, ErrorType> {
        for directive in self.directives.iter() {
            if let Directive::Slot(target) = directive {
                return Ok(target);
            }
        }
        Err(ErrorType::transformer(
            "Root children in component calls require a slot directive.".to_owned(),
        ))
    }

    pub fn is_flat(&self) -> bool {
        for directive in self.directives.iter() {
            if let Directive::Flat = directive {
                return true;
            }
        }
        false
    }

    pub fn transmutable(&self) -> bool {
        self.transmutable
    }

    pub fn set_transmutable(&mut self, bool: bool) {
        self.transmutable = bool;
    }

    pub fn is_transmuted(&self) -> bool {
        self.component_transmuted
    }

    pub fn set_transmuted(&mut self, bool: bool) {
        self.component_transmuted = bool
    }

    pub fn is_phantom(&self) -> bool {
        self.is_phantom
    }

    pub fn set_phantom(&mut self, bool: bool) {
        self.is_phantom = bool
    }

    pub fn steal(&mut self, other: &mut Block) {
        // self.attributes = other.attributes_take();
        self.props = other.props_take();
        // self.directives = other.directives_take();
        // self.event_listeners = other.event_listeners_take();
        self.original_tag = other.original_tag_take();
    }

    pub fn set_replaced_slot(&mut self, slot_target: String) {
        self.replaced_slot = Some(slot_target);
    }

    pub fn filled_this_slot(&mut self, slot_target: &String) -> bool {
        if let Some(name) = &self.replaced_slot {
            return name == slot_target;
        }
        false
    }

    pub fn drain(&mut self) -> Block {
        Block::new(
            self.tag.clone(),
            std::mem::take(&mut self.tag),
            std::mem::take(&mut self.attributes),
            std::mem::take(&mut self.props),
            std::mem::take(&mut self.children),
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
    pub fn new(handle: String, postfix: Postfix) -> Attr {
        Attr { handle, postfix }
    }

    pub fn handle(&self) -> &String {
        &self.handle
    }

    pub fn evaluate<'state>(
        &self,
        states: &'state Vec<&Carrier<'state>>,
    ) -> Result<Carrier<'state>, ErrorType> {
        self.postfix.evaluate(states)
    }
}

#[derive(Debug, Clone)]
pub struct Prop {
    handle: String,
    postfix: Postfix,
}

impl Prop {
    pub fn new(handle: String, postfix: Postfix) -> Prop {
        Prop { handle, postfix }
    }

    pub fn handle(&self) -> &String {
        &self.handle
    }

    pub fn evaluate<'state>(
        &self,
        states: &Vec<&'state Carrier<'state>>,
    ) -> Result<Carrier<'state>, ErrorType> {
        self.postfix.evaluate(states)
    }
}

#[derive(Debug)]
pub enum ControlFlowResult {
    NoControl,
    If(bool),
    Elseif(bool),
    Else,
}
