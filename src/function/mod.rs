use crate::tokenizer::token::ExprToken;
use crate::tree_builder::infix::Infix;
use crate::tree_builder::postfix::Postfix;

#[derive(Debug, Clone)]
pub enum Function {
    Text {
        infix: Infix,
        postfix: Option<Postfix>,
    },
    Raw {
        infix: Infix,
        postfix: Option<Postfix>,
    },
    Extend(Extend),
    Yield(Yield),
    Slot(Slot),
    Include(Include),
}

impl Function {
    pub fn from(str: &str) -> Option<Function> {
        match str.as_ref() {
            "text" => Some(Function::Text {
                infix: Infix::new(),
                postfix: None,
            }),
            "raw" => Some(Function::Raw {
                infix: Infix::new(),
                postfix: None,
            }),
            "extend" => Some(Function::Extend(Extend::empty())),
            "yield" => Some(Function::Yield(Yield::empty())),
            "include" => Some(Function::Include(Include::empty())),
            "slot" => Some(Function::Slot(Slot::empty())),
            _ => None,
        }
    }

    pub(crate) fn process_expr_token(
        &mut self,
        option: &mut Option<ExprToken>,
    ) -> Result<(), String> {
        match self {
            Function::Text { infix, .. } => infix.add(option.take().unwrap()),
            Function::Raw { infix, .. } => infix.add(option.take().unwrap()),
            Function::Extend(func) => {
                if let ExprToken::String(_) = option.as_ref().unwrap() {
                    func.set_layout(option.as_ref().unwrap().string_trimmed());
                } else {
                    return Err("Extend function argument must be a string.".to_owned());
                };
            }
            Function::Yield(func) => {
                if let ExprToken::String(_) = option.as_ref().unwrap() {
                    func.set_name(option.as_ref().unwrap().string_trimmed());
                } else {
                    return Err("Yield function argument must be a string.".to_owned());
                };
            }
            Function::Slot(func) => {
                if let ExprToken::String(_) = option.as_ref().unwrap() {
                    func.set_name(option.as_ref().unwrap().string_trimmed());
                } else {
                    return Err("Slot function argument must be a string.".to_owned());
                };
            }
            Function::Include(func) => {
                if let ExprToken::String(_) = option.as_ref().unwrap() {
                    func.set_source(option.as_ref().unwrap().string_trimmed());
                } else {
                    return Err("Include function argument must be a string.".to_owned());
                };
            }
        }

        Ok(())
    }

    pub fn build(&mut self) {
        match self {
            Function::Text { infix, postfix } => {
                postfix.replace(infix.convert());
            }
            Function::Raw { infix, postfix } => {
                postfix.replace(infix.convert());
            }
            Function::Extend(_) => {}
            Function::Yield(_) => {}
            Function::Slot(_) => {}
            Function::Include(_) => {}
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Extend {
    layout: Option<String>,
}

impl Extend {
    pub(crate) fn empty() -> Extend {
        Extend { layout: None }
    }

    pub(crate) fn layout(&self) -> &String {
        self.layout.as_ref().unwrap()
    }

    pub(crate) fn set_layout(&mut self, layout: String) {
        if self.layout.is_some() {
            panic!("Cannot set layout twice.")
        }

        self.layout = Some(layout);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Yield {
    name: Option<String>,
}

impl Yield {
    pub(crate) fn empty() -> Yield {
        Yield { name: None }
    }

    pub(crate) fn name(&self) -> &String {
        self.name.as_ref().unwrap()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        if self.name.is_some() {
            panic!("Cannot set name twice.")
        }

        self.name = Some(name);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Slot {
    name: Option<String>,
}

impl Slot {
    pub(crate) fn empty() -> Slot {
        Slot { name: None }
    }

    pub(crate) fn name(&self) -> &String {
        self.name.as_ref().unwrap()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        if self.name.is_some() {
            panic!("Cannot set name twice.")
        }

        self.name = Some(name);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Include {
    source_path: Option<String>,
}

impl Include {
    pub(crate) fn empty() -> Include {
        Include { source_path: None }
    }

    pub(crate) fn set_source(&mut self, path: String) {
        if self.source_path.is_some() {
            panic!("Cannot set source_path twice.")
        }

        self.source_path = Some(path);
    }

    pub(crate) fn source(&self) -> Option<&String> {
        self.source_path.as_ref()
    }
}
