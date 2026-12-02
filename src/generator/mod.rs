#[cfg(test)]
mod test;

use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::directive::for_directive::ForItem;
use crate::parser::tree_builder::block::{Block, ControlFlowResult};
use crate::parser::tree_builder::postfix_processor::ValueType;
use crate::parser::tree_builder::value_as_string;
use serde_json::Value;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct Generator<'token> {
    blocks: &'token mut Vec<Block<'token>>,
    target_dir: PathBuf,
}

impl<'token> Generator<'token> {
    pub fn new(blocks: &'token mut Vec<Block<'token>>, target_dir: PathBuf) -> Self {
        Generator { blocks, target_dir }
    }

    pub fn generate(&mut self, state: &Value) {
        let mut html = String::from("");

        render_blocks(&mut html, self.blocks, vec![state]);

        // todo use rayon for certain tasks?
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(self.target_dir.clone())
            .unwrap();

        match file.write(html.as_bytes()) {
            Ok(written) => {
                println!("{html}");
                println!(
                    "{written} bytes written to {}",
                    self.target_dir.to_str().unwrap()
                );
            }
            Err(e) => {
                eprintln!("{e}");
            }
        }
    }
}

fn render_blocks(html: &mut String, blocks: &mut Vec<Block>, states: Vec<&Value>) {
    // This will be used to ensure only one of the control
    // flows were called in an if/elseif/else group.
    let mut control_result_group: Vec<ControlFlowResult> = vec![];

    for block in blocks.iter_mut() {
        if let Some(DirectiveEnum::For(for_directive)) = &mut block.for_directive() {
            match for_directive.evaluate(&states) {
                ValueType::Reference(Value::Array(arr)) => {
                    for (i, item) in arr.iter().enumerate() {
                        let mut states = states.clone();
                        let for_item = for_directive.item(i, item).to_value();
                        states.append(&mut vec![&for_item]);
                        render_block(
                            &mut control_result_group,
                            html,
                            block,
                            states
                        );
                    }
                }
                ValueType::New(Value::Array(_)) => {
                    panic!()
                }
                _ => unreachable!(),
            }
        } else {
            render_block(&mut control_result_group, html, block, states.clone());
        }
    }
}

fn render_block(
    control_result_group: &mut Vec<ControlFlowResult>,
    html: &mut String,
    block: &mut Block,
    states: Vec<&Value>,
) {
    let last = control_result_group.last();

    if !block.has_control_flow() {
        control_result_group.clear();
        render_block_inner(html, block, states);
    } else {
        let result = block.evaluate_if_directive(&states);

        ensure_else_has_predecessor(last, &result);

        match result {
            ControlFlowResult::NoControl => {
                control_result_group.clear();
                render_block_inner(html, block, states);
            }
            ControlFlowResult::If(bool) => {
                control_result_group.clear();
                control_result_group.push(result);
                if bool {
                    render_block_inner(html, block, states);
                }
            }
            ControlFlowResult::Elseif(bool) => {
                if true_in_group(control_result_group) {
                    return;
                }

                control_result_group.push(result);
                if bool {
                    render_block_inner(html, block, states);
                }
            }
            ControlFlowResult::Else => {
                if true_in_group(control_result_group) {
                    return;
                }

                render_block_inner(html, block, states);
                control_result_group.clear();
            }
        }
    }
}

fn render_block_inner(
    html: &mut String,
    block: &mut Block,
    states: Vec<&Value>,
) {
    // todo handle custom components
    html.push_str(format!("<{}", block.tag()).as_str());

    let mut content: Vec<String> = vec![];

    // Append attributes to string
    for attr in block.attributes().iter_mut() {
        let value_type = attr.evaluate(&states);
        let string = match value_type {
            ValueType::Reference(val) => value_as_string(val.to_owned()),
            ValueType::New(val) => value_as_string(val),
        };
        match attr.handle().to_lowercase().as_ref() {
            "text" => {
                content.push(html_escape::encode_double_quoted_attribute(&string).to_string())
            }
            "html" => content.push(string),
            handle => {
                html.push_str(
                    format!(
                        r#" {}="{}""#,
                        handle,
                        html_escape::encode_double_quoted_attribute(&string)
                    )
                    .as_ref(),
                );
            }
        }
    }

    html.push('>');

    for item in content {
        html.push_str(item.as_ref());
    }

    render_blocks(html, block.children(), states);

    // todo:
    // Create a list or enum of html tags that are self closing, check
    // against it, and close it only if the tag requires it.
    if !is_self_closing(block.tag()) {
        html.push_str(format!("</{}>", block.tag()).as_str());
    }
}

fn ensure_else_has_predecessor(last: Option<&ControlFlowResult>, result: &ControlFlowResult) {
    match result {
        ControlFlowResult::Elseif(_) | ControlFlowResult::Else => {
            if last.is_none() {
                panic!(
                    "`elseif` directive must have preceding block with `if` or `elseif` directive."
                )
            }
        }
        ControlFlowResult::If(_) => {}
        ControlFlowResult::NoControl => {}
    }
}

fn true_in_group(control_result_group: &[ControlFlowResult]) -> bool {
    !control_result_group
        .iter()
        .filter(|i| match i {
            ControlFlowResult::NoControl => false,
            ControlFlowResult::If(bool) => *bool,
            ControlFlowResult::Elseif(bool) => *bool,
            ControlFlowResult::Else => false,
        })
        .collect::<Vec<&ControlFlowResult>>()
        .is_empty()
}

fn is_self_closing(tag: &str) -> bool {
    matches!(
        tag,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}
