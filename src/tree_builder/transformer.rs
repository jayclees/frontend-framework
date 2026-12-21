use crate::config::Config;
use crate::directive::Directive;
use crate::error::ErrorType;
use crate::function::Function;
use crate::run::run;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::block::Block;
use crate::tree_builder::tree::{Transformed, Tree};
use crate::tree_builder::{TreeBuilder, TreeItem};

#[derive(Debug)]
pub(crate) struct Transformer;

impl Transformer {
    pub fn new() -> Transformer {
        Transformer
    }

    pub fn transform(
        &self,
        mut original: Tree,
        config: &mut Config,
    ) -> Result<Transformed, ErrorType> {
        let transformed_tree = self.transform_inner(original.take(), config)?;
        Ok(Transformed::new(transformed_tree))
    }

    fn transform_inner(
        &self,
        tree: Vec<TreeItem>,
        config: &mut Config,
    ) -> Result<Vec<TreeItem>, ErrorType> {
        let extends = match tree.first() {
            Some(TreeItem::Function(Function::Extend(func))) => {
                let tokens = Tokenizer::new(config.root().join(func.layout())).tokenize()?;
                Some(TreeBuilder::new().build(tokens)?.take())
            }
            _ => None,
        };

        let mut tree = match extends {
            Some(extends) => self.replace_yield_spots(extends, tree),
            None => tree,
        };

        self.transmute_components(&mut tree, config)?;

        self.parse_includes(&mut tree, config)?;

        // todo handle include function
        // may need to run self.transform() recursively until no transformations are needed.
        if self.needs_rerun(&tree, config)? {
            tree = self.transform_inner(tree, config)?;
        }

        Ok(tree)
    }

    fn replace_yield_spots(
        &self,
        mut extends: Vec<TreeItem>,
        original: Vec<TreeItem>,
    ) -> Vec<TreeItem> {
        for item in original {
            match item {
                TreeItem::Block(block) => {
                    if let Some(Directive::Section(dir)) = &block.section_directive() {
                        let spot = self.find_yield_spot(&mut extends, dir.target());

                        if let Some(spot) = spot {
                            *spot = TreeItem::Block(block);
                        }
                    }
                }
                TreeItem::Function(_) => {}
            }
        }

        extends
    }

    fn find_yield_spot<'a>(
        &self,
        extends: &'a mut [TreeItem],
        target: &String,
    ) -> Option<&'a mut TreeItem> {
        for item in extends.iter_mut() {
            match item {
                TreeItem::Block(block) => {
                    if let Some(yield_func) = self.find_yield_spot(block.children_mut(), target) {
                        return Some(yield_func);
                    }
                }
                TreeItem::Function(Function::Yield(func)) => {
                    if func.name() == target {
                        return Some(item);
                    }
                }
                TreeItem::Function(_) => {}
            }
        }

        None
    }

    fn transmute_components(
        &self,
        tree: &mut [TreeItem],
        config: &mut Config,
    ) -> Result<(), ErrorType> {
        for item in tree.iter_mut() {
            self.transmute_component(item, config)?;
            if let TreeItem::Block(block) = item {
                for child in block.children_mut() {
                    self.transmute_component(child, config)?;
                }
            }
        }

        Ok(())
    }

    fn transmute_component(
        &self,
        item: &mut TreeItem,
        config: &mut Config,
    ) -> Result<(), ErrorType> {
        if let TreeItem::Block(block) = item
            && let Some(component) = block.component_type(config)?
        {
            if !block.is_transmuted() {
                let mut component_tree = component.tree();

                for child in block.children_take() {
                    if let TreeItem::Block(mut child) = child
                        && let Some(Directive::Slot(directive)) = child.slot_directive()
                    {
                        let target = directive.target();
                        let slot = self.find_slot_target(
                            &mut component_tree,
                            &target.to_lowercase(),
                            component.id(),
                        )?;
                        if let Some(slot) = slot {
                            child.set_replaced_slot(target.to_owned());
                            *slot = TreeItem::Block(child);
                        } else {
                            // This can happen if you have two slots with the same
                            // name trying to transmute into the same slot.
                            // todo don't replace slot function, rather create a phantom block with metadata?
                            // todo or add metadata to the block itself.
                            return Err(ErrorType::transformer(format!(
                                "No slot target \"{target}\" found in {} component.",
                                component.id(),
                            )));
                        }
                    }
                }

                block.set_phantom(true);
                block.set_transmuted(true);
                block.set_children(component_tree);
            }

            self.transmute_components(block.children_mut(), config)?;
        }

        Ok(())
    }

    fn find_slot_target<'a>(
        &self,
        component_tree: &'a mut [TreeItem],
        target: &String,
        component_id: &str,
    ) -> Result<Option<&'a mut TreeItem>, ErrorType> {
        for item in component_tree.iter_mut() {
            match item {
                TreeItem::Block(block) => {
                    if block.filled_this_slot(target) {
                        return Err(ErrorType::transformer(format!(
                            "This slot \"{target}\" was already replaced in {component_id} component."
                        )));
                    }

                    let result =
                        self.find_slot_target(block.children_mut(), target, component_id)?;
                    if result.is_some() {
                        return Ok(result);
                    };
                }
                TreeItem::Function(Function::Slot(func)) => {
                    if &func.name().to_lowercase() == target {
                        return Ok(Some(item));
                    }
                }
                TreeItem::Function(_) => {}
            }
        }
        Ok(None)
    }

    fn parse_includes(&self, tree: &mut [TreeItem], config: &mut Config) -> Result<(), ErrorType> {
        for item in tree {
            match item {
                TreeItem::Function(Function::Include(func)) => {
                    let mut include_tree =
                        run(config.root().join(func.source().unwrap()), config)?.take();

                    if include_tree.len() == 1 {
                        *item = include_tree.pop().unwrap();
                    } else if include_tree.is_empty() {
                        *item = TreeItem::Block(Block::phantom(None, None))
                    } else if !include_tree.is_empty() {
                        todo!(
                            "create \"phantom\" block that will be removed \
                            during render and add component tree items to it."
                        )
                        // todo also create test for include file with multiple root children
                    }
                }
                TreeItem::Block(block) => {
                    self.parse_includes(block.children_mut(), config)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn needs_rerun(&self, tree: &[TreeItem], config: &mut Config) -> Result<bool, ErrorType> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    if block.component_type(config)?.is_some() && !block.is_transmuted() {
                        return Ok(true);
                    }
                    if self.needs_rerun(block.children(), config)? {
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
