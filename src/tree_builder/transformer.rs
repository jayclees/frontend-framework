use crate::config::Config;
use crate::directive::Directive;
use crate::error::ErrorType;
use crate::function::Function;
use crate::run::run;
use crate::tokenizer::Tokenizer;
use crate::tree_builder::builder::TreeBuilder;
use crate::tree_builder::phantom::PhantomKind;
use crate::tree_builder::tree::{Transformed, Tree, TreeItem};

#[derive(Debug)]
pub(crate) struct Transformer;

impl Transformer {
    pub fn new() -> Transformer {
        Transformer
    }

    pub fn transform(
        &self,
        mut original: Tree,
        config: &mut Config,
    ) -> Result<Transformed, ErrorType> {
        let transformed_tree = self.transform_inner(original.take(), config)?;
        Ok(Transformed::new(transformed_tree))
    }

    fn transform_inner(
        &self,
        tree: Vec<TreeItem>,
        config: &mut Config,
    ) -> Result<Vec<TreeItem>, ErrorType> {
        let extends = match tree.first() {
            Some(TreeItem::Function(Function::Extend(func))) => {
                let tokens = Tokenizer::new(config.root().join(func.layout())).tokenize()?;
                Some(TreeBuilder::new().build(tokens)?.take())
            }
            _ => None,
        };

        let mut tree = match extends {
            Some(extends) => self.replace_yield_spots(extends, tree),
            None => tree,
        };

        self.transmute_components(&mut tree, config, &mut vec![])?;

        self.parse_includes(&mut tree, config)?;

        // todo handle include function
        // may need to run self.transform() recursively until no transformations are needed.
        if self.needs_rerun(&tree, config, None)? {
            tree = self.transform_inner(tree, config)?;
        }

        Ok(tree)
    }

    fn replace_yield_spots(
        &self,
        mut extended_tree: Vec<TreeItem>,
        source_tree: Vec<TreeItem>,
    ) -> Vec<TreeItem> {
        for item in source_tree {
            match item {
                TreeItem::Block(block) => {
                    if let Some(Directive::Section(dir)) = &block.section_directive() {
                        let spot = self.find_yield_spot(&mut extended_tree, dir.target());

                        if let Some(spot) = spot {
                            *spot = TreeItem::Phantom(PhantomKind::yield_replaced(
                                dir.target().to_owned(),
                                vec![TreeItem::Block(block)],
                            ));
                        }
                    }
                }
                TreeItem::Function(_) => {}
                TreeItem::Phantom(_) => {}
            }
        }

        extended_tree
    }

    fn find_yield_spot<'a>(
        &self,
        parent_tree: &'a mut [TreeItem],
        target: &String,
    ) -> Option<&'a mut TreeItem> {
        for item in parent_tree.iter_mut() {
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
                TreeItem::Phantom(_) => {}
            }
        }

        None
    }

    fn transmute_components(
        &self,
        tree: &mut Vec<TreeItem>,
        config: &mut Config,
        ancestors: &mut Vec<String>,
    ) -> Result<(), ErrorType> {
        for item in tree.iter_mut() {
            match item {
                TreeItem::Block(_) => {
                    self.transmute(item, config, ancestors)?;
                }
                TreeItem::Function(_) => {}
                TreeItem::Phantom(phantom) => {
                    if let PhantomKind::Component { recursive, .. } = phantom
                        && *recursive
                    {
                        return Ok(());
                    }

                    if let Some(tree) = phantom.tree_mut() {
                        self.transmute_components(tree, config, ancestors)?;
                    }
                }
            }
        }

        for item in tree.iter_mut() {
            if let TreeItem::Block(block) = item {
                self.transmute_components(block.children_mut(), config, ancestors)?;
            }
        }

        Ok(())
    }

    fn transmute(
        &self,
        item: &mut TreeItem,
        config: &mut Config,
        ancestors: &mut Vec<String>,
    ) -> Result<(), ErrorType> {
        let component = if let TreeItem::Block(block) = item
            && let Some(component) = config.get_component_type(block.tag())?
        {
            component
        } else {
            return Ok(());
        };
        let mut drained_block = if let TreeItem::Block(block) = item {
            block.drain()
        } else {
            return Ok(());
        };
        let is_recursive = ancestors.contains(component.id());
        if is_recursive {
            *item = TreeItem::Phantom(PhantomKind::component(drained_block, vec![], false, true));
        } else {
            let mut component_tree = component.tree();
            // Fill component slots
            for child in drained_block.children_take() {
                if let TreeItem::Block(child_block) = &child {
                    let target = child_block.slot_directive()?.target();
                    let slot = find_slot_target(
                        &mut component_tree,
                        &target.to_lowercase(),
                        component.id(),
                    )?;
                    match slot {
                        Some(slot) => {
                            *slot = TreeItem::Phantom(PhantomKind::slot_replaced(
                                target.to_owned(),
                                vec![child],
                            ));
                        }
                        None => {
                            return Err(ErrorType::transformer(format!(
                                "No slot target \"{target}\" found in {} component.",
                                component.id(),
                            )));
                        }
                    }
                }
            }

            // Transmute children recursively
            ancestors.push(component.id().to_owned());
            self.transmute_components(&mut component_tree, config, ancestors)?;

            *item = TreeItem::Phantom(PhantomKind::component(
                drained_block,
                component_tree,
                true,
                is_recursive,
            ));
        }

        Ok(())
    }

    fn parse_includes(&self, tree: &mut [TreeItem], config: &mut Config) -> Result<(), ErrorType> {
        for item in tree {
            match item {
                TreeItem::Function(Function::Include(func)) => {
                    let include_tree =
                        run(config.root().join(func.source().unwrap()), config)?.take();

                    *item = TreeItem::Phantom(PhantomKind::block_holder(include_tree));
                }
                TreeItem::Block(block) => {
                    self.parse_includes(block.children_mut(), config)?;
                }
                TreeItem::Phantom(phantom) => {
                    if let Some(tree) = phantom.tree_mut() {
                        self.parse_includes(tree, config)?;
                    }
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn needs_rerun(
        &self,
        tree: &[TreeItem],
        config: &mut Config,
        phantom_parent: Option<&PhantomKind>,
    ) -> Result<bool, ErrorType> {
        for item in tree {
            match item {
                TreeItem::Block(block) => {
                    let (transmuted, is_recursive) = if let Some(phantom) = phantom_parent
                        && let PhantomKind::Component {
                            transmuted,
                            recursive,
                            ..
                        } = phantom
                    {
                        (*transmuted, *recursive)
                    } else {
                        (false, false)
                    };

                    if block.component_type(config)?.is_some() && !transmuted && !is_recursive {
                        return Ok(true);
                    }
                    if self.needs_rerun(block.children(), config, phantom_parent)? {
                        return Ok(true);
                    }
                }
                TreeItem::Function(func) => match func {
                    Function::Extend(_) | Function::Include(_) => return Ok(true),
                    _ => {}
                },
                TreeItem::Phantom(phantom) => {
                    if let PhantomKind::Component { recursive, .. } = phantom
                        && *recursive
                    {
                        return Ok(false);
                    }

                    if let Some(tree) = phantom.tree()
                        && self.needs_rerun(tree, config, Some(phantom))?
                    {
                        return Ok(true);
                    }
                }
            }
        }
        Ok(false)
    }
}

fn find_slot_target<'a>(
    component_tree: &'a mut [TreeItem],
    target: &String,
    component_id: &str,
) -> Result<Option<&'a mut TreeItem>, ErrorType> {
    for item in component_tree.iter_mut() {
        match item {
            TreeItem::Block(block) => {
                let result = find_slot_target(block.children_mut(), target, component_id)?;
                if result.is_some() {
                    return Ok(result);
                };
            }
            TreeItem::Function(Function::Slot(func)) => {
                if &func.name().to_lowercase() == target {
                    return Ok(Some(item));
                }
            }
            TreeItem::Function(_) => {}
            TreeItem::Phantom(PhantomKind::SlotReplaced { name, .. }) => {
                if target == name {
                    return Err(ErrorType::transformer(format!(
                        "This slot \"{target}\" was already replaced in {component_id} component."
                    )));
                }
            }
            TreeItem::Phantom(_) => {}
        }
    }
    Ok(None)
}
