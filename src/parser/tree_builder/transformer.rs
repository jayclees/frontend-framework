use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::directive::Directive;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::block::Block;
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use std::collections::HashMap;
use std::path::PathBuf;

pub(crate) struct Transformer {
    transformed: Vec<TreeItem>,
}

impl Transformer {
    pub fn new() -> Transformer {
        Transformer {
            transformed: vec![],
        }
    }

    pub fn transform(
        &mut self,
        mut original: Vec<TreeItem>,
        component_registry: &Vec<(String, String)>,
    ) -> Vec<TreeItem> {
        let mut yield_spots: Vec<&mut TreeItem> = vec![];
        for item in std::mem::take(&mut original) {
            match &item {
                TreeItem::Block(block) => {
                    if let Some(Directive::Section(section_directive)) = block.section_directive() {
                        let mut spot = None;
                        for (i, yield_spot) in yield_spots.iter().enumerate() {
                            match yield_spot {
                                TreeItem::Block(_) => {}
                                TreeItem::Function(function) => {
                                    if let Function::Yield(func) = function
                                        && func.name() == section_directive.target()
                                    {
                                        spot = Some(yield_spots.remove(i));
                                        break;
                                    }
                                }
                            }
                        }
                        if let Some(spot) = spot {
                            *spot = item;
                        } else {
                            panic!(
                                "Target `@yield(\"{}\")` function not found for `[section: \"{}\"]` directive.",
                                section_directive.target(),
                                section_directive.target(),
                            )
                        }
                    } else {
                        panic!(
                            "All blocks must be assigned to a yield slot. Use `section` directive."
                        )
                    }
                }
                TreeItem::Function(function) => {
                    if let Function::Extend(func) = function {
                        let mut extends_tree = TreeBuilder::new(component_registry.clone()).build(
                            Tokenizer::new(PathBuf::from(format!("test-stubs/{}", func.layout())))
                                .tokenize(),
                        );
                        self.transformed.append(&mut extends_tree);
                        yield_spots = find_yield_spots(&mut self.transformed);
                    }
                }
            }
        }

        std::mem::take(&mut self.transformed)
    }

    /// This function is used for popping either `slot` or `section` marked blocks
    /// out to append to targets. The targets being either `@yield()` in
    /// parent layout or `@slot()` in component respectively.
    fn pop_section_predicate(
        &mut self,
        mut block: Block,
        cb: fn(&Block) -> Option<&Directive>,
    ) -> (HashMap<String, Block>, Option<Block>) {
        let mut sections: HashMap<String, Block> = HashMap::new();

        if let Some(directive) = cb(&block) {
            if let Directive::Section(section_directive) = directive {
                sections.insert(section_directive.target().to_owned(), block);
                return (sections, None);
            } else if let Directive::Slot(slot_directive) = directive {
                sections.insert(slot_directive.target().to_owned(), block);
                return (sections, None);
            }
        } else {
            for i in (0..block.children().len()).rev() {
                if let TreeItem::Block(child) = block.child(i) {
                    let (sections2, pop_back) = self.pop_section_predicate(child, cb);
                    sections.extend(sections2);
                    if let Some(block) = pop_back {
                        self.transformed.push(TreeItem::Block(block));
                    }
                }
            }
        }

        (sections, Some(block))
    }

    fn replace_predicate_spot(
        &mut self,
        tree: &mut Vec<TreeItem>,
        mut replace: (String, Block),
    ) -> Option<(String, Block)> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    #[allow(clippy::question_mark)]
                    if let Some(val) = self.replace_predicate_spot(block.children_mut(), replace) {
                        replace = val;
                    } else {
                        return None;
                    }
                }
                TreeItem::Function(func) => {
                    if let Function::Yield(func) = func
                        && func.name() == &replace.0
                    {
                        *item = TreeItem::Block(replace.1);
                        return None;
                    }
                    if let Function::Slot(func) = func
                        && func.name() == &replace.0
                    {
                        *item = TreeItem::Block(replace.1);
                        return None;
                    }
                }
            }
        }
        Some(replace)
    }
}

fn find_yield_spots(tree: &mut Vec<TreeItem>) -> Vec<&mut TreeItem> {
    let mut spots = vec![];

    for tree_item in tree {
        match tree_item {
            TreeItem::Block(block) => spots.append(&mut find_yield_spots(block.children_mut())),
            TreeItem::Function(func) => {
                if let Function::Yield(_) = func {
                    spots.push(tree_item)
                }
            }
        }
    }

    spots
}
