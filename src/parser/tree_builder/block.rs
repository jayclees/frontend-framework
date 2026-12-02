use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tree_builder::postfix_processor::{PostfixProcessor, ValueType};
use serde_json::Value;

#[derive(Debug)]
pub struct Block<'token> {
    tag: String,
    attributes: Vec<Attr<'token>>,
    children: Vec<Block<'token>>,
    directives: Vec<DirectiveEnum<'token>>,
}

impl<'token> Block<'token> {
    pub fn tag(&self) -> &String {
        &self.tag
    }

    pub fn attributes(&mut self) -> &mut Vec<Attr<'token>> {
        &mut self.attributes
    }

    pub fn children(&mut self) -> &mut Vec<Block<'token>> {
        &mut self.children
    }

    pub fn has_control_flow(&self) -> bool {
        for directive in &self.directives {
            match directive {
                DirectiveEnum::If(_) |
                DirectiveEnum::ElseIf(_) |
                DirectiveEnum::Else(_) => return true,
                _ => {}
            }
        }

        false
    }

    pub fn evaluate_if_directive(&mut self, states: &Vec<&Value>) -> ControlFlowResult {
        for directive in &mut self.directives {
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

    pub fn for_directive(&mut self) -> Option<DirectiveEnum<'token>> {
        for (i, directive) in &mut self.directives.iter().enumerate() {
            if let DirectiveEnum::For(_) = directive {
                return Some(self.directives.remove(i));
            }
        }
        None
    }
}

#[derive(Debug)]
pub struct BlockBuilder<'token> {
    tag: String,
    attributes: Vec<Attr<'token>>,
    children: Vec<BlockBuilder<'token>>,
    directives: Vec<DirectiveEnum<'token>>,
}

impl<'token> BlockBuilder<'token> {
    pub fn new(tag: String) -> Self {
        BlockBuilder {
            tag,
            attributes: vec![],
            children: vec![],
            directives: vec![],
        }
    }

    pub fn add_attr(&mut self, attr: Attr<'token>) {
        self.attributes.push(attr);
    }

    pub fn add_child(&mut self, child: BlockBuilder<'token>) {
        self.children.push(child);
    }

    pub fn add_directive(&mut self, directive: DirectiveEnum<'token>) {
        self.directives.push(directive);
    }

    pub fn build(&mut self) -> Block<'token> {
        let mut content: Vec<Block> = vec![];

        for child in &mut self.children {
            content.push(child.build());
        }

        Block {
            tag: std::mem::take(&mut self.tag),
            attributes: std::mem::take(&mut self.attributes),
            children: content,
            directives: std::mem::take(&mut self.directives),
        }
    }
}

#[derive(Debug)]
pub struct Attr<'token> {
    handle: String,
    expr_processor: PostfixProcessor<'token>,
}

impl<'token> Attr<'token> {
    pub fn handle(&self) -> &String {
        &self.handle
    }

    pub fn evaluate<'state>(&mut self, states: &Vec<&'state Value>) -> ValueType<'state> {
        self.expr_processor.convert().evaluate(states)
    }
}

#[derive(Debug)]
pub struct AttrBuilder<'token> {
    handle: String,
    pub(super) expr_processor: Option<PostfixProcessor<'token>>,
}

impl<'token> AttrBuilder<'token> {
    pub fn new(handle: String) -> AttrBuilder<'token> {
        AttrBuilder {
            handle,
            expr_processor: Some(PostfixProcessor::new()),
        }
    }

    pub fn build(&mut self) -> Attr<'token> {
        Attr {
            handle: std::mem::take(&mut self.handle),
            expr_processor: self.expr_processor.take().unwrap(),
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
