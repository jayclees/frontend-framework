use crate::component::ComponentType;
use crate::config::Config;
use crate::directive::Directive;
use crate::error::ErrorType;
use crate::function::Function;
use crate::run::run;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::block::{Block, ControlFlowResult};
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::tree::{Transformed, Tree, TreeItem};
use serde_json::{Map, Value};

#[derive(Debug)]
pub(crate) struct Transformer<'cfg, 'runner, 'state> {
    config: &'runner mut Config<'cfg, 'state>,
}

impl<'runner, 'state, 'cfg: 'state> Transformer<'cfg, 'runner, 'state> {
    pub fn new(config: &'runner mut Config<'cfg, 'state>) -> Self {
        Transformer { config }
    }

    pub fn transform(
        &mut self,
        mut original: Tree<'cfg, 'state>,
        states: Vec<&Value>,
    ) -> Result<Transformed<'cfg, 'state>, ErrorType> {
        let transformed_tree = self.transform_inner(original.take(), states)?;
        Ok(Transformed::new(transformed_tree))
    }

    fn transform_inner(
        &mut self,
        tree: Vec<TreeItem<'cfg, 'state>>,
        states: Vec<&Value>,
    ) -> Result<Vec<TreeItem<'cfg, 'state>>, ErrorType> {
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

        tree = self.transmute_components(tree, &mut vec![], states.clone(), 0)?;

        self.parse_includes(&mut tree, states.clone())?;

        // todo handle include function
        // may need to run self.transform() recursively until no transformations are needed.
        if self.needs_rerun(&tree)? {
            tree = self.transform_inner(tree, states)?;
        }

        Ok(tree)
    }

    fn replace_yield_spots(
        &self,
        mut extended_tree: Vec<TreeItem<'cfg, 'state>>,
        source_tree: Vec<TreeItem<'cfg, 'state>>,
    ) -> Vec<TreeItem<'cfg, 'state>> {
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
        parent_tree: &'a mut [TreeItem<'cfg, 'state>],
        target: &String,
    ) -> Option<&'a mut TreeItem<'cfg, 'state>> {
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
        mut tree: Vec<TreeItem<'cfg, 'state>>,
        ancestors: &mut Vec<String>,
        states: Vec<&Value>,
        level: usize,
    ) -> Result<Vec<TreeItem<'cfg, 'state>>, ErrorType> {
        if level > 20 {
            panic!("too many levels deep");
        }
        let mut transmuted = vec![];

        for item in tree {
            match item {
                TreeItem::Block(mut block) => {
                    if let Some(component) = block.component_type_take() {
                        let transmuted_block = self.transmute(block, ancestors, states.clone(), component)?;
                        transmuted.push(TreeItem::Block(transmuted_block));
                    } else {
                        transmuted.push(TreeItem::Block(block))
                    }
                }
                TreeItem::Function(func) => {}
            }
        }









        // for item in tree {
        //     if let TreeItem::Block(block) = item
        //         && !block.is_transmuted()
        //     {
        //         if !ancestors.contains(block.tag()) {
        //             self.transmute(item, ancestors, states.clone(), )?
        //         } else {
        //             block.set_transmutable(false);
        //         }
        //     }
        //
        //     // Transmute children afterwards
        //     if let TreeItem::Block(block) = item {
        //         // Add to ancestors
        //         // if block.is_transmuted() {
        //         //     ancestors.push(block.original_tag().to_owned());
        //         // }
        //         let children = self.transmute_components(
        //             block.children_take(),
        //             ancestors,
        //             states.clone(),
        //             level + 1,
        //         )?;
        //         block.set_children(children);
        //         // Pop ancestor back out.
        //         // if block.is_transmuted() {
        //         //     ancestors.remove(
        //         //         ancestors
        //         //             .iter()
        //         //             .position(|a| a == block.original_tag())
        //         //             .unwrap(),
        //         //     );
        //         // }
        //     }
        // }

        Ok(transmuted)
    }

    fn transmute(
        &mut self,
        mut block: Block<'cfg, 'state>,
        ancestors: &mut Vec<String>,
        states: Vec<&Value>,
        component: &'cfg ComponentType<'cfg, 'state>,
    ) -> Result<Block<'cfg, 'state>, ErrorType> {
        let mut component_tree = component.tree();
        for child in block.children_take() {
            if let TreeItem::Block(child_block) = child {
                // dbg!(&caller);
                let target = child_block.slot_target()?;
                let slot =
                    find_slot_target(&mut component_tree, &target.to_lowercase(), component.id())?;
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
        let mut phantom = Block::phantom(Some(component));
        phantom.set_props(block.props_take());
        phantom.set_children(component_tree);
        phantom.set_transmuted(true);
        phantom.set_transmutable(ancestors.contains(component.id()));

        Ok(phantom)
    }

    fn parse_includes<'a, 'b>(
        &mut self,
        tree: &'a mut [TreeItem<'cfg, 'state>],
        states: Vec<&'b Value>,
    ) -> Result<(), ErrorType> {
        for item in tree {
            match item {
                TreeItem::Function(Function::Include(source)) => {
                    let include_tree = run(
                        self.config.root().join(source),
                        self.config,
                        &states.clone(),
                    )?
                    .take();

                    let mut phantom = Block::phantom(None);
                    phantom.set_children(include_tree);
                    *item = TreeItem::Block(phantom);
                }
                TreeItem::Block(block) => {
                    self.parse_includes(block.children_mut(), states.clone())?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn needs_rerun(&mut self, tree: &[TreeItem]) -> Result<bool, ErrorType> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    if block.component_type().is_some()
                        && !block.is_transmuted()
                        && block.transmutable()
                    {
                        return Ok(true);
                    }
                    if self.needs_rerun(block.children())? {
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

fn find_slot_target<'a, 'cfg, 'state>(
    component_tree: &'a mut [TreeItem<'cfg, 'state>],
    target: &String,
    component_id: &str,
) -> Result<Option<&'a mut TreeItem<'cfg, 'state>>, ErrorType> {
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

fn should_render(
    block: &mut Block,
    states: &Vec<&Value>,
    level: usize,
    component_type: Option<&ComponentType>,
) -> Result<bool, ErrorType> {
    let mut states = states.clone();
    let mut prop_state = Value::Object(Map::new());
    if let Some(component) = component_type {
        for prop in block.props() {
            let prop_handle = prop.handle().replace(">", "");
            dbg!(level, &prop_handle);
            if let Value::Object(map) = &mut prop_state
                && component.prop_definitions().contains(&prop_handle)
            {
                map.insert(prop_handle, prop.evaluate(&states)?.into_owned());
            }
        }
    }
    states.push(&prop_state);
    // dbg!(level, &block, &states);

    let result1 = block.evaluate_if_directive(&states);
    dbg!(&result1);
    match result1? {
        ControlFlowResult::NoControl => Ok(true),
        ControlFlowResult::If(should_render) => Ok(should_render),
        ControlFlowResult::Elseif(should_render) => Ok(should_render),
        ControlFlowResult::Else => Ok(true),
    }
}
