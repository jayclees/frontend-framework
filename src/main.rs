mod generator;
mod helper;
mod parser;

use crate::generator::Generator;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use crate::parser::tree_builder::block::Block;
use serde_json::Value;
use std::fs::read_to_string;
use std::path::PathBuf;

fn main() {
    let tree = run(PathBuf::from("test-stubs/basic.app"));

    // todo ensure state is an object
    let state: Value = serde_json::from_str(
        read_to_string("test-stubs/test-data.json")
            .unwrap()
            .as_ref(),
    )
    .unwrap();
    let mut generator = Generator::new(PathBuf::from("dist/target.html"));
    generator.generate(tree, &state);
}

fn run(source: PathBuf) -> Vec<TreeItem> {
    let mut tokenizer = Tokenizer::new(source);
    // let mut tree1: Vec<Block> = vec![];
    let tree = TreeBuilder::new().build(tokenizer.tokenize());


    transform_layout(tree)
}

fn transform_layout(tree: Vec<TreeItem>) -> Vec<TreeItem> {
    let mut rearranged: Vec<TreeItem> = vec![];

    for item in tree.into_iter() {
        match item {
            TreeItem::Block(block) => {
                if let Some(dir) = block.extends_directive() {
                    let mut extends_tree = TreeBuilder::new().build(Tokenizer::new(
                        PathBuf::from(format!("test-stubs/{}", dir.layout()))
                    ).tokenize());

                    fill_yield_spots(&mut extends_tree, item);

                    // todo find yield spot
                    crate::dd!(extends_tree);
                } else {
                    rearranged.push(TreeItem::Block(block))
                }
            }
            TreeItem::Function(func) => {}
        }
    }

    rearranged
}
