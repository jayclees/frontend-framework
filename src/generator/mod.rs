#[cfg(test)]
mod test;

use crate::helper::value_as_string;
use crate::parser::tokenizer::directive::DirectiveEnum;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::TreeItem;
use crate::parser::tree_builder::block::{Attr, Block, ControlFlowResult};
use crate::parser::tree_builder::postfix::ValueType;
use serde_json::Value;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct Generator {
    target_dir: PathBuf,
}

impl Generator {
    pub fn new(target_dir: PathBuf) -> Self {
        Generator { target_dir }
    }

    pub fn render(blocks: Vec<TreeItem>, state: &Value) -> String {
        let mut html = String::from("");

        render_blocks(&mut html, &blocks, vec![state]);

        html
    }

    pub fn generate(target_dir: PathBuf, blocks: Vec<TreeItem>, state: &Value) {
        let mut html = String::from("");

        render_blocks(&mut html, &blocks, vec![state]);

        // todo use rayon for certain tasks?
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(target_dir.clone())
            .unwrap();

        match file.write(html.as_bytes()) {
            Ok(written) => {
                println!(
                    "{written} bytes written to {}",
                    target_dir.to_str().unwrap()
                );
            }
            Err(e) => {
                eprintln!("{e}");
            }
        }
    }
}

fn render_blocks(html: &mut String, tree: &[TreeItem], states: Vec<&Value>) {
    // This will be used to ensure only one of the control
    // flows were called in an if/elseif/else group.
    let mut control_result_group: Vec<ControlFlowResult> = vec![];

    for item in tree.iter() {
        match item {
            TreeItem::Block(block) => {
                if let Some(DirectiveEnum::For(for_directive)) = block.for_directive() {
                    match for_directive.evaluate(&states) {
                        ValueType::Reference(Value::Array(arr)) => {
                            for (i, item) in arr.iter().enumerate() {
                                let mut states = states.clone();
                                let for_item = for_directive.item(i, item);
                                states.append(&mut vec![&for_item]);
                                render_block(&mut control_result_group, html, block, states);
                            }
                        }
                        _ => unreachable!(),
                    }
                } else {
                    render_block(&mut control_result_group, html, block, states.clone());
                }
            }
            TreeItem::Function(func) => {
                match func {
                    Function::Text(_) => {}
                    Function::Html(_) => {}
                    Function::Extend(_) => panic!("Unhandled extend function."),
                    Function::Yield(_) => panic!(
                        "Unhandled yield function. Must have accompanying `section` directive from child view."
                    ),
                    Function::Slot(_) => panic!(
                        "Unhandled slot function. Must have accompanying `slot` directive from child view."
                    ),
                    Function::Include(_) => {}
                }
                todo!()
            }
        }
    }
}

fn render_block(
    control_result_group: &mut Vec<ControlFlowResult>,
    html: &mut String,
    block: &Block,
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

fn render_block_inner(html: &mut String, block: &Block, states: Vec<&Value>) {
    if let Some(component) = block.component() {
        html.push_str(component.before_render(&states).as_str())
    }
    // todo handle custom components
    html.push_str(format!("<{}", block.tag()).as_str());

    let mut content: Vec<String> = vec![];

    if let Some(component) = block.component() {
        render_attrs(html, component.default_attributes(), &states, &mut content);
    }
    render_attrs(html, block.attributes(), &states, &mut content);

    html.push('>');

    if let Some(component) = block.component() {
        html.push_str(component.before_content(&states).as_str())
    }

    for item in content {
        html.push_str(item.as_ref());
    }

    render_blocks(html, block.children(), states.clone());

    if let Some(component) = block.component() {
        html.push_str(component.after_content(&states).as_str())
    }

    // todo:
    // Create a list or enum of html tags that are self closing, check
    // against it, and close it only if the tag requires it.
    if !is_self_closing(block.tag()) {
        html.push_str(format!("</{}>", block.tag()).as_str());
    }

    if let Some(component) = block.component() {
        html.push_str(component.after_render(&states).as_str())
    }
}

fn render_attrs(
    html: &mut String,
    attrs: &Vec<Attr>,
    states: &Vec<&Value>,
    content: &mut Vec<String>,
) {
    for attr in attrs {
        let value_type = attr.evaluate(states);
        let string = match value_type {
            // todo value_as_string should receive reference
            ValueType::Reference(val) => value_as_string(val),
            ValueType::New(val) => value_as_string(&val),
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
