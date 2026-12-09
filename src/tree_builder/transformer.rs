use crate::directive::Directive;
use crate::function::Function;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::tree::{Transformed, Tree};
use crate::tree_builder::{TreeBuilder, TreeItem};
use std::path::PathBuf;
use crate::config::Config;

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

        self.transform_components(&mut tree, config);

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

    fn transform_components(&self, tree: &mut [TreeItem], config: &Config) {
        for item in tree.iter_mut() {
            match item {
                TreeItem::Block(block) => {
                    if let Some(component) = block.component(config) {
                        let mut component_tree = component.tree();
                        // todo handle slot transformations
                        block.children_mut().append(&mut component_tree)
                    } else {
                        self.transform_components(block.children_mut(), config);
                    }
                }
                TreeItem::Function(_) => {}
            }
        }
    }
}
