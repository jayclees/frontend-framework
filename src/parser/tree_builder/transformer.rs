use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::function::Function;
use crate::parser::tree_builder::block::Block;
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use std::collections::HashMap;
use std::path::PathBuf;

pub(crate) struct Transformer {
    original: Vec<TreeItem>,
    transformed: Vec<TreeItem>,
}

impl Transformer {
    pub fn new(original: Vec<TreeItem>) -> Transformer {
        Transformer {
            original,
            transformed: vec![],
        }
    }

    pub fn transform(&mut self, component_registry: &Vec<(String, String)>) -> Vec<TreeItem> {
        for item in std::mem::take(&mut self.original) {
            match item {
                TreeItem::Block(block) => {
                    if let Some(dir) = block.extends_directive() {
                        let mut extends_tree = TreeBuilder::new(component_registry.clone()).build(
                            Tokenizer::new(PathBuf::from(format!("test-stubs/{}", dir.layout())))
                                .tokenize(),
                        );

                        let (sections, _pop_back) = self.pop_extend_sections(block);
                        // if let Some(block) = pop_back {
                        //     self.transformed.push(TreeItem::Block(block));
                        // }
                        for replace in sections {
                            let unhandled = self.replace_yield_spot(&mut extends_tree, replace);
                            if let Some(unhandled) = unhandled {
                                panic!(
                                    r#"No `yield` target found for directive target section "{}"."#,
                                    unhandled.0
                                )
                            }
                        }

                        self.transformed.append(&mut extends_tree);
                    } else {
                        self.transformed.push(TreeItem::Block(block))
                    }
                }
                TreeItem::Function(func) => {
                    todo!()
                }
            }
        }

        std::mem::take(&mut self.transformed)
    }

    fn pop_extend_sections(&mut self, mut block: Block) -> (HashMap<String, Block>, Option<Block>) {
        let mut sections: HashMap<String, Block> = HashMap::new();

        if let Some(section_directive) = block.section_directive() {
            sections.insert(section_directive.target().to_owned(), block);
            return (sections, None);
        } else {
            for i in (0..block.children().len()).rev() {
                if let TreeItem::Block(child) = block.child(i) {
                    let (sections2, pop_back) = self.pop_extend_sections(child);
                    sections.extend(sections2);
                    if let Some(block) = pop_back {
                        self.transformed.push(TreeItem::Block(block));
                    }
                }
            }
        }

        (sections, Some(block))
    }

    fn replace_yield_spot(
        &mut self,
        tree: &mut Vec<TreeItem>,
        mut replace: (String, Block),
    ) -> Option<(String, Block)> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    #[allow(clippy::question_mark)]
                    if let Some(val) = self.replace_yield_spot(block.children_mut(), replace) {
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
                }
            }
        }
        Some(replace)
    }
}
