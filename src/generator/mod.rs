use crate::parser::tree_builder::block::{Block, ControlFlowResult};
use crate::parser::tree_builder::postfix_processor::ValueType;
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

        render_blocks(&mut html, self.blocks, state);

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
        // convert tree into html
        // if block is page, check app root, generate js along with it
    }
}

pub fn render_blocks(html: &mut String, blocks: &mut Vec<Block>, state: &Value) {
    // This will be used to ensure only one of the control
    // flows were called in an if/elseif/else group.
    let mut control_result_group: Vec<ControlFlowResult> = vec![];

    for block in blocks.iter_mut() {
        render_block(&mut control_result_group, html, block, state);
    }
}

fn render_block(
    control_result_group: &mut Vec<ControlFlowResult>,
    html: &mut String,
    block: &mut Block,
    state: &Value,
) {
    let last = control_result_group.last();
    if !block.has_control_flow() {
        control_result_group.clear();
        render_block_inner(control_result_group, html, block, state);
    } else {
        let result = block.evaluate_if_directive(state);

        ensure_else_has_predecessor(last, &result);

        match result {
            ControlFlowResult::NoControl => {
                control_result_group.clear();
                render_block_inner(control_result_group, html, block, state);
            }
            ControlFlowResult::If(bool) => {
                control_result_group.clear();
                control_result_group.push(result);
                if bool {
                    render_block_inner(control_result_group, html, block, state);
                }
            }
            ControlFlowResult::Elseif(bool) => {
                if true_in_group(control_result_group) {
                    return;
                }

                control_result_group.push(result);
                if bool {
                    render_block_inner(control_result_group, html, block, state);
                }
            }
            ControlFlowResult::Else => {
                if true_in_group(control_result_group) {
                    return;
                }

                render_block_inner(control_result_group, html, block, state);
                control_result_group.clear();
            }
        }
    }
}

fn render_block_inner(
    control_result_group: &mut [ControlFlowResult],
    html: &mut String,
    block: &mut Block,
    state: &Value,
) {
    // todo handle custom components
    html.push_str(format!("<{}", block.tag()).as_str());

    let mut content: Vec<String> = vec![];
    // let state2 = for_item.map(|for_item| for_item.to_value());

    // Append attributes to string
    for attr in block.attributes().iter_mut() {
        // let value_type = if let Some(state2) = state2.as_ref() {
        //     attr.expr_processor.convert().evaluate(vec![state, state2]);
        // } else {
        let value_type = attr.evaluate(state);
        // };
        let string = match value_type {
            ValueType::Reference(val) => {
                crate::parser::tree_builder::value_as_string(val.to_owned())
            }
            ValueType::New(val) => crate::parser::tree_builder::value_as_string(val),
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


    let mut child_control_result_group: Vec<ControlFlowResult> = vec![];
    for child in block.children() {
        render_block(&mut child_control_result_group, html, child, state);
    }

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
