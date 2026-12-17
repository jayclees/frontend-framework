pub(crate) mod event_listener;
mod helper;
mod state;
pub(crate) mod token;

use crate::directive::{Directive, DirectiveValueType};
use crate::error::ErrorType;
use crate::tokenizer::helper::{
    is_valid_var_char, is_valid_var_start, most_recent_parenthesis_open,
};
use crate::tokenizer::state::Pipe;
use crate::tokenizer::token::{ExprToken, Operator, OperatorMatchResult};
use state::State;
use std::assert_matches;
use std::cell::RefCell;
use std::fs::{OpenOptions, read_to_string};
use std::io::Write;
use std::path::PathBuf;
use token::{Kind, Token};
// todo: implement Action struct (for things like event handlers)
// todo: implement Expression struct (for directives like [if: $expr]

pub struct Tokenizer {
    source_path: Option<PathBuf>,
    source_string: Option<String>,
    source_static: Option<&'static str>,
    state_history: Vec<State>,
    char: char,
    cursor: usize,
    line: usize,
    column: usize,
    buf: String,
    buf_start: Option<usize>,
    tokens: Vec<Token>,
    active_directive: Option<Directive>,
}

impl Tokenizer {
    pub fn new(source: PathBuf) -> Tokenizer {
        Tokenizer {
            source_path: Some(source),
            source_string: None,
            source_static: None,
            state_history: vec![State::Start],
            char: 'a', // dummy char
            cursor: 0,
            line: 1,
            column: 0,
            buf: String::new(),
            buf_start: None,
            tokens: vec![],
            active_directive: None,
        }
    }

    pub fn from_static(str: &'static str) -> Tokenizer {
        Tokenizer {
            source_path: None,
            source_string: None,
            source_static: Some(str),
            state_history: vec![State::Start],
            char: 'a', // dummy char
            cursor: 0,
            line: 1,
            column: 0,
            buf: String::new(),
            buf_start: None,
            tokens: vec![],
            active_directive: None,
        }
    }

    /// We will only ever need to receive an owned string for testing. Otherwise &'static str
    /// for default/internal components or a PathBuf for everything else.
    #[cfg(test)]
    pub fn from_string(string: String) -> Tokenizer {
        Tokenizer {
            source_path: None,
            source_string: Some(string),
            source_static: None,
            state_history: vec![State::Start],
            char: 'a', // dummy char
            cursor: 0,
            line: 1,
            column: 0,
            buf: String::new(),
            buf_start: None,
            tokens: vec![],
            active_directive: None,
        }
    }

    fn resolve_source(&self) -> Result<String, ErrorType> {
        if let Some(source) = &self.source_path {
            return match read_to_string(source.to_str().unwrap()) {
                Ok(str) => Ok(str),
                Err(err) => Err(ErrorType::generic(format!(
                    "Failed to open {}.\n{}",
                    source.display(),
                    err
                ))),
            };
        }

        // self.source_string will only ever be needed for testing.
        #[cfg(test)]
        if let Some(str) = self.source_string.clone() {
            return Ok(str);
        }

        if let Some(str) = self.source_static {
            return Ok(str.to_owned());
        }

        Err(ErrorType::generic(
            "Failed to get source string for tokenizer.".to_owned(),
        ))
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, ErrorType> {
        let string = self.resolve_source()?;
        // todo:
        // Create method to attempt to recover from unexpected token and keep going? Recovery
        // method will depend on what state it is currently in and the state history.
        for (cursor, char) in string.chars().enumerate() {
            self.char = char;
            self.cursor = cursor;

            if char == '\n' {
                self.line += 1;
                self.column = 0;
            } else {
                self.column += 1;
            }

            match self.state() {
                State::Start => self.pipeline(vec![
                    Pipe::ExpectIdentifierStart,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectFunctionStart,
                    Pipe::ExpectJavaScriptSeparatorStart,
                ]),
                State::ResolvingCommentType => self.pipeline(vec![Pipe::ResolveCommentType]),
                State::ParsingLineComment => self.pipeline(vec![Pipe::ParseLineComment]),
                State::ParsingBlockComment => self.pipeline(vec![Pipe::ParseBlockComment]),
                State::ParsingIdentifier => self.pipeline(vec![
                    Pipe::ParseIdentifierChar,
                    Pipe::ResolveIdentifierType,
                    Pipe::ExpectBlockOpen,
                    Pipe::ExpectDirectiveOpen,
                    Pipe::ExpectEventListenerOpenStart,
                    Pipe::ExpectAttrColon,
                    Pipe::ExpectCommentStart,
                ]),
                State::ResolvingIdentifier => self.pipeline(vec![
                    Pipe::ResolveIdentifierType,
                    Pipe::ExpectBlockOpen,
                    Pipe::ExpectAttrColon,
                    Pipe::ExpectDirectiveOpen,
                    Pipe::ExpectEventListenerOpenStart,
                    Pipe::ExpectCommentStart,
                ]),
                State::ParsedBlockIdentifier => self.pipeline(vec![
                    Pipe::ExpectBlockOpen,
                    Pipe::ExpectDirectiveOpen,
                    Pipe::ExpectEventListenerOpenStart,
                    Pipe::ExpectCommentStart,
                ]),
                State::ParsedAttrIdentifier => {
                    self.pipeline(vec![Pipe::ExpectAttrColon, Pipe::ExpectCommentStart])
                }
                State::ParsingBlock => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectIdentifierStart,
                    Pipe::ExpectBlockClose,
                    Pipe::ExpectFunctionStart,
                    Pipe::ExpectPropStart,
                ]),
                State::ParsedAttrColon => self.pipeline(vec![
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectNegativeOperator,
                    Pipe::ExpectParenthesisOpen,
                ]),
                State::ParsingPropIdentifier => self.pipeline(vec![
                    Pipe::ParsePropIdentifier,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectPropColon,
                ]),
                State::ExpectPropColon => {
                    self.pipeline(vec![Pipe::ExpectPropColon, Pipe::ExpectCommentStart])
                }
                State::ParsedExpressionTokens => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectBlockItemSeparator,
                    Pipe::ExpectBlockClose,
                ]),
                State::ParsedPropColon => self.pipeline(vec![
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectNegativeOperator,
                    Pipe::ExpectParenthesisOpen,
                ]),

                // Functions...
                State::ParsingFunctionIdentifier => self.pipeline(vec![
                    Pipe::ParseFunctionIdentifier,
                    Pipe::ExpectFunctionParenthesisOpen,
                ]),
                State::ExpectFunctionParenthesisOpen => {
                    self.pipeline(vec![Pipe::ExpectFunctionParenthesisOpen])
                }
                State::ParsingFunctionArgs => {
                    self.pipeline(vec![Pipe::ExpectOperandStart, Pipe::ExpectParenthesisClose])
                }
                State::ExpectFunctionArgCommaOrClose => self.pipeline(vec![
                    Pipe::ExpectFunctionArgComma,
                    Pipe::ExpectParenthesisClose,
                ]),

                // Directives...
                State::ParsingDirective => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectDirectiveIdentifierStart,
                ]),
                State::ParsingDirectiveIdentifier => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ParseDirectiveIdentifier,
                    Pipe::ExpectDirectiveColon,
                    Pipe::ExpectDirectiveClose,
                ]),
                State::ParsedDirectiveIdentifier => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectDirectiveColon,
                    Pipe::ExpectDirectiveClose,
                ]),
                State::ParsingDirectiveValue => self.pipeline(vec![
                    Pipe::SetStateForDirectiveValue,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectNegativeOperator,
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectParenthesisOpen,
                    Pipe::ExpectDirectiveClose,
                ]),
                State::DirectiveExprStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectNegativeOperator,
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectParenthesisOpen,
                    Pipe::ExpectDirectiveClose,
                ]),
                State::ExpectDirectiveClose => self.pipeline(vec![Pipe::ExpectDirectiveClose]),

                // For directive...
                State::ExpectForItemVarParenthesisOpenOrVarStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForItemVarStart,
                    Pipe::ExpectForItemParenthesisOpen,
                ]),
                State::ParsedForParenthesisOpen => {
                    unimplemented!("This should be popped in one of the other states.")
                }
                State::ExpectForItemIndexVarStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForIndexItemVarStart,
                ]),
                State::ParseForItemIndexVar => self.pipeline(vec![
                    Pipe::ParseForItemIndexVar,
                    Pipe::ExpectForItemIndexComma,
                    Pipe::ExpectCommentStart,
                ]),
                State::ExpectForItemIndexComma => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForItemIndexComma,
                ]),
                State::ExpectForItemVarStart => {
                    self.pipeline(vec![Pipe::ExpectCommentStart, Pipe::ExpectForItemVarStart])
                }
                State::ExpectForItemVarParenthesisClose => {
                    self.pipeline(vec![Pipe::ExpectCommentStart, Pipe::ExpectParenthesisClose])
                }
                State::ParsingForItemVar => self.pipeline(vec![
                    Pipe::ParseForItemVar,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectParenthesisClose,
                ]),
                State::ParsingForInKeyword => {
                    self.pipeline(vec![Pipe::ParseForInKeyword, Pipe::ExpectCommentStart])
                }
                State::ForIterExprStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectParenthesisOpen,
                ]),
                State::ParsingForItemIndexVar => self.pipeline(vec![
                    Pipe::ParseForItemIndexVar,
                    Pipe::ExpectForItemIndexComma,
                    Pipe::ExpectCommentStart,
                ]),

                // Event listeners...
                State::ParsingEventListenerOpen => {
                    self.pipeline(vec![Pipe::ParseEventListenerOpen])
                }
                State::ParsedEventListenerOpen => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectEventListenerIdentifierStart,
                ]),
                State::ParsingEventListenerIdentifier => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ParseEventListenerIdentifier,
                    Pipe::ExpectEventListenerIdentifierColon,
                ]),
                State::ParsedEventListenerIdentifier => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectEventListenerIdentifierColon,
                ]),
                State::ParsedEventListenerColon => {
                    self.pipeline(vec![Pipe::ExpectCommentStart, Pipe::ExpectStringStart])
                }
                State::ExprStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectNegativeOperator,
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectParenthesisOpen,
                ]),
                State::ExprParsingNumber => self.pipeline(vec![
                    Pipe::ParseNumber,
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectDot,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsedNumber => self.pipeline(vec![
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsingFractionalNumber => self.pipeline(vec![
                    Pipe::ParseFractionalNumber,
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprExpectStringStart => self.pipeline(vec![Pipe::ExpectStringStart]),
                State::ExprParsingString => self.pipeline(vec![Pipe::ParseString]),
                State::ExprParsedString => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectConcatenationOperator,
                    Pipe::ExpectVarAccessor,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (
                            State::ParsedEventListenerOpen,
                            Pipe::ExpectEventListenerClose,
                        ),
                        (
                            State::ParsingFunctionArgs,
                            Pipe::ExpectFunctionParenthesisClose,
                        ),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsingVarOrKeyword => self.pipeline(vec![
                    Pipe::ParseVarOrKeyword,
                    Pipe::ExpectSlash,
                    Pipe::ExpectVarAccessor,
                    Pipe::ExpectBracketOpen,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsedVarOrKeyword => self.pipeline(vec![
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectSlash,
                    Pipe::ExpectVarAccessor,
                    Pipe::ExpectBracketOpen,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsingOperator => self.pipeline(vec![
                    Pipe::ParseOperator,
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperandStart,
                ]),
                State::ExprParsedOperator => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectParenthesisOpen,
                ]),
                State::ExprParsedBracketOpen => self.pipeline(vec![
                    Pipe::UNIMPLEMENTED,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectOperandStart,
                ]),
                State::ExprParsedParenthesisClose => self.pipeline(vec![
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectParenthesisClose,
                    Pipe::ExpectVarAccessor,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprResolvingSlash => {
                    self.pipeline(vec![Pipe::ResolveSlash, Pipe::ExpectOperandStart])
                }
                State::ExprResolvingDot => self.pipeline(vec![
                    Pipe::ResolveDot,
                    Pipe::ExpectOperandStart,
                    Pipe::ExpectFractionalNumberStart,
                    Pipe::ExpectBlockItemSeparator,
                    self.expect_state_close_type(vec![
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsedNegativeOperator => self.pipeline(vec![Pipe::ExpectNumberStart]),
                State::ParsingJavascriptSeparator => {
                    self.pipeline(vec![Pipe::ParseJavaScriptSeparator])
                }
                State::GatheringJavaScript => self.pipeline(vec![Pipe::GatherJavaScript]),
            }?
        }

        match self.state() {
            State::ParsingLineComment => {
                self.push_token(Kind::LineComment(self.buf.clone()));
                self.pop_state_type(State::ParsingLineComment);
            }
            State::GatheringJavaScript => {
                self.push_token(Kind::JavaScript(self.buf.clone()));
                self.pop_state_type(State::GatheringJavaScript);
            }
            _ => {}
        }

        // All states should have been popped, and we should be back to start
        if self.state_history.len() != 1 && self.state() != &State::Start {
            return Err(self.err_eof());
        }

        // self.match_with_source();

        Ok(std::mem::take(&mut self.tokens))
    }

    fn pipeline(&mut self, pipes: Vec<Pipe>) -> Result<(), ErrorType> {
        for pipe in pipes {
            let result = match pipe {
                Pipe::UNIMPLEMENTED => unimplemented!(),
                Pipe::NOOP => PipelineResult::Continue,
                Pipe::ExpectIdentifierStart => self.expect_identifier_start(),
                Pipe::ParseIdentifierChar => self.parse_identifier_char(),
                Pipe::ResolveIdentifierType => self.resolve_identifier_type(),
                Pipe::ExpectCommentStart => self.expect_comment_start(),
                Pipe::ResolveCommentType => self.resolve_comment_type(),
                Pipe::ParseLineComment => self.parse_line_comment(),
                Pipe::ParseBlockComment => self.parse_block_comment(),
                Pipe::ExpectBlockOpen => self.expect_block_open(),
                Pipe::ExpectBlockClose => self.expect_block_close(),
                Pipe::ExpectBlockItemSeparator => self.expect_block_item_separator(),

                // Props
                Pipe::ExpectPropStart => self.expect_prop_start(),
                Pipe::ParsePropIdentifier => self.parse_prop_identifier(),
                Pipe::ExpectPropColon => self.expect_prop_colon(),

                // Functions
                Pipe::ExpectFunctionStart => self.expect_function_start(),
                Pipe::ParseFunctionIdentifier => self.parse_function_identifier(),
                Pipe::ExpectFunctionParenthesisOpen => self.expect_function_parenthesis_open(),
                Pipe::ExpectFunctionParenthesisClose => self.expect_function_parenthesis_close(),
                Pipe::ExpectFunctionArgComma => self.expect_function_arg_comma(),

                // Directives...
                Pipe::ExpectDirectiveOpen => self.expect_directive_open(),
                Pipe::ExpectDirectiveIdentifierStart => self.expect_directive_identifier_start(),
                Pipe::ParseDirectiveIdentifier => self.parse_directive_identifier(),
                Pipe::ExpectDirectiveColon => self.expect_directive_colon(),
                Pipe::SetStateForDirectiveValue => self.set_state_for_directive_value(),
                Pipe::ExpectDirectiveClose => self.expect_directive_close(),

                // For directive...
                Pipe::ExpectForItemVarStart => self.expect_for_item_var_start(),
                Pipe::ExpectForItemParenthesisOpen => self.expect_for_item_parenthesis_open(),
                Pipe::ExpectForItemParenthesisClose => self.expect_for_item_parenthesis_close(),
                Pipe::ExpectForIndexItemVarStart => self.expect_for_index_item_var_start(),
                Pipe::ParseForItemIndexVar => self.parse_for_item_index_var(),
                Pipe::ExpectForItemIndexComma => self.expect_for_item_index_comma(),
                Pipe::ParseForItemVar => self.parse_for_item_var(),
                Pipe::ParseForInKeyword => self.parse_for_in_keyword(),

                // Event listeners...
                Pipe::ExpectEventListenerOpenStart => self.expect_event_listener_open_start(),
                Pipe::ParseEventListenerOpen => self.parse_event_listener_open(),
                Pipe::ExpectEventListenerIdentifierStart => {
                    self.expect_event_listener_identifier_start()
                }
                Pipe::ParseEventListenerIdentifier => self.parse_event_listener_identifier(),
                Pipe::ExpectEventListenerIdentifierColon => {
                    self.expect_event_listener_identifier_colon()
                }
                Pipe::ExpectEventListenerClose => self.expect_event_listener_close(),
                Pipe::ExpectAttrColon => self.expect_attr_colon(),

                // Expressions
                Pipe::ExpectOperandStart => self.expect_operand_start(),
                Pipe::ExpectStringStart => self.expect_string_start(),
                Pipe::ExpectNumberStart => self.expect_number_start(),
                Pipe::ExpectParenthesisOpen => self.expect_parenthesis_open(),
                Pipe::ParseString => self.parse_string(),
                Pipe::ParseNumber => self.parse_number(),
                Pipe::ParseVarOrKeyword => self.parse_var_or_keyword(),
                Pipe::ParseOperator => self.parse_operator(),
                Pipe::ExpectVarAccessor => self.expect_var_accessor(),
                Pipe::ExpectBracketAccessorOpen => self.expect_bracket_accessor_open(),
                Pipe::ExpectBracketAccessorClose => self.expect_bracket_accessor_close(),
                Pipe::ExpectNegativeOperator => self.expect_negative_operator(),
                Pipe::ExpectOperatorStart => self.expect_operator_start(),
                Pipe::ExpectParenthesisClose => self.expect_parenthesis_close(),
                Pipe::ExpectSlash => self.expect_slash(),
                Pipe::ExpectDot => self.expect_dot(),
                Pipe::ExpectBracketOpen => self.expect_bracket_open(),
                Pipe::ResolveDot => self.resolve_dot(),
                Pipe::ResolveSlash => self.resolve_slash(),
                Pipe::ExpectFractionalNumberStart => self.expect_fractional_number_start(),
                Pipe::ParseFractionalNumber => self.parse_fractional_number(),
                Pipe::ExpectConcatenationOperator => self.expect_concatenation_operator(),
                Pipe::ExpectJavaScriptSeparatorStart => self.expect_js_separator_start(),
                Pipe::ParseJavaScriptSeparator => self.parse_js_separator(),
                Pipe::GatherJavaScript => self.gather_js(),
            };

            match result {
                PipelineResult::Handled => return Ok(()),
                PipelineResult::Continue => { /* Continue to next pipe or finish loop. */ }
                PipelineResult::Err(msg) => return Err(self.err_msg(msg)),
                PipelineResult::ErrUnexpected => return Err(self.err_unexpected()),
            };
        }

        if !self.char.is_ascii_whitespace() {
            return Err(ErrorType::tokenizer(format!(
                r#"Pipeline finished unhandled. Unexpected token "{}".
State history: {:?}.
{}:{}:{}"#,
                self.char,
                self.state_history,
                self.resolve_source()?.trim_end(),
                self.line,
                self.column,
            )));
        }

        Ok(())
    }

    /// Order matters
    fn expect_state_close_type(&self, map: Vec<(State, Pipe)>) -> Pipe {
        for (state, pipe) in map {
            if self.state_history_has(state) {
                return pipe;
            }
        }

        Pipe::NOOP
    }

    fn state_history_has(&self, state: State) -> bool {
        self.state_history.iter().find(|s| **s == state).is_some()
    }

    fn _dump_tokens(&self) {
        let mut output = String::new();
        for token in &self.tokens {
            output.push_str(token.kind().symbol())
        }
        dbg!(output);
    }

    fn state(&self) -> &State {
        self.state_history
            .last()
            .expect("State history should not be empty.")
    }

    fn push_state(&mut self, state: State, starting_char: Option<char>) {
        self.state_history.push(state);

        if let Some(char) = starting_char {
            self.buf.push(char);
        }
    }

    fn pop_state(&mut self) {
        self.state_history.pop();
    }

    fn pop_state_type(&mut self, state: State) {
        let last = self.state_history.last().unwrap();
        if last != &state {
            let source = match &self.source_path {
                Some(source) => source.canonicalize().unwrap().display().to_string(),
                None => "()".to_owned(),
            };
            panic!(
                r#"Expected to pop "{}", found "{}" instead. Char: "{}"
State history: {:?}
{}:{}:{}"#,
                state, last, self.char, self.state_history, source, self.line, self.column,
            );
        }
        self.state_history.pop();
    }

    fn pop_state_any(&mut self, states: Vec<State>) {
        for state in &states {
            if self.state() == state {
                self.pop_state_type(state.clone());
                return;
            }
        }

        panic!(
            "Failed to pop any of {:?}.\nState history: {:?}",
            states, self.state_history
        )
    }

    fn push_token(&mut self, kind: Kind) {
        self.tokens.push(Token::new(
            self.buf_start.expect("Should be set."),
            kind,
            self.line,
            self.column,
        ));

        self.reset_buffer();
    }

    fn reset_buffer(&mut self) {
        self.buf.clear();
        self.buf_start.replace(self.cursor);
    }

    fn err_msg(&self, msg: String) -> ErrorType {
        ErrorType::tokenizer(format!(
            r#"{}. At line: {}, column: {}. State: "{}""#,
            msg.trim_end_matches("."),
            self.line,
            self.column,
            self.state()
        ))
    }

    fn err_unexpected(&self) -> ErrorType {
        // todo provide expected tokens based on current tokenizer state
        ErrorType::tokenizer(format!(
            r#"Unexpected token "{}" at line: {}, column: {}. State: "{}""#,
            self.char,
            self.line,
            self.column,
            self.state(),
        ))
    }

    fn err_eof(&self) -> ErrorType {
        ErrorType::tokenizer(format!(
            "Unexpected end of file.\nTokens: {:?},\nState history: {:?}",
            self.tokens, self.state_history,
        ))
    }

    fn _match_with_source(&self) {
        let source = read_to_string("../../test-stubs/welcome.app").unwrap();
        let mut source = RefCell::new(source.chars());
        let mut highlighted = String::new();
        let mut prev: Option<&Token> = None;
        for token in self.tokens.iter().clone() {
            let (ws_start, ws_stop) = if let Some(prev) = prev {
                (prev.end(), token.start())
            } else {
                (0, token.start())
            };
            let string = source.get_mut();
            let whitespace = string.take(ws_stop - ws_start).collect::<String>();
            let token_string = string.take(token.end() - token.start()).collect::<String>();

            let token_type = token.kind().to_string();
            let display = if let Some(i) = token_type.find("(") {
                token_type[..i].to_owned()
            } else {
                token_type
            };
            highlighted.push_str(
                format!(
                    r#"{}<span class="{}">{}</span>"#,
                    whitespace,
                    display,
                    html_escape::encode_text(&token_string).as_ref()
                )
                .as_str(),
            );
            prev = Some(token);
        }

        // append remaining untokenized text
        highlighted.push_str(
            format!(
                r#"<span class="Untokenized">{}</span>"#,
                html_escape::encode_text(source.get_mut().as_str())
            )
            .as_str(),
        );

        let layout = read_to_string("../../generated/layout.html")
            .unwrap()
            .replace("{REPLACE}", highlighted.as_str());
        let bytes = layout.as_bytes();
        let written = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open("../../generated/generated.html")
            .unwrap()
            .write(bytes);

        if let Ok(written) = written {
            if written == bytes.len() {
                println!("{written} bytes written to generated/generated.html");
            } else {
                eprintln!(
                    "Failed to successfully write to generated/generated.html. {}/{} bytes written.",
                    bytes.len(),
                    written
                );
            }
        } else {
            dbg!("Failed to write to generated/generated.html");
        }
    }

    fn expect_identifier_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_alphabetic() {
            self.reset_buffer();
            self.buf.push(char);
            self.push_state(State::ParsingIdentifier, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_identifier_char(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_alphanumeric() || char == '-' || char == '_' {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.pop_state_type(State::ParsingIdentifier);
        self.push_state(State::ResolvingIdentifier, None);

        PipelineResult::Continue
    }

    fn resolve_identifier_type(&mut self) -> PipelineResult {
        let char = self.char;

        if matches!(char, '[' | '@' | '{') {
            self.push_token(Kind::BlockIdentifier(self.buf.clone()));
            self.pop_state_type(State::ResolvingIdentifier);
            self.push_state(State::ParsedBlockIdentifier, None);
        } else if char == ':' {
            if self.tokens.is_empty() {
                return PipelineResult::ErrUnexpected;
            }
            self.push_token(Kind::AttrIdentifier(self.buf.clone()));
            self.pop_state_type(State::ResolvingIdentifier);
            self.push_state(State::ParsedAttrIdentifier, None);
        } else if !char.is_ascii_whitespace() {
            return PipelineResult::ErrUnexpected;
        }

        PipelineResult::Continue
    }

    fn expect_comment_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '/' {
            self.reset_buffer();
            self.push_state(State::ResolvingCommentType, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn resolve_comment_type(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '/' {
            self.pop_state();
            self.push_state(State::ParsingLineComment, Some(char));
            return PipelineResult::Handled;
        }

        if char == '*' {
            self.pop_state();
            self.push_state(State::ParsingBlockComment, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::ErrUnexpected
    }

    fn parse_line_comment(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '\n' {
            self.buf.push(char);
            self.push_token(Kind::LineComment(self.buf.clone()));
            self.pop_state_type(State::ParsingLineComment);
        } else {
            self.buf.push(char);
        }

        PipelineResult::Handled
    }

    fn parse_block_comment(&mut self) -> PipelineResult {
        let char = self.char;

        if let Some(last) = self.buf.chars().last()
            && last == '*'
            && char == '/'
        {
            self.buf.push(char);
            self.push_token(Kind::BlockComment(self.buf.clone()));
            self.pop_state_type(State::ParsingBlockComment);
        } else {
            self.buf.push(char);
        }

        PipelineResult::Handled
    }

    fn expect_block_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '{' {
            self.reset_buffer();
            if self.state() == &State::ParsedBlockIdentifier {
                self.pop_state_type(State::ParsedBlockIdentifier);
            }
            self.push_token(Kind::BlockOpen);
            self.push_state(State::ParsingBlock, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_block_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '}' {
            self.reset_buffer();
            self.push_token(Kind::BlockClose);

            if self.state() == &State::ExprParsedNumber {
                self.pop_state_type(State::ExprParsedNumber);
                self.pop_state_type(State::ParsedAttrColon);
            } else if self.state() == &State::ExprParsedString {
                self.pop_state_type(State::ExprParsedString);
                self.pop_state_type(State::ParsedAttrColon);
            } else if self.state() == &State::ExprParsedVarOrKeyword {
                self.pop_state_type(State::ExprParsedVarOrKeyword);
                self.pop_state_type(State::ParsedAttrColon);
            }

            self.pop_state_type(State::ParsingBlock);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_block_item_separator(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::BlockItemSeparator);

            self.pop_state_any(vec![
                State::ExprParsedString,
                State::ExprParsedNumber,
                State::ExprParsedVarOrKeyword,
            ]);

            self.pop_state_any(vec![State::ParsedAttrColon, State::ParsedPropColon]);

            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    // Props

    fn expect_prop_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '>' {
            self.reset_buffer();
            self.push_state(State::ParsingPropIdentifier, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_prop_identifier(&mut self) -> PipelineResult {
        let char = self.char;

        if self.buf == ">" {
            if is_valid_var_start(char) {
                self.buf.push(char);
                return PipelineResult::Handled;
            } else {
                return PipelineResult::ErrUnexpected;
            }
        } else if is_valid_var_char(char) {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.push_token(Kind::PropIdentifier(self.buf.clone()));

        if char.is_ascii_whitespace() {
            self.pop_state_type(State::ParsingPropIdentifier);
            self.push_state(State::ExpectPropColon, None);
        }

        PipelineResult::Continue
    }

    fn expect_prop_colon(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::PropColon);
            if self.state() == &State::ParsingPropIdentifier {
                self.pop_state_type(State::ParsingPropIdentifier);
            }
            self.push_state(State::ParsedPropColon, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    // Functions

    fn expect_function_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '@' {
            self.reset_buffer();
            self.push_token(Kind::FunctionIdentifierSymbol);
            self.push_state(State::ParsingFunctionIdentifier, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_function_identifier(&mut self) -> PipelineResult {
        let char = self.char;

        if self.buf.is_empty() {
            return if char.is_ascii_alphabetic() {
                self.buf.push(char);
                PipelineResult::Handled
            } else {
                PipelineResult::ErrUnexpected
            };
        } else if char.is_ascii_alphanumeric() {
            self.buf.push(char);
            return PipelineResult::Handled;
        } else {
            self.push_token(Kind::FunctionIdentifier(self.buf.clone()));
            self.pop_state_type(State::ParsingFunctionIdentifier);
            self.push_state(State::ExpectFunctionParenthesisOpen, None);
        }

        PipelineResult::Continue
    }

    fn expect_function_parenthesis_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::FunctionParenthesisOpen);
            if self.state() == &State::ExpectFunctionParenthesisOpen {
                self.pop_state_type(State::ExpectFunctionParenthesisOpen);
            }
            self.push_state(State::ParsingFunctionArgs, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_function_parenthesis_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();
            self.push_token(Kind::FunctionParenthesisClose);
            self.pop_state_any(vec![
                State::ExprParsedString,
                State::ExprParsedNumber,
                State::ExprParsedVarOrKeyword,
            ]);
            self.pop_state_type(State::ParsingFunctionArgs);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_function_arg_comma(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::FunctionArgComma);
            self.pop_state_type(State::ExpectFunctionArgCommaOrClose);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    // Directives

    fn expect_directive_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '[' {
            self.reset_buffer();
            self.push_token(Kind::DirectiveOpen);
            self.push_state(State::ParsingDirective, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_directive_identifier_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_alphabetic() {
            self.reset_buffer();
            self.push_state(State::ParsingDirectiveIdentifier, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_directive_identifier(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_alphanumeric() {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.active_directive = Some(Directive::from(self.buf.clone()));
        self.push_token(Kind::DirectiveIdentifier(self.buf.clone()));
        self.pop_state_type(State::ParsingDirectiveIdentifier);
        self.push_state(State::ParsedDirectiveIdentifier, None);

        PipelineResult::Continue
    }

    fn expect_directive_colon(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::DirectiveColon);
            match self.active_directive.as_ref().unwrap().value_type() {
                DirectiveValueType::Expression => self.push_state(State::DirectiveExprStart, None),
                DirectiveValueType::None => self.push_state(State::ExpectDirectiveClose, None),
                DirectiveValueType::String => self.push_state(State::ExprExpectStringStart, None),
                DirectiveValueType::ForStatement => {
                    self.push_state(State::ExpectForItemVarParenthesisOpenOrVarStart, None)
                }
            }
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn set_state_for_directive_value(&mut self) -> PipelineResult {
        match self.active_directive.as_ref().unwrap().value_type() {
            DirectiveValueType::Expression => {
                self.push_state(State::DirectiveExprStart, None);
                PipelineResult::Continue
            }
            DirectiveValueType::String => {
                self.push_state(State::ExprExpectStringStart, None);
                PipelineResult::Continue
            }
            DirectiveValueType::None => PipelineResult::Continue,
            DirectiveValueType::ForStatement => todo!(),
        }
    }

    fn expect_directive_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ']' {
            if self.active_directive.is_none() {
                return PipelineResult::Continue;
            }

            // We must first ensure that if the directive is being
            // closed, that it is being closed in a valid state.
            let active_directive = self.active_directive.as_ref().unwrap();

            match active_directive.value_type() {
                DirectiveValueType::Expression => {
                    match self.tokens.last().unwrap().kind() {
                        Kind::ExprToken(_) => {
                            self.reset_buffer();
                            self.push_token(Kind::DirectiveClose);
                            if matches!(
                                self.state(),
                                State::ExprParsedNumber
                                    | State::ExprParsedString
                                    | State::ExprParsedVarOrKeyword
                                    | State::ExprParsedParenthesisClose
                            ) {
                                self.pop_state();
                            }
                            self.pop_state_type(State::DirectiveExprStart);
                        }
                        Kind::DirectiveColon => {
                            return PipelineResult::Err(
                                "Expected directive expression before close.".to_lowercase(),
                            );
                        }
                        Kind::DirectiveIdentifier(_) => {
                            if let DirectiveValueType::None = active_directive.value_type() {
                                self.reset_buffer();
                                self.push_token(Kind::DirectiveClose);
                                // todo instead of dropping active_directive and recreating it later
                                // todo during token building, attach it to DirectiveIdentifier enum?
                                self.active_directive = None;
                            } else {
                                return PipelineResult::Err(
                                    "Expected directive expression before close.".to_lowercase(),
                                );
                            }
                        }
                        _ => {
                            return PipelineResult::Err(
                                "Directive closed in an invalid state.".to_owned(),
                            );
                        }
                    }
                }
                DirectiveValueType::None => {
                    self.reset_buffer();
                    self.push_token(Kind::DirectiveClose);
                }
                DirectiveValueType::String => {
                    self.reset_buffer();
                    self.push_token(Kind::DirectiveClose);
                    self.pop_state_type(State::ExprParsedString);
                }
                DirectiveValueType::ForStatement => {
                    self.reset_buffer();
                    self.push_token(Kind::DirectiveClose);
                    if self.state() == &State::ExprParsedOperator {
                        self.pop_state_type(State::ExprParsedOperator)
                    } else if self.state() == &State::ExprParsedVarOrKeyword {
                        self.pop_state_type(State::ExprParsedVarOrKeyword)
                    } else if self.state() == &State::ExprParsedParenthesisClose {
                        self.pop_state_type(State::ExprParsedParenthesisClose)
                    }
                    self.pop_state_type(State::ForIterExprStart);
                }
            }

            self.pop_state_type(State::ParsedDirectiveIdentifier);
            self.pop_state_type(State::ParsingDirective);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_event_listener_open_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '@' {
            self.reset_buffer();
            self.push_state(State::ParsingEventListenerOpen, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    // For directive...

    fn expect_for_item_var_start(&mut self) -> PipelineResult {
        let char = self.char;

        if is_valid_var_start(char) {
            self.reset_buffer();
            self.pop_state_any(vec![
                State::ExpectForItemVarStart,
                State::ExpectForItemVarParenthesisOpenOrVarStart,
            ]);
            self.push_state(State::ParsingForItemVar, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_for_item_parenthesis_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::ForDirectiveParenthesisOpen);
            self.pop_state_type(State::ExpectForItemVarParenthesisOpenOrVarStart);
            self.push_state(State::ParsedForParenthesisOpen, None);
            self.push_state(State::ExpectForItemIndexVarStart, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_for_item_parenthesis_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();
            self.push_token(Kind::ForDirectiveParenthesisClose);
            self.pop_state_type(State::ExpectForItemVarParenthesisClose);
            self.push_state(State::ParsingForInKeyword, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_for_index_item_var_start(&mut self) -> PipelineResult {
        let char = self.char;

        if is_valid_var_start(char) {
            self.reset_buffer();
            self.pop_state_type(State::ExpectForItemIndexVarStart);
            self.push_state(State::ParsingForItemIndexVar, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_for_item_index_var(&mut self) -> PipelineResult {
        let char = self.char;

        if is_valid_var_char(char) {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.push_token(Kind::ExprToken(ExprToken::Var(self.buf.clone())));
        self.pop_state_type(State::ParsingForItemIndexVar);
        self.push_state(State::ExpectForItemIndexComma, None);

        PipelineResult::Continue
    }

    fn expect_for_item_index_comma(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::ForDirectiveIndexComma);
            self.pop_state_type(State::ExpectForItemIndexComma);
            self.push_state(State::ExpectForItemVarStart, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_for_item_var(&mut self) -> PipelineResult {
        let char = self.char;

        if is_valid_var_char(char) {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.push_token(Kind::ExprToken(ExprToken::Var(self.buf.clone())));
        self.pop_state_type(State::ParsingForItemVar);

        if self.state() == &State::ParsedForParenthesisOpen {
            self.pop_state_type(State::ParsedForParenthesisOpen);
            self.push_state(State::ExpectForItemVarParenthesisClose, None);
        } else {
            self.push_state(State::ParsingForInKeyword, None);
        }

        PipelineResult::Continue
    }

    fn parse_for_in_keyword(&mut self) -> PipelineResult {
        let char = self.char;

        if self.buf.is_empty() {
            if char == 'i' || char == 'I' {
                self.reset_buffer();
                self.buf.push(char);
                PipelineResult::Handled
            } else {
                PipelineResult::Continue
            }
        } else if self.buf.as_str() == "i" && (char == 'n' || char == 'N') {
            self.push_token(Kind::ForDirectiveInKeyword);
            self.pop_state_type(State::ParsingForInKeyword);
            self.push_state(State::ForIterExprStart, None);
            PipelineResult::Handled
        } else {
            PipelineResult::ErrUnexpected
        }
    }

    // End for directive...

    fn parse_event_listener_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '[' {
            self.push_token(Kind::EventListenerOpen);
            self.pop_state_type(State::ParsingEventListenerOpen);
            self.push_state(State::ParsedEventListenerOpen, None);
            return PipelineResult::Handled;
        }

        PipelineResult::ErrUnexpected
    }

    fn expect_event_listener_identifier_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_alphabetic() {
            self.reset_buffer();
            self.push_state(State::ParsingEventListenerIdentifier, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_event_listener_identifier(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_alphanumeric() {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.push_token(Kind::EventListenerIdentifier(self.buf.clone()));
        self.pop_state_type(State::ParsingEventListenerIdentifier);
        self.push_state(State::ParsedEventListenerIdentifier, None);

        PipelineResult::Continue
    }

    fn expect_event_listener_identifier_colon(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerColon);
            self.push_state(State::ExprExpectStringStart, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_event_listener_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ']' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerClose);
            self.pop_state_type(State::ExprParsedString);
            self.pop_state_type(State::ParsedEventListenerIdentifier);
            self.pop_state_type(State::ParsedEventListenerOpen);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_attr_colon(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::AttrColon);
            self.pop_state_type(State::ParsedAttrIdentifier);
            self.push_state(State::ParsedAttrColon, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    // Expressions

    fn expect_operand_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_digit() {
            if self.state() == &State::ExprParsedOperator {
                self.pop_state_type(State::ExprParsedOperator);
            }
            self.reset_buffer();
            self.push_state(State::ExprParsingNumber, Some(char));
            return PipelineResult::Handled;
        } else if is_valid_var_start(char) {
            if self.state() == &State::ExprParsedOperator {
                self.pop_state_type(State::ExprParsedOperator);
            }
            self.reset_buffer();
            self.push_state(State::ExprParsingVarOrKeyword, Some(char));
            return PipelineResult::Handled;
        } else if char == '"' {
            if self.state() == &State::ExprParsedOperator {
                self.pop_state_type(State::ExprParsedOperator);
            }
            self.reset_buffer();
            self.push_state(State::ExprParsingString, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_string_start(&mut self) -> PipelineResult {
        let char = self.char;

        // todo support single quote
        if char == '"' {
            self.pop_state_type(State::ExprExpectStringStart);
            if self.state() == &State::ExprParsedOperator {
                self.pop_state_type(State::ExprParsedOperator);
            }
            self.reset_buffer();
            self.push_state(State::ExprParsingString, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_number_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_digit() {
            if self.state() == &State::ExprParsedNegativeOperator {
                self.pop_state_type(State::ExprParsedNegativeOperator);
            }
            if self.state() == &State::ExprParsedOperator {
                self.pop_state_type(State::ExprParsedOperator);
            }
            self.reset_buffer();
            self.push_state(State::ExprParsingNumber, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_parenthesis_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::Operator(
                Operator::ParenthesisOpen,
            )));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_string(&mut self) -> PipelineResult {
        let char = self.char;

        // todo support single quotes
        self.buf.push(char);

        if char == '"' {
            let mut trailing_backslash_count: usize = 0;
            for (i, c) in self.buf.chars().rev().enumerate() {
                if i == 0 {
                    continue;
                }
                if c == '\\' {
                    trailing_backslash_count += 1;
                } else {
                    break;
                }
            }

            if trailing_backslash_count.is_multiple_of(2) {
                self.push_token(Kind::ExprToken(ExprToken::String(self.buf.clone())));
                self.pop_state_type(State::ExprParsingString);
                self.push_state(State::ExprParsedString, None);
            }
        }

        PipelineResult::Handled
    }

    fn parse_number(&mut self) -> PipelineResult {
        let char = self.char;

        if self.char.is_ascii_digit() {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        self.push_token(Kind::ExprToken(ExprToken::Number(self.buf.clone())));
        self.pop_state_type(State::ExprParsingNumber);
        self.push_state(State::ExprParsedNumber, None);

        PipelineResult::Continue
    }

    fn parse_var_or_keyword(&mut self) -> PipelineResult {
        let char = self.char;

        if is_valid_var_char(char) {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        match self.buf.to_lowercase().as_str() {
            "true" => self.push_token(Kind::ExprToken(ExprToken::True)),
            "false" => self.push_token(Kind::ExprToken(ExprToken::False)),
            "null" => self.push_token(Kind::ExprToken(ExprToken::Null)),
            "nan" => unimplemented!(),
            _ => {
                let token = match self.tokens.last().unwrap().kind() {
                    Kind::ExprToken(ExprToken::VarAccessorDot) => {
                        ExprToken::VarAccessorVar(self.buf.clone())
                    }
                    _ => ExprToken::Var(self.buf.clone()),
                };
                self.push_token(Kind::ExprToken(token));
            }
        }

        self.pop_state_type(State::ExprParsingVarOrKeyword);
        self.push_state(State::ExprParsedVarOrKeyword, None);

        PipelineResult::Continue
    }

    fn expect_bracket_accessor_open(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '[' {
            // todo check previous token to see what type of bracket this is.
            // todo array declaration? array access?
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::BracketAccessorOpen));
            self.push_state(State::ExprParsedBracketOpen, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_bracket_accessor_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ']' {
            // todo check most recent bracket type to see what type of bracket this is.
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::BracketAccessorClose));
            self.pop_state_type(State::ExprParsedBracketOpen);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_negative_operator(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '-' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::Operator(Operator::Minus)));
            self.push_state(State::ExprParsedNegativeOperator, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_operator_start(&mut self) -> PipelineResult {
        let char = self.char;

        if Operator::is_operator_char(char) {
            self.reset_buffer();
            self.buf.push(char);
            self.pop_state_any(vec![State::ExprParsedNumber, State::ExprParsedVarOrKeyword]);

            return match Operator::get_match(&self.buf) {
                OperatorMatchResult::Matched(op) => {
                    self.push_token(Kind::ExprToken(ExprToken::Operator(op)));
                    self.push_state(State::ExprParsedOperator, None);
                    PipelineResult::Handled
                }
                OperatorMatchResult::MultipleMatches => {
                    self.push_state(State::ExprParsingOperator, None);
                    PipelineResult::Handled
                }
                OperatorMatchResult::None => PipelineResult::Err(format!(
                    r#""{}" does not match any operators or is not implemented"#,
                    self.buf
                )),
            };
        }

        PipelineResult::Continue
    }

    fn parse_operator(&mut self) -> PipelineResult {
        let char = self.char;

        if Operator::is_operator_char(char) {
            self.buf.push(char);

            match Operator::get_match(&self.buf) {
                OperatorMatchResult::Matched(op) => {
                    if self.state() == &State::ExprParsedNumber {
                        self.pop_state_type(State::ExprParsedNumber);
                    }
                    self.push_token(Kind::ExprToken(ExprToken::Operator(op)));
                    self.push_state(State::ExprParsedOperator, None);
                    self.pop_state_type(State::ExprParsingOperator);
                    PipelineResult::Handled
                }
                OperatorMatchResult::MultipleMatches => PipelineResult::Handled,
                OperatorMatchResult::None => PipelineResult::Err(format!(
                    r#""{}" does not match any operators or is not implemented"#,
                    self.buf
                )),
            }
        } else {
            match Operator::get_exact(&self.buf) {
                Some(op) => {
                    self.push_token(Kind::ExprToken(ExprToken::Operator(op)));
                    self.pop_state_type(State::ExprParsingOperator);
                    self.push_state(State::ExprParsedOperator, None);
                    PipelineResult::Continue
                }
                None => PipelineResult::Err(format!(
                    r#""{}" does not match any operators or is not implemented"#,
                    self.buf
                )),
            }
        }
    }

    fn expect_var_accessor(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '.' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::VarAccessorDot));
            self.pop_state_type(State::ExprParsedVarOrKeyword);
            self.push_state(State::ExprParsingVarOrKeyword, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_parenthesis_close(&mut self) -> PipelineResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();

            match most_recent_parenthesis_open(&self.tokens) {
                Some(Kind::ExprToken(ExprToken::Operator(Operator::ParenthesisOpen))) => {
                    self.push_token(Kind::ExprToken(ExprToken::Operator(
                        Operator::ParenthesisClose,
                    )));
                }
                Some(Kind::FunctionParenthesisOpen) => {
                    self.push_token(Kind::FunctionParenthesisClose);
                    self.pop_state_any(vec![
                        State::ExprParsedString,
                        State::ExprParsedNumber,
                        State::ExprParsedVarOrKeyword,
                        State::ExprParsedParenthesisClose,
                    ]);
                    self.pop_state_type(State::ParsingFunctionArgs);
                }
                Some(Kind::ForDirectiveParenthesisOpen) => {
                    self.push_token(Kind::ForDirectiveParenthesisClose);
                }
                None => panic!("Hanging parenthesis close."),
                _ => unreachable!(),
            }

            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_slash(&mut self) -> PipelineResult {
        let _char = self.char;

        PipelineResult::Continue
    }

    fn expect_dot(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '.' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::UnresolvedDot));
            self.push_state(State::ExprResolvingDot, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_bracket_open(&mut self) -> PipelineResult {
        let _char = self.char;

        PipelineResult::Continue
    }

    fn resolve_dot(&mut self) -> PipelineResult {
        let char = self.char;
        assert_matches!(
            self.tokens.last().unwrap().kind(),
            Kind::ExprToken(ExprToken::UnresolvedDot)
        );

        if char.is_ascii_digit() || matches!(char, ',' | '}' | ')') {
            self.tokens.pop(); // Pop the unresolved dot
            let prev = self.tokens.pop().unwrap();
            if let Kind::ExprToken(ExprToken::Number(num)) = prev.kind() {
                let mut num = num.clone();
                num.push('.');
                self.tokens.push(Token::new(
                    prev.start(),
                    Kind::ExprToken(ExprToken::Number(num)),
                    prev.line(),
                    prev.column(),
                ));
                self.pop_state_type(State::ExprResolvingDot);
                return if char.is_ascii_digit() {
                    self.push_state(State::ExprParsingFractionalNumber, Some(char));
                    PipelineResult::Handled
                } else {
                    PipelineResult::Continue
                };
            };
        }

        if is_valid_var_start(char) {
            // Is a var accessor dot
            self.tokens.pop(); // Pop the unresolved dot
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::VarAccessorDot));
            self.pop_state_type(State::ExprResolvingDot);
            self.push_state(State::ExprParsingVarOrKeyword, Some(char))
        }

        PipelineResult::Continue
    }

    fn resolve_slash(&mut self) -> PipelineResult {
        todo!();
    }

    fn expect_fractional_number_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_digit() {
            self.reset_buffer();
            self.push_state(State::ExprParsingFractionalNumber, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_fractional_number(&mut self) -> PipelineResult {
        let char = self.char;

        if char.is_ascii_digit() {
            self.buf.push(char);
            return PipelineResult::Handled;
        }

        let mut num_tok = self.tokens.pop().unwrap();
        if let Kind::ExprToken(ExprToken::Number(num)) = num_tok.kind_mut().take().unwrap() {
            self.tokens.push(Token::new(
                num_tok.start(),
                Kind::ExprToken(ExprToken::Number(format!("{}{}", num, self.buf))),
                num_tok.line(),
                num_tok.column(),
            ));
            self.pop_state_type(State::ExprParsingFractionalNumber);
        }

        PipelineResult::Continue
    }

    fn expect_concatenation_operator(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '+' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::Operator(Operator::Plus)));
            self.pop_state_type(State::ExprParsedString);
            self.push_state(State::ExprParsedOperator, None);
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn expect_js_separator_start(&mut self) -> PipelineResult {
        let char = self.char;

        if char == '\'' {
            self.reset_buffer();
            self.push_state(State::ParsingJavascriptSeparator, Some(char));
            return PipelineResult::Handled;
        }

        PipelineResult::Continue
    }

    fn parse_js_separator(&mut self) -> PipelineResult {
        let char = self.char;
        let separator = "'''js";

        self.buf.push(char);

        if !separator.starts_with(self.buf.as_str()) {
            self.buf.pop();
            return PipelineResult::ErrUnexpected;
        }

        if self.buf == separator {
            self.push_token(Kind::JavaScriptSectionSeparator);
            self.pop_state_type(State::ParsingJavascriptSeparator);
            self.push_state(State::GatheringJavaScript, None);
        }

        PipelineResult::Handled
    }

    fn gather_js(&mut self) -> PipelineResult {
        self.buf.push(self.char);
        PipelineResult::Handled
    }
}

#[derive(Debug)]
enum PipelineResult {
    Handled,
    Continue,
    Err(String),
    ErrUnexpected,
}
