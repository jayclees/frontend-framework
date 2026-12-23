mod helper;
mod state;
pub(crate) mod token;

use crate::directive::{Directive, DirectiveValueType};
use crate::error::ErrorType;
use crate::tokenizer::helper::{add_meta_info, is_valid_var_char, is_valid_var_start};
use crate::tokenizer::state::Pipe;
use crate::tokenizer::token::{ExprToken, Operator, OperatorMatchResult};
use state::State;
use std::assert_matches;
use std::cell::RefCell;
use std::fmt::Debug;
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

    #[rustfmt::skip]
    pub fn tokenize(&mut self) -> Result<Vec<Token>, ErrorType> {
        let string = self.resolve_source()?;
        let expr_start = vec![
            Pipe::ExpectSlash,
            Pipe::ExpectNumberStart,
            Pipe::ExpectStringStart,
            Pipe::ExpectVarOrKeywordStart,
            Pipe::ExpectNegativeOperator,
            Pipe::ExpectExprParenthesisOpen,
            Pipe::ExpectArrayOpen,
        ];
        let expect_after_expr = vec![
            (State::ExprParsedParenthesisOpen, Pipe::ExpectExprParenthesisClose),
            (State::ExprParsingArray, Pipe::ExpectArrayClose),
            (State::ExprParsingMethodArgs, Pipe::ExpectMethodArgsClose),
            (State::ParsingFunctionArgs, Pipe::ExpectFunctionArgsClose),
            (State::ParsingDirective, Pipe::ExpectDirectiveClose),
            (State::ParsingListenerHandlerArgs, Pipe::ExpectListenerHandlerArgsClose),
            (State::ParsingBlock, Pipe::ExpectBlockClose),
        ];
        fn c(mut a: Vec<Pipe>, mut b: Vec<Pipe>) -> Vec<Pipe> {
            a.append(&mut b);
            a
        }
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
                    Pipe::ExpectListenerOpenStart,
                    Pipe::ExpectAttrColon,
                    Pipe::ExpectCommentStart,
                ]),
                State::ResolvingIdentifier => self.pipeline(vec![
                    Pipe::ResolveIdentifierType,
                    Pipe::ExpectBlockOpen,
                    Pipe::ExpectAttrColon,
                    Pipe::ExpectDirectiveOpen,
                    Pipe::ExpectListenerOpenStart,
                    Pipe::ExpectCommentStart,
                ]),
                State::ParsedBlockIdentifier => self.pipeline(vec![
                    Pipe::ExpectBlockOpen,
                    Pipe::ExpectDirectiveOpen,
                    Pipe::ExpectListenerOpenStart,
                    Pipe::ExpectCommentStart,
                ]),
                State::ParsedAttrIdentifier => self.pipeline(vec![
                    Pipe::ExpectAttrColon,
                    Pipe::ExpectCommentStart,
                ]),
                State::ParsingBlock => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectIdentifierStart,
                    Pipe::ExpectBlockClose,
                    Pipe::ExpectFunctionStart,
                    Pipe::ExpectPropStart,
                ]),
                State::ParsedAttrColon => self.pipeline(expr_start.clone()),
                State::ParsingPropIdentifier => self.pipeline(vec![
                    Pipe::ParsePropIdentifier,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectPropColon,
                ]),
                State::ExpectPropColon => self.pipeline(vec![
                    Pipe::ExpectPropColon,
                    Pipe::ExpectCommentStart,
                ]),
                State::ParsedPropColon => self.pipeline(expr_start.clone()),

                // Functions...
                State::ParsingFunctionIdentifier => self.pipeline(vec![
                    Pipe::ParseFunctionIdentifier,
                    Pipe::ExpectFunctionParenthesisOpen,
                ]),
                State::ExpectFunctionParenthesisOpen => self.pipeline(vec![
                    Pipe::ExpectFunctionParenthesisOpen,
                ]),
                State::ParsingFunctionArgs => self.pipeline(c(expr_start.clone(), vec![
                    Pipe::ExpectFunctionArgsClose,
                ])),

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
                State::DirectiveExprStart => self.pipeline(expr_start.clone()),
                State::ExpectDirectiveClose => self.pipeline(vec![
                    Pipe::ExpectDirectiveClose,
                ]),

                // For directive...
                State::ExpectForItemVarParenthOrVarStart => self.pipeline(vec![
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
                State::ExpectForItemIndexComma => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForItemIndexComma,
                ]),
                State::ExpectForItemVarStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForItemVarStart,
                ]),
                State::ExpectForItemVarParenthesisClose => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForItemParenthesisClose,
                ]),
                State::ParsingForItemVar => self.pipeline(vec![
                    Pipe::ParseForItemVar,
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectForItemParenthesisClose,
                ]),
                State::ParsingForInKeyword => self.pipeline(vec![
                    Pipe::ParseForInKeyword,
                    Pipe::ExpectCommentStart,
                ]),
                State::ForIterExprStart => self.pipeline(expr_start.clone()),
                State::ParsingForItemIndexVar => self.pipeline(vec![
                    Pipe::ParseForItemIndexVar,
                    Pipe::ExpectForItemIndexComma,
                    Pipe::ExpectCommentStart,
                ]),

                // Event listeners...
                State::ParsingListenerOpen => self.pipeline(vec![
                    Pipe::ParseListenerOpen
                ]),
                State::ParsedListenerOpen => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectListenerIdentifierStart,
                ]),
                State::ParsingListenerIdentifier => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ParseListenerIdentifier,
                    Pipe::ExpectListenerIdentifierColon,
                ]),
                State::ParsedListenerIdentifier => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectListenerIdentifierColon,
                ]),
                State::ExpectListenerHandlerStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectListenerHandlerStart,
                ]),
                State::ParsingListenerHandlerIdentifier => self.pipeline(vec![
                    Pipe::ParseListenerHandlerIdentifier,
                    Pipe::ExpectListenerHandlerArgsOpen,
                ]),
                State::ExpectListenerHandlerArgsOpen => self.pipeline(vec![
                    Pipe::ExpectListenerHandlerArgsOpen,
                ]),
                State::ParsingListenerHandlerArgs => self.pipeline(c(expr_start.clone(), vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectListenerHandlerArgsSeparator,
                    self.expect_conditional(vec![
                        (State::ExprParsedParenthesisOpen, Pipe::ExpectExprParenthesisClose),
                        (State::ExprParsingArray, Pipe::ExpectArrayClose),
                    ]),
                    Pipe::ExpectListenerHandlerArgsClose,
                ])),
                State::ExpectListenerClose => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectListenerClose,
                ]),

                // Expressions...
                State::ExprParsingNumber => self.pipeline(vec![
                    Pipe::ParseNumber,
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectDot,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprParsedNumber => self.pipeline(vec![
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(vec![
                        (State::ExprParsedParenthesisOpen, Pipe::ExpectExprParenthesisClose),
                        (State::ExprParsingArray, Pipe::ExpectArrayClose),
                        (State::ParsingFunctionArgs, Pipe::ExpectFunctionArgsClose),
                        (State::ParsingDirective, Pipe::ExpectDirectiveClose),
                        (State::ParsingBlock, Pipe::ExpectBlockClose),
                    ]),
                ]),
                State::ExprParsingFractionalNumber => self.pipeline(vec![
                    Pipe::ParseFractionalNumber,
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprExpectStringStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectStringStart,
                ]),
                State::ExprParsingString => self.pipeline(vec![
                    Pipe::ParseString,
                ]),
                State::ExprParsedString => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectConcatenationOperator,
                    Pipe::ExpectFieldAccessorDot,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprExpectVarOrKeywordStart => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectVarOrKeywordStart,
                ]),
                State::ExprParsingVarOrKeyword => self.pipeline(vec![
                    Pipe::ParseVarOrKeyword,
                    Pipe::ExpectSlash,
                    Pipe::ExpectFieldAccessorDot,
                    Pipe::ExpectSeparator,
                    Pipe::ExpectMethodArgsOpen,
                    Pipe::ExpectCommentStart,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprParsedVarOrKeyword => self.pipeline(vec![
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectSlash,
                    Pipe::ExpectFieldAccessorDot,
                    Pipe::ExpectSeparator,
                    Pipe::ExpectMethodArgsOpen,
                    Pipe::ExpectCommentStart,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprParsingOperator => self.pipeline(c(vec![
                    Pipe::ParseOperator,
                ], expr_start.clone())),
                State::ExprParsedOperator => self.pipeline(expr_start.clone()),
                State::ExprParsedBracketOpen => self.pipeline(vec![
                    Pipe::UNIMPLEMENTED,
                ]),
                State::ExprParsedParenthesisOpen => self.pipeline(expr_start.clone()),
                State::ExprParsedParenthesisClose => self.pipeline(vec![
                    Pipe::ExpectSlash,
                    Pipe::ExpectOperatorStart,
                    Pipe::ExpectFieldAccessorDot,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprResolvingDot => self.pipeline(vec![
                    Pipe::ResolveDot,
                    Pipe::ExpectFractionalNumberStart,
                    Pipe::ExpectVarOrKeywordStart,
                    Pipe::ExpectMethodArgsOpen,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),
                State::ExprParsedNegativeOperator => self.pipeline(vec![
                    Pipe::ExpectNumberStart,
                ]),
                // expect operand start or comma (if operand parsed) or array close
                State::ExprParsingArray => self.pipeline(c(expr_start.clone(), vec![
                    Pipe::ExpectArrayItemSeparator,
                    Pipe::ExpectArrayClose,
                ])),
                State::ExprParsedArray => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone()),
                ]),

                // Methods...
                State::ExprParsingMethodArgs => self.pipeline(c(expr_start.clone(), vec![
                    Pipe::ExpectMethodArgsClose,
                ])),
                State::ExprParsedMethod => self.pipeline(vec![
                    Pipe::ExpectCommentStart,
                    Pipe::ExpectSeparator,
                    self.expect_conditional(expect_after_expr.clone())
                ]),

                // Etc...
                State::ParsingJavascriptSeparator => self.pipeline(vec![
                    Pipe::ParseJavaScriptSeparator,
                ]),
                State::GatheringJavaScript => self.pipeline(vec![
                    Pipe::GatherJavaScript,
                ]),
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

        // self._match_with_source();

        Ok(std::mem::take(&mut self.tokens))
    }

    fn pipeline(&mut self, pipes: Vec<Pipe>) -> Result<(), ErrorType> {
        // dbg!(self.state());
        for pipe in pipes {
            // dbg!(&pipe);
            #[rustfmt::skip]
            let result = match pipe {
                Pipe::UNIMPLEMENTED => unimplemented!(),
                Pipe::NOOP => PipeResult::Continue,
                Pipe::ExpectIdentifierStart => self.expect_identifier_start(),
                Pipe::ParseIdentifierChar => self.parse_identifier_char(),
                Pipe::ResolveIdentifierType => self.resolve_identifier_type(),
                Pipe::ExpectCommentStart => self.expect_comment_start(),
                Pipe::ResolveCommentType => self.resolve_comment_type(),
                Pipe::ParseLineComment => self.parse_line_comment(),
                Pipe::ParseBlockComment => self.parse_block_comment(),
                Pipe::ExpectBlockOpen => self.expect_block_open(),
                Pipe::ExpectBlockClose => self.expect_block_close(),
                Pipe::ExpectAttrColon => self.expect_attr_colon(),
                Pipe::ExpectSeparator => self.expect_separator(),

                // Props
                Pipe::ExpectPropStart => self.expect_prop_start(),
                Pipe::ParsePropIdentifier => self.parse_prop_identifier(),
                Pipe::ExpectPropColon => self.expect_prop_colon(),

                // Functions
                Pipe::ExpectFunctionStart => self.expect_function_start(),
                Pipe::ParseFunctionIdentifier => self.parse_function_identifier(),
                Pipe::ExpectFunctionParenthesisOpen => self.expect_function_parenthesis_open(),
                Pipe::ExpectFunctionArgsClose => self.expect_function_parenthesis_close(),
                Pipe::ExpectFunctionArgSeparator => self.expect_function_arg_separator(),

                // Directives...
                Pipe::ExpectDirectiveOpen => self.expect_directive_open(),
                Pipe::ExpectDirectiveIdentifierStart => self.expect_directive_identifier_start(),
                Pipe::ParseDirectiveIdentifier => self.parse_directive_identifier(),
                Pipe::ExpectDirectiveColon => self.expect_directive_colon(),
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
                Pipe::ExpectListenerOpenStart => self.expect_listener_open_start(),
                Pipe::ParseListenerOpen => self.parse_listener_open(),
                Pipe::ExpectListenerIdentifierStart => self.expect_listener_identifier_start(),
                Pipe::ParseListenerIdentifier => self.parse_listener_identifier(),
                Pipe::ExpectListenerIdentifierColon => self.expect_listener_identifier_colon(),
                Pipe::ExpectListenerClose => self.expect_listener_close(),
                Pipe::ExpectListenerHandlerStart => self.expect_listener_handler_start(),
                Pipe::ParseListenerHandlerIdentifier => self.parse_listener_handler_identifier(),
                Pipe::ExpectListenerHandlerArgsOpen => self.expect_listener_args_open(),
                Pipe::ExpectListenerHandlerArgsSeparator => self.expect_listener_handler_args_separator(),
                Pipe::ExpectListenerHandlerArgsClose => self.expect_listener_handler_args_close(),

                // Expressions
                Pipe::ExpectStringStart => self.expect_string_start(),
                Pipe::ExpectNumberStart => self.expect_number_start(),
                Pipe::ExpectVarOrKeywordStart => self.expect_var_or_keyword_start(),
                Pipe::ExpectExprParenthesisOpen => self.expect_expr_parenthesis_open(),
                Pipe::ExpectExprParenthesisClose => self.expect_expr_parenthesis_close(),
                Pipe::ParseString => self.parse_string(),
                Pipe::ParseNumber => self.parse_number(),
                Pipe::ParseVarOrKeyword => self.parse_var_or_keyword(),
                Pipe::ParseOperator => self.parse_operator(),
                Pipe::ExpectFieldAccessorDot => self.expect_field_accessor_dot(),
                Pipe::ExpectNegativeOperator => self.expect_negative_operator(),
                Pipe::ExpectOperatorStart => self.expect_operator_start(),
                Pipe::ExpectSlash => self.expect_slash(),
                Pipe::ExpectDot => self.expect_dot(),
                Pipe::ResolveDot => self.resolve_dot(),
                Pipe::ExpectFractionalNumberStart => self.expect_fractional_number_start(),
                Pipe::ParseFractionalNumber => self.parse_fractional_number(),
                Pipe::ExpectConcatenationOperator => self.expect_concatenation_operator(),
                Pipe::ExpectArrayOpen => self.expect_array_open(),
                Pipe::ExpectArrayClose => self.expect_array_close(),
                Pipe::ExpectArrayItemSeparator => self.expect_array_item_separator(),

                Pipe::ExpectMethodArgsOpen => self.expect_method_args_open(),
                Pipe::ExpectMethodArgSeparator => self.expect_method_arg_separator(),
                Pipe::ExpectMethodArgsClose => self.expect_method_args_close(),

                // Other...
                Pipe::ExpectJavaScriptSeparatorStart => self.expect_js_separator_start(),
                Pipe::ParseJavaScriptSeparator => self.parse_js_separator(),
                Pipe::GatherJavaScript => self.gather_js(),
        };

            match result {
                PipeResult::Handled => return Ok(()),
                PipeResult::Continue => { /* Continue to next pipe or finish loop. */ }
                PipeResult::Err(msg) => return Err(self.err_msg(msg)),
                PipeResult::ErrUnexpected => return Err(self.err_unexpected()),
            };
        }

        if !self.char.is_ascii_whitespace() {
            // dbg!(&self.tokens);
            return Err(ErrorType::tokenizer(format!(
                r#"Pipeline finished unhandled. Unexpected token "{}".
State history: {:?}.
{}:{}:{}"#,
                self.char,
                self.state_history,
                add_meta_info(self.resolve_source()?, self.line, self.column),
                self.line,
                self.column,
            )));
        }

        Ok(())
    }

    fn expect_conditional(&self, map: Vec<(State, Pipe)>) -> Pipe {
        let mut highest_opt: Option<(State, Pipe, usize)> = None;

        for (state, pipe) in map {
            if let Some(new_index) = self.state_history.iter().rposition(|s| s == &state) {
                // if self.state() == &State::ExprParsedString {
                //     if &state == &State::ExprParsingMethodArgs {
                //         dbg!(new_index);
                //     }
                // }

                match highest_opt.as_ref() {
                    Some((_, _, current_highest)) => {
                        if &new_index > current_highest {
                            highest_opt = Some((state, pipe, new_index));
                        }
                    }
                    None => highest_opt = Some((state, pipe, new_index)),
                }
            }
        }

        match highest_opt {
            Some((state, pipe, _)) => pipe,
            None => Pipe::NOOP,
        }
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
        let last = self.state();
        if last != &state {
            panic!(
                "Expected to pop \"{}\", found \"{}\" instead.\n{}",
                state,
                last,
                self.debug_info()
            );
        }
        self.state_history.pop();
    }

    fn pop_state_conditional(&mut self, state: State) {
        if self.state() == &state {
            self.pop_state();
        }
    }

    fn pop_state_any(&mut self, states: Vec<State>) {
        for state in &states {
            if self.state() == state {
                self.pop_state_type(state.clone());
                return;
            }
        }

        panic!("Failed to pop any of {:?}.\n{}", states, self.debug_info())
    }

    fn pop_state_any_conditional(&mut self, states: Vec<State>) {
        for state in &states {
            if self.state() == state {
                self.pop_state_type(state.clone());
                return;
            }
        }
    }

    fn pop_parsed_operand_state(&mut self) {
        self.pop_state_any(vec![
            State::ExprParsedNumber,
            State::ExprParsedString,
            State::ExprParsedArray,
            State::ExprParsedVarOrKeyword,
            State::ExprParsedParenthesisClose,
            State::ExprParsedMethod,
        ]);
    }

    fn state_operand_parsed(&self) -> bool {
        matches!(
            self.state(),
            State::ExprParsedNumber
                | State::ExprParsedString
                | State::ExprParsedArray
                | State::ExprParsedVarOrKeyword
                | State::ExprParsedParenthesisClose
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

    fn last_token(&self) -> &Token {
        self.tokens
            .last()
            .expect("Tokens should not be empty at this point.")
    }

    fn replace_last_kind(&mut self, kind: Kind) {
        match self.tokens.pop() {
            Some(mut last) => {
                last.set_kind(kind);
            }
            None => unreachable!(),
        };
    }

    fn reset_buffer(&mut self) {
        self.buf.clear();
        self.buf_start.replace(self.cursor);
    }

    fn debug_info(&self) -> String {
        let source = self.resolve_source().expect("Should  not fail here.");

        format!(
            r#"Char: "{}"
State history: {:?}
{}:{}:{}"#,
            self.char,
            self.state_history,
            add_meta_info(source, self.line, self.column),
            self.line,
            self.column,
        )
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
        let source = read_to_string(PathBuf::from(self.source_path.as_ref().unwrap())).unwrap();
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

            highlighted.push_str(
                format!(
                    r#"{}<span class="{}">{}</span>"#,
                    whitespace,
                    html_escape::encode_double_quoted_attribute(&token.kind().to_string()),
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

        let layout = read_to_string("generated/layout.html")
            .unwrap()
            .replace("{REPLACE}", highlighted.as_str());
        let bytes = layout.as_bytes();
        let written = OpenOptions::new()
            .create(true)
            .truncate(true)
            .write(true)
            .open("dist/generated.html")
            .unwrap()
            .write(bytes);

        if let Ok(written) = written {
            if written == bytes.len() {
                println!("{written} bytes written to dist/generated.html");
            } else {
                eprintln!(
                    "Failed to successfully write to dist/generated.html. {}/{} bytes written.",
                    bytes.len(),
                    written
                );
            }
        } else {
            dbg!("Failed to write to dist/generated.html");
        }
    }

    // Pipes start...

    fn expect_identifier_start(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_alphabetic() {
            self.reset_buffer();
            self.buf.push(char);
            self.push_state(State::ParsingIdentifier, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_identifier_char(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_alphanumeric() || char == '-' || char == '_' {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.pop_state_type(State::ParsingIdentifier);
        self.push_state(State::ResolvingIdentifier, None);

        PipeResult::Continue
    }

    fn resolve_identifier_type(&mut self) -> PipeResult {
        let char = self.char;

        if matches!(char, '[' | '@' | '{') {
            self.push_token(Kind::BlockIdentifier(self.buf.clone()));
            self.pop_state_type(State::ResolvingIdentifier);
            self.push_state(State::ParsedBlockIdentifier, None);
        } else if char == ':' {
            if self.tokens.is_empty() {
                return PipeResult::ErrUnexpected;
            }
            self.push_token(Kind::AttrIdentifier(self.buf.clone()));
            self.pop_state_type(State::ResolvingIdentifier);
            self.push_state(State::ParsedAttrIdentifier, None);
        } else if !char.is_ascii_whitespace() {
            return PipeResult::ErrUnexpected;
        }

        PipeResult::Continue
    }

    fn expect_comment_start(&mut self) -> PipeResult {
        let char = self.char;

        if char == '/' {
            self.reset_buffer();
            self.push_state(State::ResolvingCommentType, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn resolve_comment_type(&mut self) -> PipeResult {
        let char = self.char;

        if char == '/' {
            self.pop_state();
            self.push_state(State::ParsingLineComment, Some(char));
            return PipeResult::Handled;
        }

        if char == '*' {
            self.pop_state();
            self.push_state(State::ParsingBlockComment, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::ErrUnexpected
    }

    fn parse_line_comment(&mut self) -> PipeResult {
        let char = self.char;

        if char == '\n' {
            self.buf.push(char);
            self.push_token(Kind::LineComment(self.buf.clone()));
            self.pop_state_type(State::ParsingLineComment);
        } else {
            self.buf.push(char);
        }

        PipeResult::Handled
    }

    fn parse_block_comment(&mut self) -> PipeResult {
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

        PipeResult::Handled
    }

    fn expect_block_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '{' {
            self.reset_buffer();
            if self.state() == &State::ParsedBlockIdentifier {
                self.pop_state_type(State::ParsedBlockIdentifier);
            }
            self.push_token(Kind::BlockOpen);
            self.push_state(State::ParsingBlock, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_block_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == '}' {
            self.reset_buffer();
            self.push_token(Kind::BlockClose);

            if self.state_operand_parsed() {
                self.pop_state();
                self.pop_state_any(vec![State::ParsedAttrColon, State::ParsedPropColon]);
            }

            self.pop_state_type(State::ParsingBlock);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_attr_colon(&mut self) -> PipeResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::AttrColon);
            self.pop_state_type(State::ParsedAttrIdentifier);
            self.push_state(State::ParsedAttrColon, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_separator(&mut self) -> PipeResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            let mut kind = None;

            for state in self.state_history.iter().rev() {
                kind = match state {
                    State::ExprParsingArray => Some(Kind::ExprToken(ExprToken::ArrayItemSeparator)),
                    State::ParsingFunctionArgs => Some(Kind::FunctionArgSeparator),
                    State::ParsingListenerHandlerArgs => Some(Kind::EventListenerHandlerArgSeparator),
                    State::ExprParsingMethodArgs => Some(Kind::ExprToken(ExprToken::MethodArgSeparator)),
                    State::ParsingBlock => Some(Kind::BlockItemSeparator),
                    _ => None,
                };
                if kind.is_some() {
                    break;
                }
            }
            if let Some(kind) = kind {
                self.push_token(kind);
            }

            self.pop_state_any(vec![
                State::ExprParsedString,
                State::ExprParsedNumber,
                State::ExprParsedVarOrKeyword,
                State::ExprParsedArray,
                State::ExprParsedMethod,
            ]);

            self.pop_state_any_conditional(vec![State::ParsedAttrColon, State::ParsedPropColon]);

            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    // Props

    fn expect_prop_start(&mut self) -> PipeResult {
        let char = self.char;

        if char == '>' {
            self.reset_buffer();
            self.push_state(State::ParsingPropIdentifier, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_prop_identifier(&mut self) -> PipeResult {
        let char = self.char;

        if self.buf == ">" {
            return if is_valid_var_start(char) {
                self.buf.push(char);
                PipeResult::Handled
            } else {
                PipeResult::ErrUnexpected
            };
        } else if is_valid_var_char(char) {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::PropIdentifier(self.buf.clone()));

        if char.is_ascii_whitespace() {
            self.pop_state_type(State::ParsingPropIdentifier);
            self.push_state(State::ExpectPropColon, None);
        }

        PipeResult::Continue
    }

    fn expect_prop_colon(&mut self) -> PipeResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::PropColon);
            self.pop_state_conditional(State::ParsingPropIdentifier);
            self.push_state(State::ParsedPropColon, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    // Functions

    fn expect_function_start(&mut self) -> PipeResult {
        let char = self.char;

        if char == '@' {
            self.reset_buffer();
            self.push_token(Kind::FunctionIdentifierSymbol);
            self.push_state(State::ParsingFunctionIdentifier, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_function_identifier(&mut self) -> PipeResult {
        let char = self.char;

        if self.buf.is_empty() {
            return if char.is_ascii_alphabetic() {
                self.reset_buffer();
                self.buf.push(char);
                PipeResult::Handled
            } else {
                PipeResult::ErrUnexpected
            };
        } else if char.is_ascii_alphanumeric() {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::FunctionIdentifier(self.buf.clone()));
        self.pop_state_type(State::ParsingFunctionIdentifier);
        self.push_state(State::ExpectFunctionParenthesisOpen, None);

        PipeResult::Continue
    }

    fn expect_function_parenthesis_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::FunctionParenthesisOpen);
            self.pop_state_conditional(State::ExpectFunctionParenthesisOpen);
            self.push_state(State::ParsingFunctionArgs, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_function_parenthesis_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();
            self.push_token(Kind::FunctionParenthesisClose);
            self.pop_parsed_operand_state();
            self.pop_state_type(State::ParsingFunctionArgs);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_function_arg_separator(&mut self) -> PipeResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::FunctionArgSeparator);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    // Directives

    fn expect_directive_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '[' {
            self.reset_buffer();
            self.push_token(Kind::DirectiveOpen);
            self.push_state(State::ParsingDirective, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_directive_identifier_start(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_alphabetic() {
            self.reset_buffer();
            self.push_state(State::ParsingDirectiveIdentifier, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_directive_identifier(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_alphanumeric() {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.active_directive = Some(Directive::from(self.buf.clone()));
        self.push_token(Kind::DirectiveIdentifier(self.buf.clone()));
        self.pop_state_type(State::ParsingDirectiveIdentifier);
        self.push_state(State::ParsedDirectiveIdentifier, None);

        PipeResult::Continue
    }

    fn expect_directive_colon(&mut self) -> PipeResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::DirectiveColon);
            match self.active_directive.as_ref().unwrap().value_type() {
                DirectiveValueType::Expression => self.push_state(State::DirectiveExprStart, None),
                DirectiveValueType::None => self.push_state(State::ExpectDirectiveClose, None),
                DirectiveValueType::String => self.push_state(State::ExprExpectStringStart, None),
                DirectiveValueType::ForStatement => {
                    self.push_state(State::ExpectForItemVarParenthOrVarStart, None)
                }
            }
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_directive_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ']' {
            if self.active_directive.is_none() {
                return PipeResult::Continue;
            }

            // We must first ensure that if the directive is being
            // closed, that it is being closed in a valid state.
            let active_directive = self.active_directive.as_ref().unwrap();

            match active_directive.value_type() {
                DirectiveValueType::Expression => match self.last_token().kind() {
                    Kind::ExprToken(_) => {
                        self.reset_buffer();
                        self.push_token(Kind::DirectiveClose);
                        if self.state_operand_parsed() {
                            self.pop_state();
                        }
                        self.pop_state_type(State::DirectiveExprStart);
                    }
                    Kind::DirectiveColon => {
                        return PipeResult::Err(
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
                            return PipeResult::Err(
                                "Expected directive expression before close.".to_lowercase(),
                            );
                        }
                    }
                    _ => {
                        return PipeResult::Err("Directive closed in an invalid state.".to_owned());
                    }
                },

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
                    if self.state_operand_parsed() {
                        self.pop_state();
                    }
                    self.pop_state_type(State::ForIterExprStart);
                }
            }

            self.pop_state_type(State::ParsedDirectiveIdentifier);
            self.pop_state_type(State::ParsingDirective);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    // For directive...

    fn expect_for_item_var_start(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_start(char) {
            self.reset_buffer();
            self.pop_state_any(vec![
                State::ExpectForItemVarStart,
                State::ExpectForItemVarParenthOrVarStart,
            ]);
            self.push_state(State::ParsingForItemVar, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_for_item_parenthesis_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::ForDirectiveParenthesisOpen);
            self.pop_state_type(State::ExpectForItemVarParenthOrVarStart);
            self.push_state(State::ParsedForParenthesisOpen, None);
            self.push_state(State::ExpectForItemIndexVarStart, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_for_item_parenthesis_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();
            self.push_token(Kind::ForDirectiveParenthesisClose);
            self.pop_state_any(vec![
                State::ExpectForItemVarParenthesisClose,
                State::ParsingForItemVar,
            ]);
            self.push_state(State::ParsingForInKeyword, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_for_index_item_var_start(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_start(char) {
            self.reset_buffer();
            self.pop_state_type(State::ExpectForItemIndexVarStart);
            self.push_state(State::ParsingForItemIndexVar, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_for_item_index_var(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_char(char) {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::ExprToken(ExprToken::Var(self.buf.clone())));
        self.pop_state_type(State::ParsingForItemIndexVar);
        self.push_state(State::ExpectForItemIndexComma, None);

        PipeResult::Continue
    }

    fn expect_for_item_index_comma(&mut self) -> PipeResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::ForDirectiveIndexComma);
            self.pop_state_type(State::ExpectForItemIndexComma);
            self.push_state(State::ExpectForItemVarStart, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_for_item_var(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_char(char) {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::ExprToken(ExprToken::Var(self.buf.clone())));
        self.pop_state_type(State::ParsingForItemVar);

        if self.state() == &State::ParsedForParenthesisOpen {
            self.pop_state_type(State::ParsedForParenthesisOpen);
            self.push_state(State::ExpectForItemVarParenthesisClose, None);
        } else {
            self.push_state(State::ParsingForInKeyword, None);
        }

        PipeResult::Continue
    }

    fn parse_for_in_keyword(&mut self) -> PipeResult {
        let char = self.char;

        if self.buf.is_empty() {
            if char == 'i' || char == 'I' {
                self.reset_buffer();
                self.buf.push(char);
                PipeResult::Handled
            } else {
                PipeResult::Continue
            }
        } else if self.buf.as_str() == "i" && (char == 'n' || char == 'N') {
            self.push_token(Kind::ForDirectiveInKeyword);
            self.pop_state_type(State::ParsingForInKeyword);
            self.push_state(State::ForIterExprStart, None);
            PipeResult::Handled
        } else {
            PipeResult::ErrUnexpected
        }
    }

    // Event Listeners

    fn expect_listener_open_start(&mut self) -> PipeResult {
        let char = self.char;

        if char == '@' {
            self.reset_buffer();
            self.push_state(State::ParsingListenerOpen, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_listener_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '[' {
            self.push_token(Kind::EventListenerOpen);
            self.pop_state_type(State::ParsingListenerOpen);
            self.push_state(State::ParsedListenerOpen, None);
            return PipeResult::Handled;
        }

        PipeResult::ErrUnexpected
    }

    fn expect_listener_identifier_start(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_alphabetic() {
            self.reset_buffer();
            self.push_state(State::ParsingListenerIdentifier, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_listener_identifier(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_alphanumeric() {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::EventListenerIdentifier(self.buf.clone()));
        self.pop_state_type(State::ParsingListenerIdentifier);
        self.push_state(State::ParsedListenerIdentifier, None);

        PipeResult::Continue
    }

    fn expect_listener_identifier_colon(&mut self) -> PipeResult {
        let char = self.char;

        if char == ':' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerColon);
            self.push_state(State::ExpectListenerHandlerStart, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_listener_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ']' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerClose);
            self.pop_state_type(State::ExpectListenerClose);
            self.pop_state_type(State::ParsedListenerOpen);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_listener_handler_start(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_start(char) || char == '$' {
            self.reset_buffer();
            self.pop_state_type(State::ExpectListenerHandlerStart);
            self.pop_state_type(State::ParsedListenerIdentifier);
            self.push_state(State::ParsingListenerHandlerIdentifier, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_listener_handler_identifier(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_char(char) {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::EventListenerHandlerIdentifier(self.buf.clone()));
        self.pop_state_type(State::ParsingListenerHandlerIdentifier);
        self.push_state(State::ExpectListenerHandlerArgsOpen, None);

        PipeResult::Continue
    }

    fn expect_listener_args_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerHandlerOpen);
            self.pop_state_type(State::ExpectListenerHandlerArgsOpen);
            self.push_state(State::ParsingListenerHandlerArgs, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_listener_handler_args_separator(&mut self) -> PipeResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerHandlerArgSeparator);
            self.pop_state_type(State::ExpectListenerHandlerArgsOpen);
            self.push_state(State::ParsingListenerHandlerArgs, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_listener_handler_args_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();
            self.push_token(Kind::EventListenerHandlerClose);
            if self.state_operand_parsed() {
                self.pop_parsed_operand_state();
            }
            self.pop_state_type(State::ParsingListenerHandlerArgs);
            self.push_state(State::ExpectListenerClose, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    // Expressions

    fn expect_string_start(&mut self) -> PipeResult {
        let char = self.char;

        // todo support single quote
        if char == '"' {
            self.pop_state_conditional(State::ExprExpectStringStart);
            self.pop_state_conditional(State::ExprParsedOperator);
            self.reset_buffer();
            self.push_state(State::ExprParsingString, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_number_start(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_digit() {
            self.pop_state_conditional(State::ExprParsedNegativeOperator);
            self.pop_state_conditional(State::ExprParsedOperator);
            self.reset_buffer();
            self.push_state(State::ExprParsingNumber, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_var_or_keyword_start(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_start(char) {
            self.pop_state_conditional(State::ExprParsedOperator);
            self.reset_buffer();
            self.push_state(State::ExprParsingVarOrKeyword, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_expr_parenthesis_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::Operator(
                Operator::ParenthesisOpen,
            )));
            self.pop_state_conditional(State::ExprParsedOperator);
            self.push_state(State::ExprParsedParenthesisOpen, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_expr_parenthesis_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();

            return if let Some(index) = self
                .state_history
                .iter()
                .position(|s| matches!(s, State::ExprParsedParenthesisOpen))
            {
                self.pop_parsed_operand_state();
                self.push_token(Kind::ExprToken(ExprToken::Operator(
                    Operator::ParenthesisClose,
                )));
                self.state_history.remove(index);
                self.push_state(State::ExprParsedParenthesisClose, None);
                PipeResult::Handled
            } else {
                PipeResult::Err("Hanging parenthesis close.".to_owned())
            };
        }

        PipeResult::Continue
    }

    fn parse_string(&mut self) -> PipeResult {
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

        PipeResult::Handled
    }

    fn parse_number(&mut self) -> PipeResult {
        let char = self.char;

        if self.char.is_ascii_digit() {
            self.buf.push(char);
            return PipeResult::Handled;
        }

        self.push_token(Kind::ExprToken(ExprToken::Number(self.buf.clone())));
        self.pop_state_type(State::ExprParsingNumber);
        self.push_state(State::ExprParsedNumber, None);

        PipeResult::Continue
    }

    fn parse_var_or_keyword(&mut self) -> PipeResult {
        let char = self.char;

        if is_valid_var_char(char) {
            if self.buf.is_empty() {
                self.reset_buffer();
            }
            self.buf.push(char);
            return PipeResult::Handled;
        }

        // Ensure you aren't trying to do something like `my_var.true`
        // todo
        if matches!(
            self.buf.to_lowercase().as_str(),
            "true" | "false" | "null" | "nan"
        ) && matches!(
            self.last_token().kind(),
            Kind::ExprToken(ExprToken::FieldAccessorDot)
        ) {
            return PipeResult::Err(
                "Cannot use reserved keyword as var field accessor.".to_owned(),
            );
        }

        match self.buf.to_lowercase().as_str() {
            "true" => self.push_token(Kind::ExprToken(ExprToken::True)),
            "false" => self.push_token(Kind::ExprToken(ExprToken::False)),
            "null" => self.push_token(Kind::ExprToken(ExprToken::Null)),
            "nan" => unimplemented!(),
            _ => {
                let token = match self.tokens.last().unwrap().kind() {
                    Kind::ExprToken(ExprToken::FieldAccessorDot) => {
                        ExprToken::FieldAccessorVar(self.buf.clone())
                    }
                    _ => ExprToken::Var(self.buf.clone()),
                };
                self.push_token(Kind::ExprToken(token));
            }
        }

        self.pop_state_type(State::ExprParsingVarOrKeyword);
        self.push_state(State::ExprParsedVarOrKeyword, None);

        PipeResult::Continue
    }

    fn expect_negative_operator(&mut self) -> PipeResult {
        let char = self.char;

        if char == '-' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::Operator(Operator::Minus)));
            self.push_state(State::ExprParsedNegativeOperator, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_operator_start(&mut self) -> PipeResult {
        let char = self.char;

        if Operator::is_operator_char(char) {
            self.buf.push(char);
            return match Operator::get_match(self.buf.as_ref()) {
                OperatorMatchResult::Matched(op) => {
                    self.reset_buffer();
                    self.push_token(Kind::ExprToken(ExprToken::Operator(op)));
                    self.pop_state_any(vec![
                        State::ExprParsedNumber,
                        State::ExprParsedVarOrKeyword,
                        State::ExprParsedParenthesisClose,
                    ]);
                    self.push_state(State::ExprParsedOperator, None);
                    PipeResult::Handled
                }
                OperatorMatchResult::MultipleMatches => {
                    self.reset_buffer();
                    self.pop_state_any(vec![
                        State::ExprParsedNumber,
                        State::ExprParsedVarOrKeyword,
                        State::ExprParsedParenthesisClose,
                    ]);
                    self.push_state(State::ExprParsingOperator, Some(char));
                    PipeResult::Handled
                }
                OperatorMatchResult::None => PipeResult::Err(format!(
                    r#""{}" does not match any operators or is not implemented"#,
                    self.buf
                )),
            };
        }

        PipeResult::Continue
    }

    fn parse_operator(&mut self) -> PipeResult {
        let char = self.char;

        if Operator::is_operator_char(char) {
            self.buf.push(char);

            match Operator::get_match(&self.buf) {
                OperatorMatchResult::Matched(op) => {
                    self.pop_state_conditional(State::ExprParsedNumber);
                    self.push_token(Kind::ExprToken(ExprToken::Operator(op)));
                    self.pop_state_type(State::ExprParsingOperator);
                    self.push_state(State::ExprParsedOperator, None);
                    PipeResult::Handled
                }
                OperatorMatchResult::MultipleMatches => PipeResult::Handled,
                OperatorMatchResult::None => PipeResult::Err(format!(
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
                    PipeResult::Continue
                }
                None => PipeResult::Err(format!(
                    r#""{}" does not match any operators or is not implemented"#,
                    self.buf
                )),
            }
        }
    }

    fn expect_field_accessor_dot(&mut self) -> PipeResult {
        let char = self.char;

        if char == '.' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::FieldAccessorDot));
            self.pop_state_type(State::ExprParsedVarOrKeyword);
            self.push_state(State::ExprParsingVarOrKeyword, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_slash(&mut self) -> PipeResult {
        let _char = self.char;

        PipeResult::Continue
    }

    fn expect_dot(&mut self) -> PipeResult {
        let char = self.char;

        if char == '.' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::UnresolvedDot));
            self.push_state(State::ExprResolvingDot, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn resolve_dot(&mut self) -> PipeResult {
        let char = self.char;
        assert_matches!(
            self.tokens.last().unwrap().kind(),
            Kind::ExprToken(ExprToken::UnresolvedDot)
        );
        assert_matches!(
            self.tokens.iter().nth_back(1).unwrap().kind(),
            Kind::ExprToken(ExprToken::Number(_))
        );

        if is_valid_var_start(char) {
            self.replace_last_kind(Kind::ExprToken(ExprToken::FieldAccessorDot));
            self.pop_state_type(State::ExprResolvingDot);
            self.push_state(State::ExprParsingVarOrKeyword, Some(char));
            return PipeResult::Handled;
        } else if char == '(' {
            self.replace_last_kind(Kind::ExprToken(ExprToken::FieldAccessorDot));
            self.pop_state_type(State::ExprResolvingDot);
            // Let fall through for Pipe::ExpectMethodArgsOpen to handle
            return PipeResult::Continue;
        } else if !char.is_ascii_whitespace() {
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
                    self.pop_state_type(State::ExprParsedNumber);
                    self.push_state(State::ExprParsingFractionalNumber, Some(char));
                    PipeResult::Handled
                } else {
                    PipeResult::Continue
                };
            };
        }

        PipeResult::Continue
    }

    fn expect_fractional_number_start(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_digit() {
            self.reset_buffer();
            self.push_state(State::ExprParsingFractionalNumber, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_fractional_number(&mut self) -> PipeResult {
        let char = self.char;

        if char.is_ascii_digit() {
            self.buf.push(char);
            return PipeResult::Handled;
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
            self.push_state(State::ExprParsedNumber, None);
        }

        PipeResult::Continue
    }

    fn expect_concatenation_operator(&mut self) -> PipeResult {
        let char = self.char;

        if char == '+' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::Operator(Operator::Plus)));
            self.pop_state_type(State::ExprParsedString);
            self.push_state(State::ExprParsedOperator, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_array_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '[' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::ArrayOpen));
            self.push_state(State::ExprParsingArray, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_array_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ']' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::ArrayClose));
            self.pop_state_any_conditional(vec![
                State::ExprParsedNumber,
                State::ExprParsedString,
                State::ExprParsedVarOrKeyword,
                State::ExprParsedArray,
            ]);
            self.pop_state_type(State::ExprParsingArray);
            self.push_state(State::ExprParsedArray, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_array_item_separator(&mut self) -> PipeResult {
        let char = self.char;

        if char == ',' {
            assert_matches!(self.last_token().kind(), Kind::ExprToken(_));
            self.pop_state_conditional(State::ExprParsedVarOrKeyword);
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::ArrayClose));
        }

        PipeResult::Continue
    }

    // Methods...

    fn expect_method_args_open(&mut self) -> PipeResult {
        let char = self.char;

        if char == '(' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::MethodArgOpen));
            self.pop_state_type(State::ExprParsedVarOrKeyword);
            self.push_state(State::ExprParsingMethodArgs, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_method_arg_separator(&mut self) -> PipeResult {
        let char = self.char;

        if char == ',' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::MethodArgSeparator));
            self.pop_parsed_operand_state();
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn expect_method_args_close(&mut self) -> PipeResult {
        let char = self.char;

        if char == ')' {
            self.reset_buffer();
            self.push_token(Kind::ExprToken(ExprToken::MethodArgClose));
            if self.state_operand_parsed() {
                self.pop_parsed_operand_state();
            }
            self.pop_state_type(State::ExprParsingMethodArgs);
            self.push_state(State::ExprParsedMethod, None);
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    // Etc...

    fn expect_js_separator_start(&mut self) -> PipeResult {
        let char = self.char;

        if char == '\'' {
            self.reset_buffer();
            self.push_state(State::ParsingJavascriptSeparator, Some(char));
            return PipeResult::Handled;
        }

        PipeResult::Continue
    }

    fn parse_js_separator(&mut self) -> PipeResult {
        let char = self.char;
        let separator = "'''js";

        self.buf.push(char);

        if !separator.starts_with(self.buf.as_str()) {
            self.buf.pop();
            return PipeResult::ErrUnexpected;
        }

        if self.buf == separator {
            self.push_token(Kind::JavaScriptSectionSeparator);
            self.pop_state_type(State::ParsingJavascriptSeparator);
            self.push_state(State::GatheringJavaScript, None);
        }

        PipeResult::Handled
    }

    fn gather_js(&mut self) -> PipeResult {
        self.buf.push(self.char);
        PipeResult::Handled
    }
}

#[derive(Debug)]
enum PipeResult {
    Handled,
    Continue,
    Err(String),
    ErrUnexpected,
}
