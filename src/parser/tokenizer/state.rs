use crate::parser::tokenizer::State::*;
use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq)]
pub enum State {
    Start,
    ResolvingCommentType,
    ParsingLineComment,
    ParsingBlockComment,

    ParsingIdentifier,
    ResolvingIdentifier,
    ParsedBlockIdentifier,
    ParsedAttrIdentifier,

    ParsingBlock,
    ParsedAttrColon,

    ParsingDirective,
    ParsingDirectiveIdentifier,
    ParsedDirectiveIdentifier,
    ParsingDirectiveValue,
    DirectiveExprStart,
    ExpectDirectiveClose,

    // For directive...
    ExpectForItemVarParenthesisOpenOrVarStart,
    ParsedForParenthesisOpen,
    ExpectForItemVarParenthesisClose,
    ExpectForItemIndexVarStart,
    ParsingForItemIndexVar,
    ExpectForItemIndexComma,
    ParseForItemIndexVar,
    ExpectForItemVarStart,
    ParsingForItemVar,
    ParsingForInKeyword,
    ForIterExprStart,

    ParsingEventListenerOpen,
    ParsedEventListenerOpen,
    ParsingEventListenerIdentifier,
    ParsedEventListenerIdentifier,
    ParsedEventListenerColon,
    ParsingEventListenerHandler,

    // Functions
    ParsingFunctionIdentifier,
    ExpectFunctionParenthesisOpen,
    ParsingFunctionArgs,
    ExpectFunctionArgCommaOrClose,

    // Expressions
    ExprStart,
    ExprParsingNumber,
    ExprParsingFractionalNumber,
    ExprParsedNumber,
    ExprExpectStringStart,
    ExprParsingString,
    ExprParsedString,
    ExprParsingVarOrKeyword,
    ExprParsedVarOrKeyword,
    ExprParsingOperator,
    ExprParsedOperator,
    ExprParsedBracketOpen,
    ExprParsedParenthesisClose,
    ExprResolvingSlash,
    ExprResolvingDot,
    ExprParsedNegativeOperator,

    ParsedExpressionTokens,
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Start => "Start",
                ResolvingCommentType => "ResolvingCommentType",
                ParsingLineComment => "ParsingLineComment",
                ParsingBlockComment => "ParsingBlockComment",
                ParsingIdentifier => "ParsingIdentifier",
                ResolvingIdentifier => "ResolvingIdentifier",
                ParsedBlockIdentifier => "ParsedBlockIdentifier",
                ParsedAttrIdentifier => "ParsedAttrIdentifier",
                ParsingBlock => "ParsingBlock",
                ParsedAttrColon => "ParsedAttrColon",
                ParsingDirective => "ParsingDirective",
                ParsingDirectiveIdentifier => "ParsingDirectiveIdentifier",
                ParsedDirectiveIdentifier => "ParsedDirectiveIdentifier",
                ParsingDirectiveValue => "ParsingDirectiveValue",
                DirectiveExprStart => "DirectiveExprStart",
                ExpectDirectiveClose => "ExpectDirectiveClose",
                ExpectForItemVarParenthesisOpenOrVarStart =>
                    "ExpectForItemVarParenthesisOpenOrVarStart",
                ParsedForParenthesisOpen => "ParsedForParenthesisOpen",
                ExpectForItemVarParenthesisClose => "ExpectForItemVarParenthesisClose",
                ExpectForItemIndexVarStart => "ExpectForItemIndexVarStart",
                ParsingForItemIndexVar => "ParsingForItemIndexVar",
                ExpectForItemIndexComma => "ExpectForItemIndexComma",
                ParseForItemIndexVar => "ParseForItemIndexVar",
                ExpectForItemVarStart => "ExpectForItemVarStart",
                ParsingForItemVar => "ParsingForItemVar",
                ParsingForInKeyword => "ParsingForInKeyword",
                ForIterExprStart => "ForIterExprStart",
                ParsingEventListenerOpen => "ParsingEventListenerOpen",
                ParsedEventListenerOpen => "ParsedEventListenerOpen",
                ParsingEventListenerIdentifier => "ParsingEventListenerIdentifier",
                ParsedEventListenerIdentifier => "ParsedEventListenerIdentifier",
                ParsedEventListenerColon => "ParsedEventListenerColon",
                ParsingEventListenerHandler => "ParsingEventListenerHandler",
                ParsingFunctionIdentifier => "ParsingFunctionIdentifier",
                ExpectFunctionParenthesisOpen => "ExpectFunctionParenthesisOpen",
                ParsingFunctionArgs => "ParsingFunctionArgs",
                ExpectFunctionArgCommaOrClose => "ExpectFunctionArgCommaOrClose",
                ExprStart => "ExprStart",
                ExprParsingNumber => "ExprParsingNumber",
                ExprParsingFractionalNumber => "ExprParsingFractionalNumber",
                ExprParsedNumber => "ExprParsedNumber",
                ExprExpectStringStart => "ExprExpectStringStart",
                ExprParsingString => "ExprParsingString",
                ExprParsedString => "ExprParsedString",
                ExprParsingVarOrKeyword => "ExprParsingVarOrKeyword",
                ExprParsedVarOrKeyword => "ExprParsedVarOrKeyword",
                ExprParsingOperator => "ExprParsingOperator",
                ExprParsedOperator => "ExprParsedOperator",
                ExprParsedBracketOpen => "ExprParsedBracketOpen",
                ExprParsedParenthesisClose => "ExprParsedParenthesisClose",
                ExprResolvingSlash => "ExprResolvingSlash",
                ExprResolvingDot => "ExprResolvingDot",
                ExprParsedNegativeOperator => "ExprParsedNegativeOperator",
                ParsedExpressionTokens => "ParsedExpressionTokens",
            }
        )
    }
}

pub(super) enum Pipe {
    // Dummy pipe that will trigger "unimplemented" to mark unhandled tokenizer states
    #[allow(clippy::upper_case_acronyms)]
    UNIMPLEMENTED,

    ExpectIdentifierStart,
    ParseIdentifierChar,
    ResolveIdentifierType,

    ExpectCommentStart,
    ResolveCommentType,
    ParseLineComment,
    ParseBlockComment,

    ExpectBlockOpen,
    ExpectBlockClose,

    ExpectFunctionStart,
    ParseFunctionIdentifier,
    ExpectFunctionParenthesisOpen,
    ExpectFunctionArgComma,

    ExpectDirectiveOpen,
    ExpectDirectiveIdentifierStart,
    ParseDirectiveIdentifier,
    ExpectDirectiveColon,
    SetStateForDirectiveValue,
    ExpectDirectiveClose,

    ExpectForItemVarStart,
    ExpectForItemParenthesisOpen,
    ExpectForIndexItemVarStart,
    ParseForItemIndexVar,
    ExpectForItemIndexComma,
    ParseForItemVar,
    ParseForInKeyword,

    ExpectEventListenerOpenStart,
    ParseEventListenerOpen,
    ExpectEventListenerIdentifierStart,
    ParseEventListenerIdentifier,
    ExpectEventListenerIdentifierColon,
    ExpectEventListenerHandlerStart,
    ParseEventListenerHandler,
    ExpectEventListenerClose,

    ExpectAttrColon,
    ExpectAttrSeparator,

    // Expressions
    ExpectOperandStart,
    ExpectNumberStart,
    ExpectParenthesisOpen,
    ExpectStringStart,
    ParseString,
    ParseNumber,
    ParseVarOrKeyword,
    ParseOperator,
    ExpectPropAccessor,
    ExpectBracketAccessorOpen,
    ExpectBracketAccessorClose,
    // ExpectFunctionArgsOpen,
    // ExpectFunctionArgsClose,
    ExpectNegativeOperator,
    ExpectOperatorStart,
    ExpectParenthesisClose,
    ExpectSlash,
    ExpectDot,
    ExpectBracketOpen,
    ResolveDot,
    ResolveSlash,
    ExpectFractionalNumberStart,
    ParseFractionalNumber,
    ExpectConcatenationOperator,
}
