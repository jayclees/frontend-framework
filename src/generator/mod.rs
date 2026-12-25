use crate::component::ComponentType;
use crate::config::Config;
use crate::directive::Directive;
use crate::error::ErrorType;
use crate::function::Function;
use crate::helper::value_as_string;
use crate::tree_builder::block::{Attr, Block, ControlFlowResult};
use crate::tree_builder::phantom::PhantomKind;
use crate::tree_builder::tree::{Transformed, TreeItem};
use serde_json::{Map, Value};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

pub struct Generator {
    html: String,
    _js: String,
    _css: String,
}

impl Generator {
    pub fn new() -> Self {
        Generator {
            html: String::new(),
            _js: String::new(),
            _css: String::new(),
        }
    }

    pub fn render(
        &mut self,
        tree: Transformed,
        state: &Value,
        config: &mut Config,
    ) -> Result<String, ErrorType> {
        self.render_items(tree.inner(), vec![&globals(config), state], config, None)?;

        Ok(std::mem::take(&mut self.html))
    }

    pub fn _generate(
        &mut self,
        target_dir: PathBuf,
        tree: Transformed,
        state: &Value,
        config: &mut Config,
    ) -> Result<(), ErrorType> {
        self.render_items(tree.inner(), vec![state], config, None)?;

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
                Ok(())
            }
            Err(e) => Err(ErrorType::generator(e.to_string())),
        }
    }

    // todo refactor to render_items -> render_item -> render_block, render_function, render_phantom
    fn render_items(
        &mut self,
        tree: &[TreeItem],
        states: Vec<&Value>,
        config: &mut Config,
        phantom: Option<&PhantomKind>,
    ) -> Result<(), ErrorType> {
        // This will be used to ensure only one of the control
        // flows were called in an if/elseif/else group.
        let mut control_result_group: Vec<ControlFlowResult> = vec![];

        for item in tree.iter() {
            self.render_item(&states, config, phantom, &mut control_result_group, item)?;
        }

        Ok(())
    }

    fn render_item(
        &mut self,
        states: &Vec<&Value>,
        config: &mut Config,
        phantom: Option<&PhantomKind>,
        control_result_group: &mut Vec<ControlFlowResult>,
        item: &TreeItem,
    ) -> Result<(), ErrorType> {
        match item {
            TreeItem::Block(block) => {
                self.render_block_outer(states, config, phantom, control_result_group, block)?
            }
            TreeItem::Function(func) => self.render_function(&states, func)?,
            TreeItem::Phantom(phantom2) => {
                self.render_phantom_children(states, config, phantom2)?
            }
        }
        Ok(())
    }

    fn render_block_outer(
        &mut self,
        states: &Vec<&Value>,
        config: &mut Config,
        phantom: Option<&PhantomKind>,
        control_result_group: &mut Vec<ControlFlowResult>,
        block: &Block,
    ) -> Result<(), ErrorType> {
        if let Some(Directive::For(for_directive)) = block.for_directive() {
            for_directive.loop_items(states, |val| match val {
                Value::Array(arr) => {
                    for (i, item) in arr.iter().enumerate() {
                        let mut states = states.clone();
                        let for_item = for_directive.item(i, item);
                        states.append(&mut vec![&for_item]);
                        self.render_block(control_result_group, block, states, config, phantom)?;
                    }

                    Ok(())
                }
                _ => Err(ErrorType::expression(format!(
                    "Expected array, found \"{val}\"."
                ))),
            })?;
        } else {
            self.render_block(control_result_group, block, states.clone(), config, phantom)?;
        }
        Ok(())
    }

    fn render_block(
        &mut self,
        control_result_group: &mut Vec<ControlFlowResult>,
        block: &Block,
        states: Vec<&Value>,
        config: &mut Config,
        phantom: Option<&PhantomKind>,
    ) -> Result<(), ErrorType> {
        let last = control_result_group.last();

        if !block.has_control_flow() {
            control_result_group.clear();
            self.render_block_inner(block, states, config, phantom)?;
        } else {
            let result = block.evaluate_if_directive(&states)?;

            ensure_else_has_predecessor(last, &result)?;

            match result {
                ControlFlowResult::NoControl => {
                    control_result_group.clear();
                    self.render_block_inner(block, states, config, phantom)?;
                }
                ControlFlowResult::If(bool) => {
                    control_result_group.clear();
                    control_result_group.push(result);
                    if bool {
                        self.render_block_inner(block, states, config, phantom)?;
                    }
                }
                ControlFlowResult::Elseif(bool) => {
                    if true_in_group(control_result_group) {
                        return Ok(());
                    }

                    control_result_group.push(result);
                    if bool {
                        self.render_block_inner(block, states, config, phantom)?;
                    }
                }
                ControlFlowResult::Else => {
                    if true_in_group(control_result_group) {
                        return Ok(());
                    }

                    self.render_block_inner(block, states, config, phantom)?;
                    control_result_group.clear();
                }
            }
        }
        Ok(())
    }

    fn render_block_inner(
        &mut self,
        block: &Block,
        states: Vec<&Value>,
        config: &mut Config,
        phantom: Option<&PhantomKind>,
    ) -> Result<(), ErrorType> {
        // let component_type = match phantom {
        //     Some(PhantomKind::Component { caller, .. }) => caller.component_type(config)?,
        //     _ => block.component_type(config)?,
        // };
        // let tag = match component_type {
        //     Some(component_type) => {
        //         if let Some(PhantomKind::Component { tree, .. }) = phantom {
        //             match tree.first() {
        //                 Some(TreeItem::Block(block)) => block.tag().to_owned(),
        //                 _ => unreachable!(),
        //             }
        //         } else {
        //             component_type.tag().unwrap_or(block.tag()).to_owned()
        //         }
        //     }
        //     None => block.tag().to_owned(),
        // };
        // if tag.is_empty() {
        //     // component is none, because block is drained
        //     // dbg!(phantom);
        //     panic!();
        // }
        // todo if not a valid html tag, and no component was found, throw an error.
        let component_type = block.component_type(config)?;
        let tag = match component_type {
            Some(component_type) => component_type.tag().unwrap_or(block.tag()).to_owned(),
            None => block.tag().to_owned(),
        };
        let states = states.clone();

        if !block.is_flat() {
            self.html.push_str(format!("<{}", tag).as_str());

            if let Some(component_type) = component_type {
                self.render_attrs(component_type.default_attributes(), &states)?;
            }
            self.render_attrs(block.attributes(), &states)?;

            self.html.push('>');
        } else {
            // todo warn of unused attributes if flat directive is used
        }

        self.render_items(block.children(), states.clone(), config, phantom)?;

        if !block.is_flat() && !is_self_closing(block.tag()) {
            self.html.push_str(format!("</{}>", tag).as_str());
        }

        Ok(())
    }

    fn render_function(
        &mut self,
        states: &&Vec<&Value>,
        function: &Function,
    ) -> Result<(), ErrorType> {
        match function {
            Function::Text { postfix, .. } => {
                let string = postfix
                    .as_ref()
                    .unwrap()
                    .evaluate(states)?
                    .use_value(value_as_string);
                self.html
                    .push_str(html_escape::encode_safe(&string).to_string().as_str());
            }
            Function::Raw { postfix, .. } => {
                self.html.push_str(
                    &postfix
                        .as_ref()
                        .unwrap()
                        .evaluate(states)?
                        .use_value(value_as_string),
                );
            }
            Function::Extend(_) => panic!("Unhandled extend function."),
            Function::Yield(_) => {
                // todo add more info
                // add yield name, line/column, child/parent info to message
                return Err(ErrorType::generator(
                    "Unhandled yield function. Must have accompanying `section` directive from child view."
                        .to_owned()
                ));
            }
            Function::Slot(slot_func) => {
                // todo add more info
                // add slot name, line/column, child/parent info to message
                return Err(ErrorType::generator(format!(
                    "Unhandled slot function \"{}\". Must have accompanying `slot` directive from child view.",
                    slot_func.name()
                )));
            }
            Function::Include(_) => panic!("Unhandled include function."),
            Function::Props(_) => { /* Do nothing. */ }
        }

        Ok(())
    }

    fn render_phantom_children(
        &mut self,
        states: &Vec<&Value>,
        config: &mut Config,
        phantom: &PhantomKind,
    ) -> Result<(), ErrorType> {
        match phantom {
            PhantomKind::BlockHolder { tree }
            | PhantomKind::SlotReplaced { tree, .. }
            | PhantomKind::YieldReplaced { tree, .. } => {
                self.render_items(tree, states.to_owned(), config, Some(phantom))?
            }
            PhantomKind::Component {
                id,
                caller,
                tree,
                transmuted,
                recursive,
            } => match config.get_component_type(id)? {
                Some(component) => {
                    self.render_component(caller, tree, *transmuted, *recursive, component);
                }
                None => unreachable!(),
            },
            PhantomKind::ForLoop { .. } => todo!(),
            PhantomKind::ControlGroup { .. } => todo!(),
        }

        // if let Some(tree) = phantom.tree() {
        //     self.render_items(tree, states.clone(), config, Some(phantom))?;
        // } else if let PhantomKind::ForLoop { caller, directive } = phantom2 {
        //     phantom2.for_loop(states, |i, for_state| {
        //         let mut states = states.clone();
        //         states.append(&mut vec![&for_state]);
        //         self.render_block(
        //             &mut control_result_group,
        //             caller,
        //             states,
        //             config,
        //             phantom,
        //         )
        //     })?;
        // }
        Ok(())
    }

    fn render_component(
        &self,
        caller: &Block,
        tree: &Vec<TreeItem>,
        transmuted: bool,
        recursive: bool,
        component: &ComponentType,
    ) {
        todo!()

        // render props
        // let mut prop_state = Value::Object(Map::new());
        // if let Some(unwrapped) = phantom
        //     && let Some(props) = unwrapped.component_props()
        // {
        //     for prop in props {
        //         let prop_handle = prop.handle().replace(">", "");
        //         if let Value::Object(map) = &mut prop_state {
        //             map.insert(prop_handle, prop.evaluate(&states)?.into_owned());
        //         }
        //     }
        // }
        // states.push(&prop_state);
    }

    fn render_attrs(&mut self, attrs: &Vec<Attr>, states: &Vec<&Value>) -> Result<(), ErrorType> {
        for attr in attrs {
            let string = attr.evaluate(states)?.use_value(value_as_string);
            self.html.push_str(&format!(
                r#" {}="{}""#,
                attr.handle(),
                html_escape::encode_double_quoted_attribute(&string)
            ));
        }
        Ok(())
    }
}

fn ensure_else_has_predecessor(
    last: Option<&ControlFlowResult>,
    result: &ControlFlowResult,
) -> Result<(), ErrorType> {
    match result {
        ControlFlowResult::Elseif(_) | ControlFlowResult::Else => {
            if last.is_none() {
                Err(ErrorType::generator(
                    "`elseif` directive must have preceding block with `if` or `elseif` directive."
                        .to_owned(),
                ))
            } else {
                Ok(())
            }
        }
        ControlFlowResult::If(_) => Ok(()),
        ControlFlowResult::NoControl => Ok(()),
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

fn globals(config: &mut Config) -> Value {
    let mut globals = Map::new();
    let mut config_obj = Map::new();
    config_obj.insert("lang".to_owned(), Value::String(config.lang().to_owned()));
    globals.insert("__config".to_owned(), Value::Object(config_obj));
    Value::Object(globals)
}
