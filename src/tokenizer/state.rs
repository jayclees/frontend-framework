use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq, Clone)]
#[allow(unused)]
pub enum State {
    Start,
    ResolvingCommentType,
    ParsingLineComment,
    ParsingBlockComment,

    ParsingIdentifier,
    ResolvingIdentifier,
    ParsedBlockIdentifier,

    ParsingBlock,

    ParsedAttrIdentifier,
    ParsedAttrColon,

    ParsingPropIdentifier,
    ExpectPropColon,
    ParsedPropColon,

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
    ParsingJavascriptSeparator,
    GatheringJavaScript,
}

impl Display for State {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                State::Start => "Start",
                State::ResolvingCommentType => "ResolvingCommentType",
                State::ParsingLineComment => "ParsingLineComment",
                State::ParsingBlockComment => "ParsingBlockComment",
                State::ParsingIdentifier => "ParsingIdentifier",
                State::ResolvingIdentifier => "ResolvingIdentifier",
                State::ParsedBlockIdentifier => "ParsedBlockIdentifier",
                State::ParsingBlock => "ParsingBlock",
                State::ParsedAttrIdentifier => "ParsedAttrIdentifier",
                State::ParsedAttrColon => "ParsedAttrColon",
                State::ParsingPropIdentifier => "ParsingPropIdentifier",
                State::ExpectPropColon => "ExpectPropColon",
                State::ParsedPropColon => "ParsedPropColon",
                State::ParsingDirective => "ParsingDirective",
                State::ParsingDirectiveIdentifier => "ParsingDirectiveIdentifier",
                State::ParsedDirectiveIdentifier => "ParsedDirectiveIdentifier",
                State::ParsingDirectiveValue => "ParsingDirectiveValue",
                State::DirectiveExprStart => "DirectiveExprStart",
                State::ExpectDirectiveClose => "ExpectDirectiveClose",
                State::ExpectForItemVarParenthesisOpenOrVarStart => "ExpectForItemVarParenthesisOpenOrVarStart",
                State::ParsedForParenthesisOpen => "ParsedForParenthesisOpen",
                State::ExpectForItemVarParenthesisClose => "ExpectForItemVarParenthesisClose",
                State::ExpectForItemIndexVarStart => "ExpectForItemIndexVarStart",
                State::ParsingForItemIndexVar => "ParsingForItemIndexVar",
                State::ExpectForItemIndexComma => "ExpectForItemIndexComma",
                State::ParseForItemIndexVar => "ParseForItemIndexVar",
                State::ExpectForItemVarStart => "ExpectForItemVarStart",
                State::ParsingForItemVar => "ParsingForItemVar",
                State::ParsingForInKeyword => "ParsingForInKeyword",
                State::ForIterExprStart => "ForIterExprStart",
                State::ParsingEventListenerOpen => "ParsingEventListenerOpen",
                State::ParsedEventListenerOpen => "ParsedEventListenerOpen",
                State::ParsingEventListenerIdentifier => "ParsingEventListenerIdentifier",
                State::ParsedEventListenerIdentifier => "ParsedEventListenerIdentifier",
                State::ParsedEventListenerColon => "ParsedEventListenerColon",
                State::ParsingFunctionIdentifier => "ParsingFunctionIdentifier",
                State::ExpectFunctionParenthesisOpen => "ExpectFunctionParenthesisOpen",
                State::ParsingFunctionArgs => "ParsingFunctionArgs",
                State::ExpectFunctionArgCommaOrClose => "ExpectFunctionArgCommaOrClose",
                State::ExprStart => "ExprStart",
                State::ExprParsingNumber => "ExprParsingNumber",
                State::ExprParsingFractionalNumber => "ExprParsingFractionalNumber",
                State::ExprParsedNumber => "ExprParsedNumber",
                State::ExprExpectStringStart => "ExprExpectStringStart",
                State::ExprParsingString => "ExprParsingString",
                State::ExprParsedString => "ExprParsedString",
                State::ExprParsingVarOrKeyword => "ExprParsingVarOrKeyword",
                State::ExprParsedVarOrKeyword => "ExprParsedVarOrKeyword",
                State::ExprParsingOperator => "ExprParsingOperator",
                State::ExprParsedOperator => "ExprParsedOperator",
                State::ExprParsedBracketOpen => "ExprParsedBracketOpen",
                State::ExprParsedParenthesisClose => "ExprParsedParenthesisClose",
                State::ExprResolvingSlash => "ExprResolvingSlash",
                State::ExprResolvingDot => "ExprResolvingDot",
                State::ExprParsedNegativeOperator => "ExprParsedNegativeOperator",
                State::ParsedExpressionTokens => "ParsedExpressionTokens",
                State::ParsingJavascriptSeparator => "ParsingJavascriptSeparator",
                State::GatheringJavaScript => "GatheringJavaScript",
            }
        )
    }
}

#[allow(unused)]
pub(crate) enum Pipe {
    // Dummy pipe that will trigger "unimplemented" to mark unhandled tokenizer states
    #[allow(clippy::upper_case_acronyms)]
    UNIMPLEMENTED,
    #[allow(clippy::upper_case_acronyms)]
    NOOP,

    ExpectIdentifierStart,
    ParseIdentifierChar,
    ResolveIdentifierType,

    ExpectCommentStart,
    ResolveCommentType,
    ParseLineComment,
    ParseBlockComment,

    ExpectBlockOpen,
    ExpectBlockItemSeparator,
    ExpectBlockClose,

    ExpectPropStart,
    ParsePropIdentifier,
    ExpectPropColon,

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
    ExpectEventListenerClose,

    ExpectAttrColon,

    // Expressions
    ExpectOperandStart,
    ExpectNumberStart,
    ExpectParenthesisOpen,
    ExpectStringStart,
    ParseString,
    ParseNumber,
    ParseVarOrKeyword,
    ParseOperator,
    ExpectVarAccessor,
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

    // JavaScript section
    ExpectJavaScriptSeparatorStart,
    ParseJavaScriptSeparator,
    GatherJavaScript,
    ExpectForItemParenthesisClose,
    ExpectFunctionParenthesisClose,
}
