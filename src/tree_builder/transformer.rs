use std::path::PathBuf;
use crate::config::Config;
use crate::directive::Directive;
use crate::function::Function;
use crate::run::run;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::tree::{Transformed, Tree};
use crate::tree_builder::{TreeBuilder, TreeItem};

#[derive(Debug)]
pub(crate) struct Transformer {
    needs_rerun: bool
}

impl Transformer {
    pub fn new() -> Transformer {
        Transformer {
            needs_rerun: false
        }
    }

    pub fn transform(&mut self, mut original: Tree, config: &Config) -> Transformed {
        let tree = original.take();
        let extends = match tree.first() {
            Some(TreeItem::Function(Function::Extend(func))) => {
                let tokens = Tokenizer::new({
                    let mut path = config.root().clone();
                    path.push(func.layout());
                    path
                })
                .tokenize();
                Some(TreeBuilder::new().build(tokens).take())
            }
            _ => None,
        };

        let mut tree = match extends {
            Some(extends) => self.replace_yield_spots(extends, tree),
            None => tree,
        };

        self.transmute_components(&mut tree, config);

        self.parse_includes(&mut tree, config);

        // todo handle include function
        // may need to run self.transform() recursively until no transformations are needed.
        // if self.needs_rerun(&tree, config) {
        //     //
        // }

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
            self.transmute_component(item, config);
            if let TreeItem::Block(block) = item {
                for child in block.children_mut() {
                    self.transmute_component(child, config);
                }
            }
        }
    }

    fn transmute_component(&self, item: &mut TreeItem, config: &Config) {
        if let TreeItem::Block(block) = item
            && let Some(component) = block.component_type(config)
        {
            let mut component_tree = component.tree();

            for child in block.children_take() {
                if let TreeItem::Block(child) = child {
                    if let Some(Directive::Slot(directive)) = child.slot_directive() {
                        let target = directive.target();
                        let slot =
                            self.find_slot_target(&mut component_tree, &target.to_lowercase());
                        match slot {
                            Some(slot) => *slot = TreeItem::Block(child),
                            None => panic!("no slot target found?"),
                        }
                    } else {
                        panic!("root level child blocks in components must have slot target.")
                    }
                }
            }

            if component_tree.len() == 1 {
                *item = component_tree.pop().unwrap();
                if let TreeItem::Block(block) = item {
                    dbg!(block.component_type(config));
                    block.transmuted(true);
                }
            } else {
                todo!("create \"phantom\" block that will be removed \
                during render and add component tree items to it.")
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

    fn parse_includes(&mut self, tree: &mut [TreeItem], config: &Config) {
        for item in tree {
            match item {
                TreeItem::Function(Function::Include(func)) => {
                    let mut path = config.root().clone();
                    path.push(PathBuf::from(func.source().unwrap()));
                    let mut include_tree = run(path, config).take();

                    if include_tree.len() == 1 {
                        *item = include_tree.pop().unwrap();
                    } else {
                        todo!("create \"phantom\" block that will be removed \
                    during render and add component tree items to it.")
                    }
                }
                TreeItem::Block(block) => {
                    self.parse_includes(block.children_mut(), config);
                }
                _ => {}
            }
        }
    }

    fn needs_rerun(&self, tree: &[TreeItem], config: &Config) -> bool {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    if block.component_type(config).is_some() {

                    }
                }
                TreeItem::Function(func) => {}
            }
        }
        false
    }
}




























