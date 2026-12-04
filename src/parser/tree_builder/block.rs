use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::infix::Infix;
use crate::parser::tree_builder::postfix::{Postfix, ValueType};
use crate::run;
use serde_json::Value;
use std::path::PathBuf;

#[derive(Debug)]
pub struct Block {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<Block>,
    directives: Vec<DirectiveEnum>,
    extends: Option<Vec<Block>>,
}

impl Block {
    pub fn tag(&self) -> &String {
        &self.tag
    }

    pub fn attributes(&self) -> &Vec<Attr> {
        &self.attributes
    }

    pub fn children(&self) -> &Vec<Block> {
        &self.children
    }

    pub fn extends(&mut self) -> Option<Vec<Block>> {
        self.extends.take()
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
}

#[derive(Debug)]
pub struct BlockBuilder {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<BlockBuilder>,
    directives: Vec<DirectiveEnum>,
    functions: Vec<Function>,
}

impl BlockBuilder {
    pub fn new(tag: String) -> Self {
        BlockBuilder {
            tag,
            attributes: vec![],
            children: vec![],
            directives: vec![],
            functions: vec![],
        }
    }

    pub fn add_attr(&mut self, attr: Attr) {
        self.attributes.push(attr);
    }

    pub fn add_child(&mut self, child: BlockBuilder) {
        self.children.push(child);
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
            _ => todo!(),
        }
        self.directives.push(directive);
    }

    pub fn add_function(&mut self, function: Function) {
        self.functions.push(function)
    }

    pub fn build(&mut self) -> Block {
        let mut content: Vec<Block> = vec![];

        let mut extends: Option<Vec<Block>> = None;
        for directive in &self.directives {
            if let DirectiveEnum::Extends(dir) = directive {
                let parent_tree = run(PathBuf::from(format!("test-stubs/{}", dir.layout())));
                extends.replace(parent_tree);
                break;
            }
        }

        for child in &mut self.children {
            content.push(child.build());
        }

        Block {
            tag: std::mem::take(&mut self.tag),
            attributes: std::mem::take(&mut self.attributes),
            children: content,
            directives: std::mem::take(&mut self.directives),
            extends,
        }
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
