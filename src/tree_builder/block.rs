use crate::component::ComponentInterface;
use crate::config::Config;
use crate::directive::Directive;
use crate::function::Function;
use crate::tokenizer::event_listener::EventListener;
use crate::tree_builder::postfix::{Postfix, ValueType};
use serde_json::Value;

#[derive(Debug, Clone)]
pub(crate) enum TreeItem {
    Block(Block),
    Function(Function),
}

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

    pub fn evaluate<'state>(&self, states: &Vec<&'state Value>) -> ValueType<'state> {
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
