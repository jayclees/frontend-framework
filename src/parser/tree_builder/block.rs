use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::directive::for_directive::ForItem;
use crate::parser::tree_builder::postfix_processor::{PostfixProcessor, ValueType};
use crate::parser::tree_builder::value_as_string;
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
                return ControlFlowResult::If(directive.evaluate_is_true(states))
            }
            if let DirectiveEnum::ElseIf(directive) = directive {
                return ControlFlowResult::Elseif(directive.evaluate_is_true(states))
            }
            if let DirectiveEnum::Else(_) = directive {
                return ControlFlowResult::Else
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

    // pub fn render_html(&mut self, state: &Value) -> String {
    //     // if !self.evaluate_if_directive(state) {
    //     //     return "".to_owned();
    //     // }
    //
    //     let mut html = String::new();
    //     let is_self_closing = matches!(
    //         self.tag.to_lowercase().as_ref(),
    //         "area"
    //             | "base"
    //             | "br"
    //             | "col"
    //             | "embed"
    //             | "hr"
    //             | "img"
    //             | "input"
    //             | "link"
    //             | "meta"
    //             | "param"
    //             | "source"
    //             | "track"
    //             | "wbr"
    //     );
    //
    //     let mut for_directive = self.for_directive();
    //     if let Some(DirectiveEnum::For(for_directive)) = for_directive.as_mut() {
    //         let value_type = for_directive.evaluate(state);
    //         match value_type {
    //             ValueType::Reference(Value::Array(arr)) => {
    //                 for (index, item) in arr.iter().enumerate() {
    //                     self.render_inner(
    //                         &mut html,
    //                         state,
    //                         is_self_closing,
    //                         Some(for_directive.to_item(item, index)),
    //                     );
    //                 }
    //             }
    //             ValueType::New(Value::Array(arr)) => {
    //                 dbg!(arr);
    //                 unimplemented!("This shouldn't be hit?")
    //             }
    //             _ => unimplemented!("Also shouldn't be hit?"),
    //         }
    //     } else {
    //         self.render_inner(&mut html, state, is_self_closing, None);
    //     }
    //
    //     html
    // }
    //
    // fn render_inner(
    //     &mut self,
    //     html: &mut String,
    //     state: &Value,
    //     is_self_closing: bool,
    //     for_item: Option<ForItem>,
    // ) {
    //     // todo handle custom components
    //     html.push_str(format!("<{}", self.tag).as_str());
    //
    //     let mut content: Vec<String> = vec![];
    //     let state2 = for_item.map(|for_item| for_item.to_value());
    //
    //     // Append attributes to string
    //     for attr in &mut self.attributes {
    //         let value_type = if let Some(state2) = state2.as_ref() {
    //             attr.expr_processor.convert().evaluate(vec![state, state2])
    //         } else {
    //             attr.expr_processor.convert().evaluate(vec![state])
    //         };
    //         let string = match value_type {
    //             ValueType::Reference(val) => value_as_string(val.to_owned()),
    //             ValueType::New(val) => value_as_string(val),
    //         };
    //         match attr.handle.to_lowercase().as_ref() {
    //             "text" => {
    //                 content.push(html_escape::encode_double_quoted_attribute(&string).to_string())
    //             }
    //             "html" => content.push(string),
    //             handle => {
    //                 html.push_str(
    //                     format!(
    //                         r#" {}="{}""#,
    //                         handle,
    //                         html_escape::encode_double_quoted_attribute(&string)
    //                     )
    //                         .as_ref(),
    //                 );
    //             }
    //         }
    //     }
    //
    //     html.push('>');
    //
    //     for item in content {
    //         html.push_str(item.as_ref());
    //     }
    //
    //     // for child in &mut self.children {
    //     //     if child.evaluate_if_directive(state) {
    //     //         html.push_str(child.render_html(state, prev).as_str());
    //     //     }
    //     //     prev = Some(child);
    //     // }
    //
    //     // todo:
    //     // Create a list or enum of html tags that are self closing, check
    //     // against it, and close it only if the tag requires it.
    //     if !is_self_closing {
    //         html.push_str(format!("</{}>", self.tag).as_str());
    //     }
    // }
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
