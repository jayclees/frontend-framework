use std::fmt::{Display, Formatter};

#[derive(Debug)]
pub struct Token {
    start: usize,
    end: usize,
    line: usize,
    column: usize,
    kind: Option<Kind>,
}

impl Token {
    pub fn new(start: usize, kind: Kind, line: usize, column: usize) -> Token {
        // match and validate start/end with token len

        if kind.len() == 0 {
            panic!(
                "Token should not be 0 length. Kind: {}, cursor: {}",
                kind, start
            )
        }

        Token {
            start,
            end: start + kind.len(),
            line,
            column,
            kind: Some(kind),
        }
    }

    pub fn start(&self) -> usize {
        self.start
    }

    pub fn end(&self) -> usize {
        self.end
    }

    pub fn line(&self) -> usize {
        self.line
    }

    pub fn column(&self) -> usize {
        self.column
    }

    pub fn kind(&self) -> &Kind {
        self.kind.as_ref().unwrap()
    }

    pub(crate) fn set_kind(&mut self, kind: Kind) {
        self.kind.replace(kind);
    }

    pub fn kind_mut(&mut self) -> &mut Option<Kind> {
        &mut self.kind
    }

    pub fn kind_take(&mut self) -> Kind {
        self.kind.take().unwrap()
    }
}

#[derive(Debug)]
pub enum Kind {
    // Keyword(KeywordEnum),
    BlockIdentifier(String),
    LineComment(String),
    BlockComment(String),
    BlockOpen,
    BlockItemSeparator,
    BlockClose,
    AttrIdentifier(String),
    AttrColon,
    ExprToken(ExprToken),

    // Props...
    PropIdentifier(String),
    PropColon,

    // Directives...
    DirectiveOpen,
    DirectiveClose,
    DirectiveIdentifier(String),
    DirectiveColon,
    DirectiveValue(String),

    // Event listeners...
    EventListenerOpen,
    EventListenerClose,
    EventListenerIdentifier(String),
    EventListenerColon,
    EventListenerHandlerIdentifier(String),
    EventListenerHandlerOpen,
    EventListenerHandlerArgSeparator,
    EventListenerHandlerClose,

    // Functions...
    FunctionIdentifierSymbol,
    FunctionIdentifier(String),
    FunctionParenthesisOpen,
    FunctionParenthesisClose,
    FunctionArgSeparator,

    // For directive...
    ForDirectiveParenthesisOpen,
    ForDirectiveParenthesisClose,
    ForDirectiveInKeyword,
    ForDirectiveIndexComma,

    // Etc...
    JavaScriptSectionSeparator,
    JavaScript(String),
}

impl Kind {
    pub fn symbol(&self) -> &str {
        match self {
            Kind::BlockIdentifier(str)
            | Kind::LineComment(str)
            | Kind::BlockComment(str)
            | Kind::AttrIdentifier(str)
            | Kind::PropIdentifier(str)
            | Kind::DirectiveIdentifier(str)
            | Kind::DirectiveValue(str)
            | Kind::EventListenerHandlerIdentifier(str)
            | Kind::EventListenerIdentifier(str)
            | Kind::FunctionIdentifier(str)
            | Kind::JavaScript(str) => str,

            Kind::BlockOpen => "{",
            Kind::BlockClose => "}",
            Kind::FunctionIdentifierSymbol => "@",
            Kind::FunctionParenthesisOpen => "(",
            Kind::FunctionParenthesisClose => ")",
            Kind::FunctionArgSeparator => ",",
            Kind::AttrColon => ":",
            Kind::BlockItemSeparator => ",",
            Kind::PropColon => ",",
            Kind::DirectiveOpen => "[",
            Kind::DirectiveClose => "]",
            Kind::EventListenerOpen => "@[",
            Kind::EventListenerClose => "]",
            Kind::EventListenerColon => ":",
            Kind::EventListenerHandlerOpen => "(",
            Kind::EventListenerHandlerArgSeparator => ",",
            Kind::EventListenerHandlerClose => ")",
            Kind::DirectiveColon => ":",
            Kind::ForDirectiveParenthesisOpen => "(",
            Kind::ForDirectiveParenthesisClose => ")",
            Kind::ForDirectiveInKeyword => "in",
            Kind::ForDirectiveIndexComma => ",",
            Kind::JavaScriptSectionSeparator => "'''js",

            Kind::ExprToken(expr) => expr.symbol(),
        }
    }

    pub fn len(&self) -> usize {
        self.symbol().len()
    }
}

impl Display for Kind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match &self {
            Kind::BlockIdentifier(str) => write!(f, "BlockIdentifier({str})"),
            Kind::LineComment(str) => write!(f, "LineComment({str})"),
            Kind::BlockComment(str) => write!(f, "BlockComment({str})"),
            Kind::BlockOpen => write!(f, "BlockOpen"),
            Kind::BlockClose => write!(f, "BlockClose"),
            Kind::AttrIdentifier(str) => write!(f, "AttrIdentifier({str})"),
            Kind::AttrColon => write!(f, "AttrColon"),
            Kind::BlockItemSeparator => write!(f, "BlockItemSeparator"),
            Kind::ExprToken(expr) => write!(f, "ExpressionToken({expr})"),
            Kind::PropIdentifier(str) => write!(f, "PropIdentifier({str})"),
            Kind::PropColon => write!(f, "PropColon"),
            Kind::DirectiveOpen => write!(f, "DirectiveOpen"),
            Kind::DirectiveClose => write!(f, "DirectiveClose"),
            Kind::DirectiveIdentifier(str) => write!(f, "DirectiveIdentifier({str})"),
            Kind::DirectiveColon => write!(f, "DirectiveColon"),
            Kind::DirectiveValue(str) => write!(f, "DirectiveValue({str})"),
            Kind::EventListenerOpen => write!(f, "EventListenerOpen"),
            Kind::EventListenerClose => write!(f, "EventListenerClose"),
            Kind::EventListenerIdentifier(str) => write!(f, "EventListenerIdentifier({str})"),
            Kind::EventListenerColon => write!(f, "EventListenerColon"),
            Kind::FunctionIdentifierSymbol => write!(f, "FunctionIdentifierSymbol"),
            Kind::FunctionIdentifier(str) => write!(f, "FunctionIdentifier({str})"),
            Kind::FunctionParenthesisOpen => write!(f, "ForDirectiveParenthesisOpen"),
            Kind::FunctionParenthesisClose => write!(f, "ForDirectiveParenthesisClose"),
            Kind::FunctionArgSeparator => write!(f, "FunctionArgSeparator"),
            Kind::ForDirectiveParenthesisOpen => write!(f, "ForDirectiveParenthesisOpen"),
            Kind::ForDirectiveParenthesisClose => write!(f, "ForDirectiveParenthesisClose"),
            Kind::ForDirectiveInKeyword => write!(f, "ForDirectiveInKeyword"),
            Kind::ForDirectiveIndexComma => write!(f, "ForDirectiveIndexComma"),
            Kind::JavaScriptSectionSeparator => write!(f, "JavaScriptSectionSeparator"),
            Kind::JavaScript(js) => write!(f, "JavaScript({js})"),
            Kind::EventListenerHandlerIdentifier(str) => {
                write!(f, "EventListenerHandlerIdentifier({str})")
            }
            Kind::EventListenerHandlerOpen => write!(f, "EventListenerHandlerOpen"),
            Kind::EventListenerHandlerArgSeparator => write!(f, "EventListenerHandlerArgSeparator"),
            Kind::EventListenerHandlerClose => write!(f, "EventListenerHandlerClose"),
        }
    }
}

#[derive(Debug, PartialEq, Clone)]
pub enum ExprToken {
    String(String),
    Number(String),
    Operator(Operator),
    Var(String),
    FieldAccessorVar(String),
    FieldAccessorDot,
    UnresolvedDot,
    BracketAccessorOpen,
    BracketAccessorClose,
    FunctionArgsOpen,
    FunctionArgsClose,
    // Methods...
    MethodArgOpen,
    MethodArgSeparator,
    MethodArgClose,
    ArrayOpen,
    ArrayClose,
    ArrayItemSeparator,
    True,
    False,
    Null,
}

impl ExprToken {
    // todo use these in tests to match tokens
    pub(crate) fn symbol(&self) -> &str {
        match self {
            ExprToken::String(str)
            | ExprToken::Number(str)
            | ExprToken::Var(str)
            | ExprToken::FieldAccessorVar(str) => str,
            ExprToken::Operator(op) => op.symbol(),
            ExprToken::FieldAccessorDot => ".",
            ExprToken::UnresolvedDot => ".",
            ExprToken::BracketAccessorOpen => "[",
            ExprToken::BracketAccessorClose => "]",
            ExprToken::FunctionArgsOpen => "(",
            ExprToken::FunctionArgsClose => ")",
            ExprToken::ArrayOpen => "[",
            ExprToken::ArrayClose => "]",
            ExprToken::ArrayItemSeparator => ",",
            ExprToken::True => "true",
            ExprToken::False => "false",
            ExprToken::Null => "null",
            ExprToken::MethodArgOpen => "(",
            ExprToken::MethodArgSeparator => ",",
            ExprToken::MethodArgClose => ")",
        }
    }

    pub(crate) fn string_trimmed(&self) -> String {
        match self {
            ExprToken::String(string) => {
                let mut string = string.clone();
                // todo process escape slashes
                string.pop();
                string.remove(0);
                string
            }
            _ => unreachable!(),
        }
    }

    pub(crate) fn unwrap_op(self) -> Operator {
        match self {
            ExprToken::Operator(op) => op,
            _ => unreachable!(),
        }
    }
}

impl Display for ExprToken {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            ExprToken::String(str) => write!(f, "String({str})"),
            ExprToken::Number(str) => write!(f, "Number({str})"),
            ExprToken::Operator(op) => write!(f, "Operator({op})"),
            ExprToken::Var(str) => write!(f, "Var({str})"),
            ExprToken::FieldAccessorVar(str) => write!(f, "FieldAccessorVar({str})"),
            ExprToken::FieldAccessorDot => write!(f, "FieldAccessorDot"),
            ExprToken::UnresolvedDot => write!(f, "UnresolvedDot"),
            ExprToken::BracketAccessorOpen => write!(f, "BracketAccessorOpen"),
            ExprToken::BracketAccessorClose => write!(f, "BracketAccessorClose"),
            ExprToken::FunctionArgsOpen => write!(f, "FunctionArgsOpen"),
            ExprToken::FunctionArgsClose => write!(f, "FunctionArgsClose"),
            ExprToken::ArrayOpen => write!(f, "ArrayOpen"),
            ExprToken::ArrayClose => write!(f, "ArrayClose"),
            ExprToken::ArrayItemSeparator => write!(f, "ArrayItemSeparator"),
            ExprToken::True => write!(f, "True"),
            ExprToken::False => write!(f, "False"),
            ExprToken::Null => write!(f, "Null"),
            ExprToken::MethodArgOpen => write!(f, "MethodArgOpen"),
            ExprToken::MethodArgSeparator => write!(f, "MethodArgSeparator"),
            ExprToken::MethodArgClose => write!(f, "MethodArgClose"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Operator {
    // Arithmetic
    Plus,
    Minus,
    Multiply,
    Divide,
    Power, // ^x
    Modulus,

    // Assignment operators
    Assign,      // =
    Increment,   // ++
    Decrement,   // --
    IncrementBy, // +=
    DecrementBy, // -=
    MultiplyBy,  // *=
    DivideBy,    // /=

    // Comparisons
    EqualTo,
    NotEqualTo,
    GreaterThan,
    GreaterThanOrEqualTo,
    LessThan,
    LessThanOrEqualTo,

    // Parentheses
    ParenthesisOpen,
    ParenthesisClose,

    // Logical
    And,
    Or,
    Not,
}

impl Operator {
    pub(crate) fn is_operator_char(char: char) -> bool {
        ['+', '-', '*', '/', '%', '=', '<', '>', '!', '&', '|'].contains(&char)
    }

    pub(crate) fn get_match(buf: &str) -> OperatorMatchResult {
        match buf {
            "+" => OperatorMatchResult::Matched(Operator::Plus),
            "-" => OperatorMatchResult::Matched(Operator::Minus),
            "*" => OperatorMatchResult::MultipleMatches,
            "**" => OperatorMatchResult::Matched(Operator::Power),
            "/" => OperatorMatchResult::Matched(Operator::Divide),
            "%" => OperatorMatchResult::Matched(Operator::Modulus),
            // Warning: Do not check for parenthesis here. This will be handled in main pipeline.
            // "(" => OperatorMatchResult::Matched(Operator::ParenthesisOpen),
            // ")" => OperatorMatchResult::Matched(Operator::ParenthesisClose),
            _ => OperatorMatchResult::None,
        }
    }

    pub(crate) fn get_exact(buf: &str) -> Option<Operator> {
        match buf {
            "+" => Some(Operator::Plus),
            "-" => Some(Operator::Minus),
            "*" => Some(Operator::Multiply),
            "**" => Some(Operator::Power),
            "/" => Some(Operator::Divide),
            // Warning: Do not check for parenthesis here. This will be handled in main pipeline.
            // "(" => Some(Operator::ParenthesisOpen),
            // ")" => Some(Operator::ParenthesisClose),
            _ => None,
        }
    }

    pub(crate) fn symbol(&self) -> &'static str {
        match self {
            Operator::Plus => "+",
            Operator::Minus => "-",
            Operator::Multiply => "*",
            Operator::Divide => "/",
            Operator::Power => "**",
            Operator::Modulus => "%",
            Operator::Assign => "=",
            Operator::Increment => "++",
            Operator::Decrement => "--",
            Operator::IncrementBy => "+=",
            Operator::DecrementBy => "-=",
            Operator::MultiplyBy => "*=",
            Operator::DivideBy => "/=",
            Operator::EqualTo => "==",
            Operator::NotEqualTo => "!=",
            Operator::GreaterThan => ">",
            Operator::GreaterThanOrEqualTo => ">=",
            Operator::LessThan => "<",
            Operator::LessThanOrEqualTo => "<=",
            Operator::ParenthesisOpen => "(",
            Operator::ParenthesisClose => ")",
            Operator::And => "&&",
            Operator::Or => "||",
            Operator::Not => "!",
        }
    }

    pub fn precedence(&self) -> u8 {
        match self {
            Operator::ParenthesisOpen => 1,
            Operator::Plus => 2,
            Operator::Minus => 2,
            Operator::Multiply => 3,
            Operator::Divide => 3,
            Operator::Modulus => 3,
            Operator::Power => 4,
            Operator::ParenthesisClose => unimplemented!(),
            Operator::Assign => unimplemented!(),
            Operator::Increment => unimplemented!(),
            Operator::Decrement => unimplemented!(),
            Operator::IncrementBy => unimplemented!(),
            Operator::DecrementBy => unimplemented!(),
            Operator::MultiplyBy => unimplemented!(),
            Operator::DivideBy => unimplemented!(),
            Operator::EqualTo => unimplemented!(),
            Operator::NotEqualTo => unimplemented!(),
            Operator::GreaterThan => unimplemented!(),
            Operator::GreaterThanOrEqualTo => unimplemented!(),
            Operator::LessThan => unimplemented!(),
            Operator::LessThanOrEqualTo => unimplemented!(),
            Operator::And => unimplemented!(),
            Operator::Or => unimplemented!(),
            Operator::Not => unimplemented!(),
        }
    }
}

impl Display for Operator {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Operator::Plus => write!(f, "Plus"),
            Operator::Minus => write!(f, "Minus"),
            Operator::Multiply => write!(f, "Multiply"),
            Operator::Divide => write!(f, "Divide"),
            Operator::Power => write!(f, "Power"),
            Operator::Modulus => write!(f, "Modulus"),
            Operator::Assign => write!(f, "Assign"),
            Operator::Increment => write!(f, "Increment"),
            Operator::Decrement => write!(f, "Decrement"),
            Operator::IncrementBy => write!(f, "IncrementBy"),
            Operator::DecrementBy => write!(f, "DecrementBy"),
            Operator::MultiplyBy => write!(f, "MultiplyBy"),
            Operator::DivideBy => write!(f, "DivideBy"),
            Operator::EqualTo => write!(f, "EqualTo"),
            Operator::NotEqualTo => write!(f, "NotEqualTo"),
            Operator::GreaterThan => write!(f, "GreaterThan"),
            Operator::GreaterThanOrEqualTo => write!(f, "GreaterThanOrEqualTo"),
            Operator::LessThan => write!(f, "LessThan"),
            Operator::LessThanOrEqualTo => write!(f, "LessThanOrEqualTo"),
            Operator::ParenthesisOpen => write!(f, "ParenthesisOpen"),
            Operator::ParenthesisClose => write!(f, "ParenthesisClose"),
            Operator::And => write!(f, "And"),
            Operator::Or => write!(f, "Or"),
            Operator::Not => write!(f, "Not"),
        }
    }
}

pub(crate) enum OperatorMatchResult {
    Matched(Operator),
    MultipleMatches,
    None,
}
