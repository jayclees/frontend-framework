use crate::expression::infix::Infix;
use crate::expression::postfix::Postfix;
use crate::tokenizer::token::ExprToken;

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
    Props(PropsFunction),
}

impl Function {
    pub fn from(str: &str) -> Option<Function> {
        match str {
            "text" => Some(Function::Text {
                infix: Infix::new(),
                postfix: None,
            }),
            "raw" => Some(Function::Raw {
                infix: Infix::new(),
                postfix: None,
            }),
            "extend" => Some(Function::Extend(Extend::new())),
            "yield" => Some(Function::Yield(Yield::new())),
            "include" => Some(Function::Include(Include::new())),
            "slot" => Some(Function::Slot(Slot::new())),
            "props" => Some(Function::Props(PropsFunction::new())),
            _ => None,
        }
    }

    pub(crate) fn process_expr_token(
        &mut self,
        option: &mut Option<ExprToken>,
    ) -> Result<(), String> {
        match self {
            Function::Text { infix, .. } => {
                infix.process(option.take().unwrap());
            }
            Function::Raw { infix, .. } => {
                infix.process(option.take().unwrap());
            }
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
            Function::Props(func) => {
                // must receive an array of tokens
                func.process_expr_token(option.take().unwrap())?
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
            Function::Props(_) => {}
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Extend {
    layout: Option<String>,
}

impl Extend {
    pub(crate) fn new() -> Extend {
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
    pub(crate) fn new() -> Yield {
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
    pub(crate) fn new() -> Slot {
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
    pub(crate) fn new() -> Include {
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

#[derive(Debug, Clone)]
pub(crate) struct PropsFunction {
    props: Vec<String>,
    receiving: PropsReceiving,
}

impl PropsFunction {
    pub(crate) fn new() -> PropsFunction {
        PropsFunction {
            props: vec![],
            receiving: PropsReceiving::ArrayOpen,
        }
    }

    pub(crate) fn process_expr_token(&mut self, expr_token: ExprToken) -> Result<(), String> {
        if matches!(expr_token, ExprToken::ArrayClose) {
            if matches!(self.receiving, PropsReceiving::ArrayOpen) {
                return Err("Invalid state".to_owned());
            }
            self.receiving = PropsReceiving::Done;
            return Ok(());
        }

        match self.receiving {
            PropsReceiving::ArrayOpen => {
                if !matches!(expr_token, ExprToken::ArrayOpen) {
                    return Err("Props function must take array of strings.".to_owned());
                }
                self.receiving = PropsReceiving::Strings;
            }
            PropsReceiving::Strings => match expr_token {
                ExprToken::String(_) => self.props.push(expr_token.string_trimmed()),
                ExprToken::ArrayItemSeparator => {}
                _ => return Err("Invalid state".to_owned()),
            },
            PropsReceiving::Done => {
                return Err("Props function takes a single array as an argument.".to_owned());
            }
        }

        Ok(())
    }

    pub(crate) fn take_props(&mut self) -> Vec<String> {
        std::mem::take(&mut self.props)
    }
}

#[derive(Debug, Clone)]
enum PropsReceiving {
    ArrayOpen,
    Strings,
    Done,
}
