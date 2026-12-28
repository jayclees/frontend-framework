use std::collections::HashMap;
use crate::component::ComponentType;
use crate::directive::Directive;
use crate::directive::for_directive::ForDirective;
use crate::error::ErrorType;
use crate::event_listener::EventListener;
use crate::expression::ValueType;
use crate::expression::postfix::Postfix;
use crate::tree_builder::tree::TreeItem;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Block<'cfg, 'state> {
    tag: String,
    attributes: Vec<Attr>,
    props: Vec<Prop>,
    children: Vec<TreeItem<'cfg, 'state>>,
    directives: Vec<Directive>,
    event_listeners: Vec<EventListener>,
    transmutable: bool,
    component_transmuted: bool,
    is_phantom: bool,
    replaced_slot: Option<String>,
    component_type: Option<&'cfg ComponentType<'cfg, 'state>>,
    data: HashMap<String, &'state Value>
}

impl<'cfg, 'state> Block<'cfg, 'state> {
    pub fn new(
        tag: String,
        attributes: Vec<Attr>,
        props: Vec<Prop>,
        children: Vec<TreeItem<'cfg, 'state>>,
        directives: Vec<Directive>,
        event_listeners: Vec<EventListener>,
        component_type: Option<&'cfg ComponentType<'cfg, 'state>>,
    ) -> Self {
        Block {
            tag,
            attributes,
            props,
            children,
            directives,
            event_listeners,
            transmutable: true,
            component_transmuted: false,
            is_phantom: false,
            replaced_slot: None,
            component_type,
            data: HashMap::new(),
        }
    }

    pub fn phantom(component_type: Option<&'cfg ComponentType<'cfg, 'state>>) -> Self {
        Block {
            tag: "".to_owned(),
            attributes: vec![],
            props: vec![],
            children: vec![],
            directives: vec![],
            event_listeners: vec![],
            transmutable: false,
            component_transmuted: false,
            is_phantom: true,
            replaced_slot: None,
            component_type,
            data: HashMap::new(),
        }
    }

    pub fn component_type(&self) -> Option<&'cfg ComponentType<'cfg, 'state>> {
        self.component_type
    }

    pub fn component_type_take(&mut self) -> Option<&'cfg ComponentType<'cfg, 'state>> {
        self.component_type.take()
    }

    pub fn tag(&self) -> &String {
        &self.tag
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

    pub fn children(&self) -> &Vec<TreeItem<'cfg, 'state>> {
        &self.children
    }

    pub fn children_mut(&mut self) -> &mut Vec<TreeItem<'cfg, 'state>> {
        &mut self.children
    }

    pub fn children_take(&mut self) -> Vec<TreeItem<'cfg, 'state>> {
        std::mem::take(&mut self.children)
    }

    pub fn set_children(&mut self, children: Vec<TreeItem<'cfg, 'state>>) {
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
        states: &Vec<&Value>,
    ) -> Result<ControlFlowResult, ErrorType> {
        for directive in &self.directives {
            if let Directive::If(directive) = directive {
                return Ok(ControlFlowResult::If(directive.evaluate_is_true(states)?));
            }
            if let Directive::ElseIf(directive) = directive {
                return Ok(ControlFlowResult::Elseif(
                    directive.evaluate_is_true(states)?,
                ));
            }
            if let Directive::Else = directive {
                return Ok(ControlFlowResult::Else);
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

    pub fn set_replaced_slot(&mut self, slot_target: String) {
        self.replaced_slot = Some(slot_target);
    }

    pub fn filled_this_slot(&mut self, slot_target: &String) -> bool {
        if let Some(name) = &self.replaced_slot {
            return name == slot_target;
        }
        false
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
        states: &Vec<&'state Value>,
    ) -> Result<ValueType<'state>, ErrorType> {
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
        states: &Vec<&'state Value>,
    ) -> Result<ValueType<'state>, ErrorType> {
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
