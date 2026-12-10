use crate::config::Config;
use crate::directive::Directive;
use crate::function::Function;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::tree::{Transformed, Tree};
use crate::tree_builder::{TreeBuilder, TreeItem};
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct Transformer {}

impl Transformer {
    pub fn new() -> Transformer {
        Transformer {}
    }

    pub fn transform(&mut self, mut original: Tree, config: &Config) -> Transformed {
        let tree = original.take();
        let extends = match tree.first() {
            Some(TreeItem::Function(Function::Extend(func))) => Some(
                TreeBuilder::new()
                    .build(
                        Tokenizer::new(PathBuf::from(format!("test-stubs/{}", func.layout())))
                            .tokenize(),
                    )
                    .take(),
            ),
            _ => None,
        };

        let mut tree = match extends {
            Some(extends) => self.replace_yield_spots(extends, tree),
            None => tree,
        };

        self.transmute_components(&mut tree, config);

        Transformed::new(tree)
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

    fn transmute_components(&self, tree: &mut [TreeItem], config: &Config) {
        for item in tree.iter_mut() {
            self.transmute_component(config, item);
            if let TreeItem::Block(block) = item {
                for child in block.children_mut() {
                    self.transmute_component(config, child);
                }
            }
        }
    }

    fn transmute_component(&self, config: &Config, item: &mut TreeItem) {
        if let TreeItem::Block(block) = item
            && let Some(component) = block.component(config)
        {
            let mut component_tree = component.tree();

            for child in block.children_take() {
                if let TreeItem::Block(mut child) = child {
                    if let Some(Directive::Slot(directive)) = child.slot_directive() {
                        let target = directive.target();
                        let slot =
                            self.find_slot_target(&mut component_tree, &target.to_lowercase());
                        match slot {
                            Some(slot) => {
                                *slot = TreeItem::Block(child)
                            },
                            None => panic!("no slot target found?"),
                        }
                    } else {
                        // dbg!(block, child);
                        panic!("root level child blocks in components must have slot target.")
                    }
                }
            }

            if component_tree.len() == 1 {
                let mut item1 = component_tree.pop().unwrap();
                // if let TreeItem::Block(root_block) = &mut item1 {
                //     root_block.take_from(block);
                // }
                *item = item1;
            } else {
                // todo:
                // create "phantom" block that will be removed during
                // render and add component tree items to it.
            }
        }
    }

    fn find_slot_target<'a>(
        &self,
        component_tree: &'a mut [TreeItem],
        target: &String,
    ) -> Option<&'a mut TreeItem> {
        for item in component_tree.iter_mut() {
            match item {
                TreeItem::Block(block) => {
                    let result = self.find_slot_target(block.children_mut(), target);
                    if result.is_some() {
                        return result;
                    };
                }
                TreeItem::Function(Function::Slot(func)) => {
                    if &func.name().to_lowercase() == target {
                        return Some(item);
                    }
                }
                TreeItem::Function(_) => {}
            }
        }
        None
    }
}
