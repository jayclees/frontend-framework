use std::fmt::{Display, Formatter};

#[derive(Debug, PartialEq, Clone)]
pub enum State {
    Start,
    ResolvingCommentType,
    ParsingLineComment,
    ParsingBlockComment,

    ParsingIdentifier,
    ResolvingIdentifier,
    ParsedBlockIdentifier,

    ParsingBlock,

    // Attributes...
    ParsedAttrIdentifier,
    ParsedAttrColon,

    // Props...
    ParsingPropIdentifier,
    ExpectPropColon,
    ParsedPropColon,

    // Directives...
    ParsingDirective,
    ParsingDirectiveIdentifier,
    ParsedDirectiveIdentifier,
    DirectiveExprStart,
    ExpectDirectiveClose,

    // For directive...
    ExpectForItemVarParenthOrVarStart,
    ParsedForParenthesisOpen,
    ExpectForItemVarParenthesisClose,
    ExpectForItemIndexVarStart,
    ParsingForItemIndexVar,
    ExpectForItemIndexComma,
    ExpectForItemVarStart,
    ParsingForItemVar,
    ParsingForInKeyword,
    ForIterExprStart,

    // Event listeners...
    ParsingListenerOpen,
    ParsedListenerOpen,
    ParsingListenerIdentifier,
    ParsedListenerIdentifier,
    ExpectListenerHandlerStart,
    ParsingListenerHandlerIdentifier,
    ExpectListenerHandlerArgsOpen,
    ParsingListenerHandlerArgs,
    ExpectListenerClose,

    // Functions
    ParsingFunctionIdentifier,
    ExpectFunctionParenthesisOpen,
    ParsingFunctionArgs,

    // Expressions
    ExprParsingNumber,
    ExprParsingFractionalNumber,
    ExprParsedNumber,
    ExprExpectStringStart,
    ExprParsingString,
    ExprParsedString,
    ExprExpectVarOrKeywordStart,
    ExprParsingVarOrKeyword,
    ExprParsedVarOrKeyword,
    ExprParsingOperator,
    ExprParsedOperator,
    ExprParsedBracketOpen,
    ExprParsedParenthesisOpen,
    ExprParsedParenthesisClose,
    ExprResolvingDot,
    ExprParsedNegativeOperator,
    ExprParsingArray,
    ExprParsedArray,

    // Methods
    ParsingMethodArgs,
    ParsedMethod,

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
                State::DirectiveExprStart => "DirectiveExprStart",
                State::ExpectDirectiveClose => "ExpectDirectiveClose",
                State::ExpectForItemVarParenthOrVarStart => "ExpectForItemVarParenthOrVarStart",
                State::ParsedForParenthesisOpen => "ParsedForParenthesisOpen",
                State::ExpectForItemVarParenthesisClose => "ExpectForItemVarParenthesisClose",
                State::ExpectForItemIndexVarStart => "ExpectForItemIndexVarStart",
                State::ParsingForItemIndexVar => "ParsingForItemIndexVar",
                State::ExpectForItemIndexComma => "ExpectForItemIndexComma",
                State::ExpectForItemVarStart => "ExpectForItemVarStart",
                State::ParsingForItemVar => "ParsingForItemVar",
                State::ParsingForInKeyword => "ParsingForInKeyword",
                State::ForIterExprStart => "ForIterExprStart",
                State::ParsingListenerOpen => "ParsingListenerOpen",
                State::ParsedListenerOpen => "ParsedListenerOpen",
                State::ParsingListenerIdentifier => "ParsingListenerIdentifier",
                State::ParsedListenerIdentifier => "ParsedListenerIdentifier",
                State::ExpectListenerHandlerStart => "ExpectListenerHandlerStart",
                State::ParsingListenerHandlerIdentifier => "ParsingListenerHandlerIdentifier",
                State::ParsingListenerHandlerArgs => "ParsingListenerHandlerArgs",
                State::ParsingFunctionIdentifier => "ParsingFunctionIdentifier",
                State::ExpectFunctionParenthesisOpen => "ExpectFunctionParenthesisOpen",
                State::ParsingFunctionArgs => "ParsingFunctionArgs",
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
                State::ExprParsedParenthesisOpen => "ExprParsedParenthesisOpen",
                State::ExprParsedParenthesisClose => "ExprParsedParenthesisClose",
                State::ExprResolvingDot => "ExprResolvingDot",
                State::ExprParsedNegativeOperator => "ExprParsedNegativeOperator",
                State::ExprParsingArray => "ExprParsingArray",
                State::ExprParsedArray => "ExprParsedArray",
                State::ParsingJavascriptSeparator => "ParsingJavascriptSeparator",
                State::GatheringJavaScript => "GatheringJavaScript",
                State::ExpectListenerHandlerArgsOpen => "ExpectListenerHandlerArgsOpen",
                State::ExpectListenerClose => "ExpectListenerClose",
                State::ParsingMethodArgs => "ParsingMethodArgs",
                State::ExprExpectVarOrKeywordStart => "ExprExpectVarOrKeywordStart",
                State::ParsedMethod => "ParsedMethod",
            }
        )
    }
}

#[derive(Debug, Clone)]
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
    ExpectAttrColon,
    ExpectSeparator,
    ExpectBlockClose,

    ExpectPropStart,
    ParsePropIdentifier,
    ExpectPropColon,

    ExpectFunctionStart,
    ParseFunctionIdentifier,
    ExpectFunctionParenthesisOpen,
    ExpectFunctionArgSeparator,

    ExpectDirectiveOpen,
    ExpectDirectiveIdentifierStart,
    ParseDirectiveIdentifier,
    ExpectDirectiveColon,
    ExpectDirectiveClose,

    ExpectForItemVarStart,
    ExpectForItemParenthesisOpen,
    ExpectForItemParenthesisClose,
    ExpectForIndexItemVarStart,
    ParseForItemIndexVar,
    ExpectForItemIndexComma,
    ParseForItemVar,
    ParseForInKeyword,

    ExpectListenerOpenStart,
    ParseListenerOpen,
    ExpectListenerIdentifierStart,
    ParseListenerIdentifier,
    ExpectListenerIdentifierColon,
    ExpectListenerHandlerStart,
    ExpectListenerHandlerArgsOpen,
    ExpectListenerHandlerArgsClose,
    ParseListenerHandlerIdentifier,
    ExpectListenerHandlerArgsSeparator,
    ExpectListenerClose,

    // Expressions
    ExpectNumberStart,
    ExpectStringStart,
    ExpectVarOrKeywordStart,
    ExpectExprParenthesisOpen,
    ParseString,
    ParseNumber,
    ParseVarOrKeyword,
    ParseOperator,
    ExpectVarAccessor,
    // ExpectFunctionArgsOpen,
    // ExpectFunctionArgsClose,
    ExpectNegativeOperator,
    ExpectOperatorStart,
    ExpectExprParenthesisClose,
    ExpectSlash,
    ExpectDot,
    ResolveDot,
    ExpectFractionalNumberStart,
    ParseFractionalNumber,
    ExpectConcatenationOperator,
    ExpectArrayOpen,
    ExpectArrayClose,
    ExpectArrayItemSeparator,

    // Methods
    ExpectMethodAccessorDot,
    ExpectMethodArgsOpen,
    ExpectMethodArgSeparator,
    ExpectMethodArgsClose,

    // JavaScript section
    ExpectJavaScriptSeparatorStart,
    ParseJavaScriptSeparator,
    GatherJavaScript,
    ExpectFunctionArgsClose,
}
