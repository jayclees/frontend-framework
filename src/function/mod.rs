use crate::expression::postfix::Postfix;

#[derive(Debug, Clone)]
pub enum Function {
    Text(Postfix),
    Raw(Postfix),
    Extend(String),
    Yield(String),
    Slot(String),
    Include(String),
    Props(Vec<String>),
}

// #[derive(Debug, Clone)]
// pub(crate) struct Extend {
//     layout: String,
// }
//
// impl Extend {
//     pub(crate) fn new(layout: String) -> Extend {
//         Extend { layout }
//     }
//
//     pub(crate) fn layout(&self) -> &String {
//         &self.layout
//     }
// }
//
// #[derive(Debug, Clone)]
// pub(crate) struct Yield {
//     name: String,
// }
//
// impl Yield {
//     pub(crate) fn new(name: String) -> Yield {
//         Yield { name }
//     }
//
//     pub(crate) fn name(&self) -> &String {
//         self.name.as_ref().unwrap()
//     }
//
//     pub(crate) fn set_name(&mut self, name: String) {
//         if self.name.is_some() {
//             panic!("Cannot set name twice.")
//         }
//
//         self.name = Some(name);
//     }
// }
//
// #[derive(Debug, Clone)]
// pub(crate) struct Slot {
//     name: Option<String>,
// }
//
// impl Slot {
//     pub(crate) fn new() -> Slot {
//         Slot { name: None }
//     }
//
//     pub(crate) fn name(&self) -> &String {
//         self.name.as_ref().unwrap()
//     }
//
//     pub(crate) fn set_name(&mut self, name: String) {
//         if self.name.is_some() {
//             panic!("Cannot set name twice.")
//         }
//
//         self.name = Some(name);
//     }
// }
//
// #[derive(Debug, Clone)]
// pub(crate) struct Include {
//     source_path: Option<String>,
// }
//
// impl Include {
//     pub(crate) fn new() -> Include {
//         Include { source_path: None }
//     }
//
//     pub(crate) fn set_source(&mut self, path: String) {
//         if self.source_path.is_some() {
//             panic!("Cannot set source_path twice.")
//         }
//
//         self.source_path = Some(path);
//     }
//
//     pub(crate) fn source(&self) -> Option<&String> {
//         self.source_path.as_ref()
//     }
// }
//
// #[derive(Debug, Clone)]
// pub(crate) struct PropsFunction {
//     props: Vec<String>,
//     receiving: PropsReceiving,
// }
//
// impl PropsFunction {
//     pub(crate) fn new() -> PropsFunction {
//         PropsFunction {
//             props: vec![],
//             receiving: PropsReceiving::ArrayOpen,
//         }
//     }
//
//     pub(crate) fn process_expr_token(&mut self, expr_token: ExprToken) -> Result<(), String> {
//         if matches!(expr_token, ExprToken::ArrayClose) {
//             if matches!(self.receiving, PropsReceiving::ArrayOpen) {
//                 return Err("Invalid state".to_owned());
//             }
//             self.receiving = PropsReceiving::Done;
//             return Ok(());
//         }
//
//         match self.receiving {
//             PropsReceiving::ArrayOpen => {
//                 if !matches!(expr_token, ExprToken::ArrayOpen) {
//                     return Err("Props function must take array of strings.".to_owned());
//                 }
//                 self.receiving = PropsReceiving::Strings;
//             }
//             PropsReceiving::Strings => match expr_token {
//                 ExprToken::String(_) => self.props.push(expr_token.string_trimmed()),
//                 ExprToken::ArrayItemSeparator => {}
//                 _ => return Err("Invalid state".to_owned()),
//             },
//             PropsReceiving::Done => {
//                 return Err("Props function takes a single array as an argument.".to_owned());
//             }
//         }
//
//         Ok(())
//     }
//
//     pub(crate) fn take_props(&mut self) -> Vec<String> {
//         std::mem::take(&mut self.props)
//     }
// }
