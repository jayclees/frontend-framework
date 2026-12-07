mod generator;
mod helper;
mod parser;

use crate::generator::Generator;
use crate::parser::tokenizer::Tokenizer;
use crate::parser::tokenizer::function::{Function, Yield};
use crate::parser::tree_builder::{TreeBuilder, TreeItem};
use serde_json::Value;
use std::collections::HashMap;
use std::fs::read_to_string;
use std::path::PathBuf;
use crate::parser::tree_builder::block::Block;
use crate::parser::tree_builder::transformer::Transformer;

fn main() {
    let tree = run(PathBuf::from("test-stubs/basic.app"));
    crate::dd!(tree);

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

    Transformer::new(tree).transform()
}

// fn transform_layout(tree: Vec<TreeItem>) -> Vec<TreeItem> {
//     let mut rearranged: Vec<TreeItem> = vec![];
//
//     for item in tree.into_iter() {
//         match item {
//             TreeItem::Block(block) => {
//                 if let Some(dir) = block.extends_directive() {
//                     let extends_tree = TreeBuilder::new().build(
//                         Tokenizer::new(PathBuf::from(format!("test-stubs/{}", dir.layout())))
//                             .tokenize(),
//                     );
//
//                     let yield_spots = find_yield_spots(&extends_tree);
//                     let sections = find_extend_sections(block);
//                     crate::dd!(yield_spots);
//                     // todo find yield spot
//                     // crate::dd!(extends_tree);
//                 } else {
//                     rearranged.push(TreeItem::Block(block))
//                 }
//             }
//             TreeItem::Function(func) => {}
//         }
//     }
//
//     rearranged
// }
//
// fn find_extend_sections(block: Block) -> HashMap<String, Block> {
//     let mut sections: HashMap<String, Block> = HashMap::new();
//
//     if let Some(section_directive) = block.section_directive() {
//         sections.insert(section_directive.target().to_owned(), block);
//     } else {
//         for child in block.children() {
//             if let TreeItem::Block(child) = child {
//                 sections.extend(find_extend_sections(child));
//             }
//         }
//     }
//
//     sections
// }
//
// fn find_yield_spots(tree: &Vec<TreeItem>) -> HashMap<String, Vec<TreeItem>> {
//     let mut spots: HashMap<String, Vec<TreeItem>> = HashMap::new();
//
//     for item in tree {
//         match item {
//             TreeItem::Block(block) => {
//                 spots.extend(find_yield_spots(block.children()))
//             }
//             TreeItem::Function(func) => {
//                 if let Function::Yield(func) = func {
//                     spots.insert(func.name().to_owned(), vec![]);
//                 }
//             }
//         }
//     }
//
//     spots
// }
