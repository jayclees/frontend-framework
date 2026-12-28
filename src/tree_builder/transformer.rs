use crate::component::ComponentType;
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
use serde_json::{Map, Value};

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
        states: Vec<&Value>,
    ) -> Result<Transformed, ErrorType> {
        let transformed_tree = self.transform_inner(original.take(), states)?;
        Ok(Transformed::new(transformed_tree))
    }

    fn transform_inner(
        &mut self,
        tree: Vec<TreeItem>,
        states: Vec<&Value>,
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

        tree = self.transmute_components(tree, &mut vec![], states.clone(), 0)?;

        self.parse_includes(&mut tree, states.clone())?;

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
        tree: Vec<TreeItem>,
        ancestors: &mut Vec<String>,
        states: Vec<&Value>,
        level: usize,
    ) -> Result<Vec<TreeItem>, ErrorType> {
        if level > 20 {
            panic!("too many levels deep");
        }
        let mut transmuted = vec![];

        for item in tree {
            if let TreeItem::Block(mut block) = item {
                if !block.is_transmuted() {
                    let mut block = if !ancestors.contains(block.tag()) {
                        self.transmute(block, ancestors, states.clone())?
                    } else {
                        block.set_transmutable(false);
                        block
                    };

                    // Transmute children afterwards
                    // Add to ancestors
                    if block.is_transmuted() {
                        ancestors.push(block.original_tag().to_owned());
                    }
                    let children = self.transmute_components(
                        block.children_take(),
                        ancestors,
                        states.clone(),
                        level + 1,
                    )?;
                    block.set_children(children);
                    // Pop ancestor back out.
                    if block.is_transmuted() {
                        ancestors.remove(
                            ancestors
                                .iter()
                                .position(|a| a == block.original_tag())
                                .unwrap(),
                        );
                    }

                    transmuted.push(TreeItem::Block(block))
                }
            } else if let TreeItem::Function(func) = item {
                transmuted.push(TreeItem::Function(func))
            }
        }

        Ok(transmuted)
    }

    fn transmute(
        &mut self,
        mut block: Block,
        ancestors: &mut Vec<String>,
        states: Vec<&Value>,
    ) -> Result<Block, ErrorType> {
        let component = if let Some(component) = block.component_type(self.config)? {
            component
        } else {
            return Ok(block);
        };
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
        let mut phantom = Block::phantom(Some(component.id().to_owned()));
        phantom.set_transmuted(true);
        phantom.set_props(block.props_take());
        phantom.set_children(component_tree);
        phantom.set_transmutable(ancestors.contains(component.id()));
        Ok(phantom)
    }

    fn parse_includes(
        &mut self,
        tree: &mut [TreeItem],
        states: Vec<&Value>,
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

    fn needs_rerun(
        &mut self,
        tree: &[TreeItem],
        phantom_parent: Option<&Phantom>,
    ) -> Result<bool, ErrorType> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    if block.component_type(self.config)?.is_some()
                        && !block.is_transmuted()
                        && block.transmutable()
                    {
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
