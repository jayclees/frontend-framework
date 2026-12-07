use std::collections::HashMap;
use std::path::PathBuf;
use crate::parser::tokenizer::function::Function;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use crate::parser::tree_builder::block::Block;

pub(crate) struct Transformer {
    original: Vec<TreeItem>,
    transformed: Vec<TreeItem>
}

impl Transformer {
    pub fn new(original: Vec<TreeItem>) -> Transformer {
        Transformer {
            original,
            transformed: vec![],
        }
    }

    pub fn transform(&mut self) -> Vec<TreeItem> {
        for item in std::mem::take(&mut self.original) {
            dbg!(&item);
            match item {
                TreeItem::Block(block) => {
                    if let Some(dir) = block.extends_directive() {
                        let mut extends_tree = TreeBuilder::new().build(
                            Tokenizer::new(PathBuf::from(format!("test-stubs/{}", dir.layout())))
                                .tokenize(),
                        );

                        let (sections, pop_back) = self.pop_extend_sections(block);
                        let mut yield_spots = self.find_yield_spots(&extends_tree);

                        // crate::dd!(yield_spots, sections);
                        for (target, section) in sections {
                            if let Some(spot) = yield_spots.get_mut(&target) {
                                spot.push(TreeItem::Block(section))
                            }
                        }

                        // for (_, mut yield_spot) in yield_spots {
                        //     self.transformed.append(&mut yield_spot)
                        // }

                        if let Some(block) = pop_back {
                            self.transformed.push(TreeItem::Block(block));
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
            for i in (0..block.children().len() - 1).rev() {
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

    fn find_yield_spots(&mut self, tree: &Vec<TreeItem>) -> HashMap<String, Vec<TreeItem>> {
        let mut spots: HashMap<String, Vec<TreeItem>> = HashMap::new();

        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    spots.extend(self.find_yield_spots(block.children()))
                }
                TreeItem::Function(func) => {
                    if let Function::Yield(func) = func {
                        spots.insert(func.name().to_owned(), vec![]);
                    }
                }
            }
        }

        spots
    }
}
