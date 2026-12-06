use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::TreeItem;
use crate::parser::tree_builder::infix::Infix;
use crate::parser::tree_builder::postfix::{Postfix, ValueType};
use crate::run;
use serde_json::Value;
use std::path::PathBuf;
use crate::parser::tokenizer::directive::extends_directive::{ExtendsDirective, SectionDirective};

#[derive(Debug)]
pub struct Block {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<TreeItem>,
    directives: Vec<DirectiveEnum>,
    extends: Option<Vec<TreeItem>>,
}

impl Block {
    pub fn tag(&self) -> &String {
        &self.tag
    }

    pub fn attributes(&self) -> &Vec<Attr> {
        &self.attributes
    }

    pub fn children(&self) -> &Vec<TreeItem> {
        &self.children
    }

    pub fn extends(&self) -> Option<&Vec<TreeItem>> {
        self.extends.as_ref()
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
pub struct TreeItemBuilder {
    tag: String,
    attributes: Vec<Attr>,
    children: Vec<TreeItemBuilder>,
    directives: Vec<DirectiveEnum>,
    functions: Vec<Function>,
}

impl TreeItemBuilder {
    pub fn new(tag: String) -> Self {
        TreeItemBuilder {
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

    pub fn add_child(&mut self, child: TreeItemBuilder) {
        self.children.push(child);
    }

    pub fn add_directive(&mut self, mut directive: DirectiveEnum) {
        match &mut directive {
            DirectiveEnum::If(dir) => dir.process_postfix(),
            DirectiveEnum::ElseIf(dir) => dir.process_postfix(),
            DirectiveEnum::For(dir) => dir.process_postfix(),
            DirectiveEnum::Extends(_) => { /* Do nothing. */ },
            DirectiveEnum::Section(_) => { /* Do nothing. */ },
            _ => todo!(),
        }
        self.directives.push(directive);
    }

    pub fn add_function(&mut self, function: Function) {
        self.functions.push(function)
    }

    pub(crate) fn section_directive(&self) -> Option<&SectionDirective> {
        for directive in &self.directives {
            if let DirectiveEnum::Section(directive) = &directive {
                return Some(directive);
            }
        }

        None
    }

    pub(crate) fn extends_directive(&self) -> Option<&ExtendsDirective> {
        for directive in &self.directives {
            if let DirectiveEnum::Extends(directive) = &directive {
                return Some(directive);
            }
        }

        None
    }

    pub fn build(&mut self) -> TreeItem {
        for (i, function) in self.functions.iter().enumerate() {
            if let Function::Yield(_) = function {
                return if let Function::Yield(func) = self.functions.remove(i) {
                    TreeItem::Yield(func)
                } else {
                    unreachable!()
                };
            }
        }

        let mut content: Vec<TreeItem> = vec![];

        let mut extends: Option<Vec<TreeItem>> = None;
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

        TreeItem::Block(Block {
            tag: std::mem::take(&mut self.tag),
            attributes: std::mem::take(&mut self.attributes),
            children: content,
            directives: std::mem::take(&mut self.directives),
            extends,
        })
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
