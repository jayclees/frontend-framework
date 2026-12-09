use crate::directive::Directive;
use crate::function::Function;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::tree::{Transformed, Tree};
use crate::tree_builder::{TreeBuilder, TreeItem};
use std::path::PathBuf;

pub(crate) struct Transformer {}

impl Transformer {
    pub fn new() -> Transformer {
        Transformer {}
    }

    pub fn transform(&mut self, mut original: Tree) -> Transformed {
        let mut transformed = vec![];
        let tree = original.take();
        let extends = if let Some(TreeItem::Function(Function::Extend(func))) = tree.first() {
            Some(
                TreeBuilder::new()
                    .build(
                        Tokenizer::new(PathBuf::from(format!("test-stubs/{}", func.layout())))
                            .tokenize(),
                    )
                    .take(),
            )
        } else {
            None
        };

        if let Some(extends) = extends {
            let mut result = self.replace_yield_spots2(extends, tree);

            Transformed::new(std::mem::take(&mut result))
        } else {
            Transformed::new(std::mem::take(&mut transformed))
        }
    }

    fn replace_yield_spots2(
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
        extends: &'a mut Vec<TreeItem>,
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
}
