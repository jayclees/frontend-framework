use crate::config::Config;
use crate::directive::Directive;
use crate::error::ErrorType;
use crate::function::Function;
use crate::run::run;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::block::{Block, ControlFlowResult};
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::phantom::Phantom;
use crate::tree_builder::tree::{Transformed, Tree, TreeItem};
use serde_json::Value;

#[derive(Debug)]
pub(crate) struct Transformer<'config> {
    config: &'config mut Config,
}

impl<'config> Transformer<'config> {
    pub fn new(config: &'config mut Config) -> Self {
        Transformer { config }
    }

    pub fn transform(
        &mut self,
        mut original: Tree,
        states: &Vec<&Value>,
    ) -> Result<Transformed, ErrorType> {
        let transformed_tree = self.transform_inner(original.take(), states)?;
        Ok(Transformed::new(transformed_tree))
    }

    fn transform_inner(
        &mut self,
        tree: Vec<TreeItem>,
        states: &Vec<&Value>,
    ) -> Result<Vec<TreeItem>, ErrorType> {
        let extends = match tree.first() {
            Some(TreeItem::Function(Function::Extend(layout))) => {
                let tokens = Tokenizer::new(self.config.root().join(layout)).tokenize()?;
                Some(TreeBuilder::new().build(tokens)?.take())
            }
            _ => None,
        };

        let mut tree = match extends {
            Some(extends) => self.replace_yield_spots(extends, tree),
            None => tree,
        };

        self.transmute_components(&mut tree, &mut vec![], states, 0)?;

        self.parse_includes(&mut tree, states)?;

        // todo handle include function
        // may need to run self.transform() recursively until no transformations are needed.
        if self.needs_rerun(&tree, None)? {
            tree = self.transform_inner(tree, states)?;
        }

        Ok(tree)
    }

    fn replace_yield_spots(
        &self,
        mut extended_tree: Vec<TreeItem>,
        source_tree: Vec<TreeItem>,
    ) -> Vec<TreeItem> {
        for item in source_tree {
            match item {
                TreeItem::Block(block) => {
                    if let Some(Directive::Section(target)) = &block.section_directive() {
                        let spot = self.find_yield_spot(&mut extended_tree, target);

                        if let Some(spot) = spot {
                            *spot = TreeItem::Block(block);
                        }
                    }
                }
                TreeItem::Function(_) => {}
            }
        }

        extended_tree
    }

    fn find_yield_spot<'a>(
        &self,
        parent_tree: &'a mut [TreeItem],
        target: &String,
    ) -> Option<&'a mut TreeItem> {
        for item in parent_tree.iter_mut() {
            match item {
                TreeItem::Block(block) => {
                    if let Some(yield_func) = self.find_yield_spot(block.children_mut(), target) {
                        return Some(yield_func);
                    }
                }
                TreeItem::Function(Function::Yield(name)) => {
                    if name == target {
                        return Some(item);
                    }
                }
                TreeItem::Function(_) => {}
            }
        }

        None
    }

    fn transmute_components(
        &mut self,
        tree: &mut [TreeItem],
        ancestors: &mut Vec<String>,
        states: &Vec<&Value>,
        runs: usize,
    ) -> Result<(), ErrorType> {
        if runs > 20 {
            panic!("too many runs.");
        }

        for item in tree.iter_mut() {
            if let TreeItem::Block(_) = item {
                self.transmute(item, ancestors, states, runs)?
            }
            if let TreeItem::Block(block) = item {
                self.transmute_components(block.children_mut(), ancestors, states, runs + 1)?;
            }
        }

        Ok(())
    }

    fn transmute(
        &mut self,
        item: &mut TreeItem,
        ancestors: &mut Vec<String>,
        states: &Vec<&Value>,
        runs: usize,
    ) -> Result<(), ErrorType> {
        let component = if let Some(component) = item.block_mut().component_type(self.config)? {
            component
        } else {
            return Ok(());
        };
        let block = item.block_mut();
        if !block.is_transmuted() {
            let mut component_tree = component.tree();
            for child in block.children_take() {
                if let TreeItem::Block(child_block) = child {
                    // dbg!(&caller);
                    let target = child_block.slot_target()?;
                    let slot = find_slot_target(&mut component_tree, &target.to_lowercase(), component.id())?;
                    match slot {
                        Some(slot) => {
                            *slot = TreeItem::Block(child_block);
                        }
                        None => {
                            return Err(ErrorType::transformer(format!(
                                "No slot target \"{target}\" found in {} component.",
                                component.id(),
                            )));
                        }
                    }
                }
            }

            let mut phantom = Block::phantom(Some(component.id().to_owned()));
            phantom.set_transmuted(true);
            phantom.set_props(block.props_take());
            phantom.set_children(component_tree);
            *item = TreeItem::Block(phantom);
        }

        // let mut caller = item.block_mut().drain();
        // let is_recursive = ancestors.contains(component.id());
        // // let should_render = should_render(&caller, states)?;
        // if is_recursive && !caller.is_transmuted() {
        //     *item = TreeItem::Block(caller);
        // } else {
        //     let mut component_tree = component.tree();
        //     // Fill component slots
        //     let id = component.id().to_owned();
        //     for child in caller.children_take() {
        //         if let TreeItem::Block(child_block) = child {
        //             // dbg!(&caller);
        //             let target = child_block.slot_target()?;
        //             let slot = find_slot_target(&mut component_tree, &target.to_lowercase(), &id)?;
        //             match slot {
        //                 Some(slot) => {
        //                     *slot = TreeItem::Block(child_block);
        //                 }
        //                 None => {
        //                     return Err(ErrorType::transformer(format!(
        //                         "No slot target \"{target}\" found in {} component.",
        //                         id,
        //                     )));
        //                 }
        //             }
        //         }
        //     }
        //
        //     // Transmute children recursively
        //     ancestors.push(id.to_owned());
        //
        //     self.transmute_components(&mut component_tree, ancestors, states, runs + 1)?;
        //     let mut phantom = Block::phantom(None, Some(id));
        //     phantom.set_children(component_tree);
        //     phantom.set_phantom(true);
        //     phantom.set_transmuted(true);
        //     phantom.set_transmutable(is_recursive);
        //     phantom.set_props(caller.props_take());
        //     *item = TreeItem::Block(phantom);
        // }

        Ok(())
    }

    fn parse_includes(
        &mut self,
        tree: &mut [TreeItem],
        states: &Vec<&Value>,
    ) -> Result<(), ErrorType> {
        for item in tree {
            match item {
                TreeItem::Function(Function::Include(source)) => {
                    let include_tree =
                        run(self.config.root().join(source), self.config, states)?.take();

                    let mut phantom = Block::phantom(None);
                    phantom.set_children(include_tree);
                    *item = TreeItem::Block(phantom);
                }
                TreeItem::Block(block) => {
                    self.parse_includes(block.children_mut(), states)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn needs_rerun(
        &mut self,
        tree: &[TreeItem],
        phantom_parent: Option<&Phantom>,
    ) -> Result<bool, ErrorType> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    if block.component_type(self.config)?.is_some() && !block.is_transmuted() {
                        return Ok(true);
                    }
                    if self.needs_rerun(block.children(), phantom_parent)? {
                        return Ok(true);
                    }
                }
                TreeItem::Function(func) => match func {
                    Function::Extend(_) | Function::Include(_) => return Ok(true),
                    _ => {}
                },
            }
        }
        Ok(false)
    }
}

fn find_slot_target<'a>(
    component_tree: &'a mut [TreeItem],
    target: &String,
    component_id: &str,
) -> Result<Option<&'a mut TreeItem>, ErrorType> {
    for item in component_tree.iter_mut() {
        match item {
            TreeItem::Block(block) => {
                let result = find_slot_target(block.children_mut(), target, component_id)?;
                if result.is_some() {
                    return Ok(result);
                };
            }
            TreeItem::Function(Function::Slot(name)) => {
                if &name.to_lowercase() == target {
                    return Ok(Some(item));
                }
            }
            TreeItem::Function(_) => {}
        }
    }
    Ok(None)
}

fn _should_render(drained_block: &Block, states: &Vec<&Value>) -> Result<bool, ErrorType> {
    // if has for loop, but for loop evaluated value is empty, return false
    // if has control flow and control flow declares block should not render, return false
    if let Some(Directive::For(for_directive)) = drained_block.for_directive() {
        let is_empty = for_directive.evaluate(states)?.use_value(|val| match val {
            Value::Array(items) => Ok(items.is_empty()),
            _ => Err(ErrorType::expression(
                "Invalid for directive value".to_owned(),
            )),
        })?;

        if is_empty {
            return Ok(false);
        }
    }

    match drained_block.evaluate_if_directive(states)? {
        ControlFlowResult::NoControl => Ok(true),
        ControlFlowResult::If(should_render) => Ok(!should_render),
        ControlFlowResult::Elseif(should_render) => Ok(!should_render),
        ControlFlowResult::Else => Ok(true),
    }
}
