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
