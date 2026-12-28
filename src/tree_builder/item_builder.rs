use crate::directive::Directive;
use crate::event_listener::EventListener;
use crate::expression::infix::Infix;
use crate::tree_builder::block::{Attr, Block, Prop};
use crate::tree_builder::builder::FunctionBuilder;
use crate::tree_builder::tree::TreeItem;

#[derive(Debug)]
pub(crate) enum TreeItemBuilder {
    BlockBuilder(BlockBuilder),
    Function(FunctionBuilder),
}

impl<'cfg, 'state> TreeItemBuilder {
    pub fn add_attr(&mut self, attr: Attr) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.attributes.push(attr),
            TreeItemBuilder::Function(_) => panic!("Cannot add attribute to function."),
        }
    }

    pub fn add_prop(&mut self, prop: Prop) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.props.push(prop),
            TreeItemBuilder::Function(_) => panic!("Cannot add prop to function."),
        }
    }

    pub fn add_child(&mut self, child: TreeItemBuilder) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.children.push(child),
            TreeItemBuilder::Function(_) => panic!("Cannot add child to function."),
        }
    }

    pub fn add_directive(&mut self, directive: Directive) {
        // todo allow certain directives for certain functions.
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.directives.push(directive),
            TreeItemBuilder::Function(_) => panic!("Cannot add child to function."),
        }
    }

    pub fn add_listener(&mut self, listener: EventListener) {
        match self {
            TreeItemBuilder::BlockBuilder(builder) => builder.event_listeners.push(listener),
            TreeItemBuilder::Function(_) => unreachable!(),
        }
    }

    pub fn build(self) -> TreeItem<'cfg, 'state> {
        match self {
            TreeItemBuilder::BlockBuilder(mut builder) => TreeItem::Block(builder.build()),
            TreeItemBuilder::Function(mut builder) => TreeItem::Function(builder.build()),
        }
    }
}

#[derive(Debug)]
pub struct BlockBuilder {
    tag: String,
    attributes: Vec<Attr>,
    props: Vec<Prop>,
    children: Vec<TreeItemBuilder>,
    directives: Vec<Directive>,
    event_listeners: Vec<EventListener>,
}

impl BlockBuilder {
    pub fn new(tag: String) -> Self {
        BlockBuilder {
            tag,
            attributes: vec![],
            props: vec![],
            children: vec![],
            directives: vec![],
            event_listeners: vec![],
        }
    }

    pub fn build<'cfg, 'state>(&mut self) -> Block<'cfg, 'state> {
        let tag = std::mem::take(&mut self.tag);
        let attributes = std::mem::take(&mut self.attributes);
        let props = std::mem::take(&mut self.props);

        // Validate directives
        for directive in &self.directives {
            if let Directive::Flat = directive {
                let accompanying_directive = self
                    .directives
                    .iter()
                    .find(|dir| matches!(dir, Directive::Section(_) | Directive::Slot(_)));
                // todo do we need validation? we can expand on flat directive
                // todo to be used to spread attributes to children.
                assert!(
                    accompanying_directive.is_some(),
                    "`flat` directive must have accompanying `section` or `slot` directive."
                );
            }
        }

        // todo more directive validation
        // todo validate attributes/etc against component

        Block::new(
            tag,
            attributes,
            props,
            std::mem::take(&mut self.children).into_iter().map(|i| i.build()).collect(),
            std::mem::take(&mut self.directives),
            std::mem::take(&mut self.event_listeners),
            None,
        )
    }
}

#[derive(Debug)]
pub struct AttrBuilder {
    handle: String,
    pub(crate) infix: Option<Infix>,
}

impl AttrBuilder {
    pub fn new(handle: String) -> AttrBuilder {
        AttrBuilder {
            handle,
            infix: Some(Infix::new()),
        }
    }

    pub fn build(&mut self) -> Attr {
        Attr::new(
            std::mem::take(&mut self.handle),
            self.infix.take().unwrap().convert(),
        )
    }
}

#[derive(Debug)]
pub struct PropBuilder {
    handle: String,
    pub(crate) infix: Option<Infix>,
}

impl PropBuilder {
    pub fn new(handle: String) -> PropBuilder {
        PropBuilder {
            handle,
            infix: Some(Infix::new()),
        }
    }

    pub fn build(&mut self) -> Prop {
        Prop::new(
            std::mem::take(&mut self.handle),
            self.infix.take().unwrap().convert(),
        )
    }
}
