#[cfg(test)]
mod test;

use crate::config::Config;
use crate::directive::Directive;
use crate::function::Function;
use crate::helper::value_as_string;
use crate::tree_builder::TreeItem;
use crate::tree_builder::block::{Attr, Block, ControlFlowResult};
use crate::tree_builder::postfix::ValueType;
use crate::tree_builder::tree::Transformed;
use serde_json::Value;
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct Generator<'config> {
    html: String,
    config: &'config Config,
}

impl<'config> Generator<'config> {
    pub fn new(config: &'config Config) -> Self {
        Generator {
            html: String::new(),
            config,
        }
    }

    pub fn render(&mut self, tree: Transformed, state: &Value) -> String {
        self.render_blocks(tree.inner(), vec![state]);

        std::mem::take(&mut self.html)
    }

    pub fn generate(&mut self, target_dir: PathBuf, tree: Transformed, state: &Value) {
        self.render_blocks(tree.inner(), vec![state]);

        // todo use rayon for certain tasks?
        let mut file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open(target_dir.clone())
            .unwrap();

        match file.write(self.html.as_bytes()) {
            Ok(written) => {
                println!(
                    "{written} bytes written to:\n{}:1:1",
                    target_dir.canonicalize().unwrap().display()
                );
            }
            Err(e) => {
                eprintln!("{e}");
            }
        }
    }

    fn render_blocks(&mut self, tree: &[TreeItem], states: Vec<&Value>) {
        // This will be used to ensure only one of the control
        // flows were called in an if/elseif/else group.
        let mut control_result_group: Vec<ControlFlowResult> = vec![];

        for item in tree.iter() {
            match item {
                TreeItem::Block(block) => {
                    if let Some(Directive::For(for_directive)) = block.for_directive() {
                        match for_directive.evaluate(&states) {
                            ValueType::Reference(Value::Array(arr)) => {
                                for (i, item) in arr.iter().enumerate() {
                                    let mut states = states.clone();
                                    let for_item = for_directive.item(i, item);
                                    states.append(&mut vec![&for_item]);
                                    self.render_block(&mut control_result_group, block, states);
                                }
                            }
                            _ => unreachable!(),
                        }
                    } else {
                        self.render_block(&mut control_result_group, block, states.clone());
                    }
                }
                TreeItem::Function(func) => match func {
                    Function::Text(str) => match str {
                        None => {}
                        Some(str) => self
                            .html
                            .push_str(html_escape::encode_safe(str).to_string().as_str()),
                    },
                    Function::Html(str) => match str {
                        None => {}
                        Some(str) => self.html.push_str(str),
                    },
                    Function::Extend(_) => panic!("Unhandled extend function."),
                    Function::Yield(_) => panic!(
                        "Unhandled yield function. Must have accompanying `section` directive from child view."
                    ),
                    Function::Slot(_) => panic!(
                        "Unhandled slot function. Must have accompanying `slot` directive from child view."
                    ),
                    Function::Include(_) => todo!(),
                },
            }
        }
    }

    fn render_block(
        &mut self,
        control_result_group: &mut Vec<ControlFlowResult>,
        block: &Block,
        states: Vec<&Value>,
    ) {
        let last = control_result_group.last();

        if !block.has_control_flow() {
            control_result_group.clear();
            self.render_block_inner(block, states);
        } else {
            let result = block.evaluate_if_directive(&states);

            ensure_else_has_predecessor(last, &result);

            match result {
                ControlFlowResult::NoControl => {
                    control_result_group.clear();
                    self.render_block_inner(block, states);
                }
                ControlFlowResult::If(bool) => {
                    control_result_group.clear();
                    control_result_group.push(result);
                    if bool {
                        self.render_block_inner(block, states);
                    }
                }
                ControlFlowResult::Elseif(bool) => {
                    if true_in_group(control_result_group) {
                        return;
                    }

                    control_result_group.push(result);
                    if bool {
                        self.render_block_inner(block, states);
                    }
                }
                ControlFlowResult::Else => {
                    if true_in_group(control_result_group) {
                        return;
                    }

                    self.render_block_inner(block, states);
                    control_result_group.clear();
                }
            }
        }
    }

    fn render_block_inner(&mut self, block: &Block, states: Vec<&Value>) {
        let component = block.component(self.config);
        let tag = block.tag();
        let mut content: Vec<String> = vec![];

        if let Some(component) = component {
            self.html
                .push_str(component.before_render(&states).as_str())
        }

        if component.is_none() && block.flat_directive().is_none() {
            self.html.push_str(format!("<{}", tag).as_str());

            if let Some(component) = component {
                self.render_attrs(component.default_attributes(), &states, &mut content);
            }
            self.render_attrs(block.attributes(), &states, &mut content);

            self.html.push('>');
        } else {
            // todo warn of unused attributes if flat directive is used
        }

        if let Some(component) = component {
            self.html
                .push_str(component.before_content(&states).as_str())
        }

        for item in content {
            self.html.push_str(item.as_ref());
        }

        self.render_blocks(block.children(), states.clone());

        if let Some(component) = component {
            self.html
                .push_str(component.after_content(&states).as_str())
        }

        if component.is_none() && block.flat_directive().is_none() && !is_self_closing(block.tag()) {
            self.html.push_str(format!("</{}>", tag).as_str());
        }

        if let Some(component) = component {
            self.html.push_str(component.after_render(&states).as_str())
        }
    }

    fn render_attrs(&mut self, attrs: &Vec<Attr>, states: &Vec<&Value>, content: &mut Vec<String>) {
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
                    self.html.push_str(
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
