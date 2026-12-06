use std::collections::HashMap;
use crate::parser::tokenizer::directive::extends_directive::{ExtendsDirective, SectionDirective};

struct Tree {
    extends_directive: ExtendsDirective,
    sections: HashMap<String, SectionDirective>
}
