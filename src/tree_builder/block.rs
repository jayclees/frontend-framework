use crate::component::ComponentType;
use crate::config::Config;
use crate::directive::Directive;
use crate::directive::slot_directive::SlotDirective;
use crate::error::ErrorType;
use crate::event_listener::EventListener;
use crate::expression::ValueType;
use crate::expression::postfix::Postfix;
use crate::tree_builder::tree::TreeItem;
use serde_json::Value;

#[derive(Debug, Clone)]
pub struct Block {
    tag: String,
    attributes: Vec<Attr>,
    props: Vec<Prop>,
    children: Vec<TreeItem>,
    directives: Vec<Directive>,
    event_listeners: Vec<EventListener>,
}

impl Block {
    pub fn new(
        tag: String,
        attributes: Vec<Attr>,
        props: Vec<Prop>,
        children: Vec<TreeItem>,
        directives: Vec<Directive>,
        event_listeners: Vec<EventListener>,
    ) -> Block {
        Block {
            tag,
            attributes,
            props,
            children,
            directives,
            event_listeners,
        }
    }

    pub fn component_type<'a>(
        &self,
        config: &'a mut Config,
    ) -> Result<Option<&'a ComponentType>, ErrorType> {
        Ok(config.get_component_type(&self.tag))?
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
            match directive {
                Directive::If(_) | Directive::ElseIf(_) | Directive::Else(_) => {
                    return true;
                }
                _ => {}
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
            if let Directive::Else(_) = directive {
                return Ok(ControlFlowResult::Else);
            }
        }

        Ok(ControlFlowResult::NoControl)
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

    pub fn slot_directive(&self) -> Result<&SlotDirective, ErrorType> {
        for directive in self.directives.iter() {
            if let Directive::Slot(slot_directive) = directive {
                return Ok(slot_directive);
            }
        }
        Err(ErrorType::transformer(
            "Root children in component calls require a slot directive.".to_owned(),
        ))
    }

    pub fn flat_directive(&self) -> Option<&Directive> {
        for directive in self.directives.iter() {
            if let Directive::Flat(_) = directive {
                return Some(directive);
            }
        }
        None
    }

    pub fn drain(&mut self) -> Block {
        Block::new(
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
