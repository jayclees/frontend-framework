use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::directive::DirectiveEnum;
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
                    if let Some(DirectiveEnum::Extends(dir)) = block.extends_directive() {
                        let mut extends_tree = TreeBuilder::new(component_registry.clone()).build(
                            Tokenizer::new(PathBuf::from(format!("test-stubs/{}", dir.layout())))
                                .tokenize(),
                        );

                        let (sections, returned) = self
                            .pop_section_predicate(block, |block: &Block| block.section_directive());
                        for replace in sections {
                            let unhandled = self.replace_predicate_spot(&mut extends_tree, replace);
                            if let Some(unhandled) = unhandled {
                                panic!(
                                    r#"No `yield` target found for directive target section "{}"."#,
                                    unhandled.0
                                )
                            }
                        }
                        if let Some(block) = returned {
                            let (slot_replace, _pop_back) = self
                                .pop_section_predicate(block, |block: &Block| block.slot_directive());
                            for replace in slot_replace {
                                let unhandled = self.replace_predicate_spot(&mut extends_tree, replace);
                                if let Some(unhandled) = unhandled {
                                    panic!(
                                        r#"No `slot` target found for directive target slot "{}"."#,
                                        unhandled.0
                                    )
                                }
                            }
                        }

                        // todo Consider using a function for `extends` instead of a directive.
                        // Commented code below is causing the block that holds the `extends`
                        // directive to be prepended to the parent with the child blocks
                        // that hold the `section` directives removed.
                        // if let Some(block) = pop_back {
                        //     self.transformed.push(TreeItem::Block(block));
                        // }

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

    /// This function is used for popping either `slot` or `section` marked blocks
    /// out to append to targets. The targets being either `@yield()` in
    /// parent layout or `@slot()` in component respectively.
    fn pop_section_predicate(
        &mut self,
        mut block: Block,
        cb: fn(&Block) -> Option<&DirectiveEnum>,
    ) -> (HashMap<String, Block>, Option<Block>) {
        let mut sections: HashMap<String, Block> = HashMap::new();

        if let Some(directive) = cb(&block) {
            if let DirectiveEnum::Section(section_directive) = directive {
                sections.insert(section_directive.target().to_owned(), block);
                return (sections, None);
            } else if let DirectiveEnum::Slot(slot_directive) = directive {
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
