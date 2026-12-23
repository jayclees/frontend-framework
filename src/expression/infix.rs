use crate::expression::postfix::Postfix;
use crate::expression::{MethodCall, Part, VarQueryPart};
use crate::tokenizer::token::{ExprToken, Operator};

#[derive(Debug, Clone)]
pub(crate) struct Infix {
    infix: Vec<Part>,
    part_builders: Vec<Builder>,
    converted: bool,
}

#[derive(Debug, Clone)]
enum Builder {
    Arr(ArrBuilder),
    VarQuery(Vec<VarQueryPart>),
    MethodCall(MethodCall),
}

#[derive(Debug)]
enum Result {
    Handled,
    NotHandled(ExprToken),
    HandleArr(Vec<Postfix>),
}

#[derive(Debug, Clone)]
struct ArrBuilder {
    items: Vec<Postfix>,
    buf: Option<Infix>,
}

impl ArrBuilder {
    fn new() -> Self {
        Self {
            items: vec![],
            buf: Some(Infix::new()),
        }
    }

    fn push(&mut self, postfix: Postfix) {
        self.items.push(postfix);
    }

    fn add_to_buf(&mut self, expr_tok: ExprToken, level: usize) -> Result {
        self.buf.as_mut().unwrap().add_inner(expr_tok, level + 1)
    }

    fn add_part(&mut self, part: Part) {
        self.buf.as_mut().unwrap().add_part(part)
    }

    fn consume_buf(&mut self) {
        self.items
            .push(self.buf.replace(Infix::new()).unwrap().convert());
    }

    fn consume_buf_conditional(&mut self) {
        let option = self
            .buf
            .replace(Infix::new())
            .unwrap()
            .convert_conditional();
        if let Some(postfix) = option {
            self.items.push(postfix);
        }
    }

    fn take_inner(&mut self) -> Vec<Postfix> {
        std::mem::take(&mut self.items)
    }
}

impl Infix {
    pub fn new() -> Infix {
        Infix {
            infix: vec![],
            part_builders: vec![],
            converted: false,
        }
    }

    fn var_query(&mut self) -> &mut Vec<VarQueryPart> {
        match self.part_builders.last_mut().unwrap() {
            Builder::VarQuery(query) => query,
            _ => unreachable!(),
        }
    }

    fn var_query_pop(&mut self) -> Vec<VarQueryPart> {
        match self.part_builders.pop().unwrap() {
            Builder::VarQuery(query) => query,
            _ => unreachable!(),
        }
    }

    fn arr_builder(&mut self) -> &mut ArrBuilder {
        match self.part_builders.last_mut().unwrap() {
            Builder::Arr(items) => items,
            _ => unreachable!(),
        }
    }

    fn arr_builder_pop(&mut self) -> ArrBuilder {
        match self.part_builders.pop().unwrap() {
            Builder::Arr(items) => items,
            _ => unreachable!(),
        }
    }

    fn add_part(&mut self, part: Part) {
        self.infix.push(part)
    }

    pub fn add(&mut self, expr_tok: ExprToken) {
        self.add_inner(expr_tok, 0);
    }

    // todo figure out if there is a cleaner way to handle complex recursive expressions
    fn add_inner(&mut self, expr_tok: ExprToken, level: usize) -> Result {
        // This handles the recursive part
        let returned = match self.part_builders.last_mut() {
            Some(Builder::Arr(builder)) => builder.add_to_buf(expr_tok, level + 1),
            Some(Builder::VarQuery(_)) => Result::NotHandled(expr_tok),
            Some(Builder::MethodCall(mc)) => mc
                .arg_buffer
                .as_mut()
                .unwrap()
                .add_inner(expr_tok, level + 1),
            None => Result::NotHandled(expr_tok),
        };

        // Attempt to add to inner level, return token if not handled.
        let expr_tok = match returned {
            Result::Handled => return Result::Handled,
            Result::NotHandled(expr_tok) => expr_tok,
            Result::HandleArr(arr) => {
                self.add_part(Part::ArrOperand(arr));
                return Result::Handled;
            }
        };

        // Attempt to handle token at this level, or return to upper level
        // unhandled, or partially handle, then return to upper level.
        match expr_tok {
            ExprToken::String(_)
            | ExprToken::Number(_)
            | ExprToken::True
            | ExprToken::False
            | ExprToken::Null => {
                self.infix.push(Part::Operand(expr_tok));
                Result::Handled
            }

            ExprToken::Operator(op) => {
                self.infix.push(Part::Operator(op));
                Result::Handled
            }

            ExprToken::Var(id) => {
                self.part_builders
                    .push(Builder::VarQuery(vec![VarQueryPart::Var(id)]));
                Result::Handled
            }
            ExprToken::FieldAccessorVar(id) => {
                self.var_query().push(VarQueryPart::Var(id));
                Result::Handled
            }
            ExprToken::FieldAccessorDot => Result::Handled,

            ExprToken::MethodArgOpen => {
                let query = self.var_query();
                match query.pop().unwrap() {
                    VarQueryPart::Var(id) => self
                        .part_builders
                        .push(Builder::MethodCall(MethodCall::new(id))),
                    VarQueryPart::MethodCall(_) => unreachable!(),
                }
                Result::Handled
            }
            ExprToken::MethodArgSeparator => match self.part_builders.last_mut() {
                Some(Builder::MethodCall(mc)) => {
                    mc.consume_buffer();
                    Result::Handled
                }
                _ => Result::NotHandled(expr_tok),
            },
            ExprToken::MethodArgClose => {
                if !matches!(self.part_builders.last(), Some(Builder::MethodCall(_))) {
                    return Result::NotHandled(expr_tok);
                }

                let mc_builder = self.part_builders.pop().unwrap();
                let mut var_query = self.var_query_pop();
                match mc_builder {
                    Builder::MethodCall(mc) => {
                        var_query.push(VarQueryPart::MethodCall(mc));
                        match self.part_builders.last_mut() {
                            None => {
                                self.infix.push(Part::VarQuery(var_query));
                                Result::Handled
                            }
                            Some(parent) => match parent {
                                Builder::Arr(builder) => {
                                    builder.add_part(Part::VarQuery(var_query));
                                    Result::Handled
                                }
                                Builder::VarQuery(_) => todo!(),
                                Builder::MethodCall(_) => todo!(),
                            },
                        }
                    }
                    _ => unreachable!(),
                }
            }

            ExprToken::ArrayOpen => {
                self.part_builders.push(Builder::Arr(ArrBuilder::new()));
                Result::Handled
            }
            ExprToken::ArrayItemSeparator => match self.part_builders.last_mut() {
                Some(Builder::Arr(builder)) => {
                    builder.consume_buf();
                    Result::Handled
                }
                _ => Result::NotHandled(expr_tok),
            },
            ExprToken::ArrayClose => {
                // Array could be in another array, a method arg, or no parent.
                if matches!(self.part_builders.last_mut(), Some(Builder::Arr(_))) {
                    match self.part_builders.pop() {
                        Some(Builder::Arr(mut builder)) => {
                            builder.consume_buf_conditional();
                            if level == 0 {
                                self.infix.push(Part::ArrOperand(builder.take_inner()));
                                Result::Handled
                            } else {
                                Result::HandleArr(builder.take_inner())
                            }
                        }
                        _ => unreachable!(),
                    }
                } else {
                    Result::NotHandled(expr_tok)
                }
            }

            ExprToken::UnresolvedDot => unimplemented!(),
            ExprToken::BracketAccessorOpen => unimplemented!(),
            ExprToken::BracketAccessorClose => unimplemented!(),
            ExprToken::FunctionArgsOpen => unimplemented!(),
            ExprToken::FunctionArgsClose => unimplemented!(),
        }
    }

    pub fn convert(&mut self) -> Postfix {
        // Process remaining items in buffer
        self.process_var_query_builder();

        assert!(self.part_builders.is_empty(), "Unhandled part builders.");
        assert!(!self.infix.is_empty(), "Infix list is empty.");

        if self.converted {
            panic!("already converted")
        }

        let mut postfix: Vec<Part> = vec![];
        let mut op_stack: Vec<Operator> = vec![];

        for part in std::mem::take(&mut self.infix) {
            match part {
                Part::Operand(_) => postfix.push(part),
                Part::VarQuery(_) => postfix.push(part),
                Part::ArrOperand(_) => postfix.push(part),
                Part::Operator(op) => {
                    match op {
                        // If the token is a left parenthesis, push it on the opstack.
                        Operator::ParenthesisOpen => op_stack.push(op),
                        // If the token is a right parenthesis, pop the opstack until
                        // the corresponding left parenthesis is removed. Append
                        // each operator to the end of the output list.
                        Operator::ParenthesisClose => {
                            let mut top_op = op_stack.pop().unwrap();
                            while !matches!(top_op, Operator::ParenthesisOpen)
                                && !op_stack.is_empty()
                            {
                                postfix.push(Part::Operator(top_op));
                                top_op = op_stack.pop().unwrap();
                            }
                        }
                        // If the token is an operator, *, /, +, or -, push it on the opstack. However,
                        // first remove any operators already on the opstack that have higher or
                        // equal precedence and append them to the output list.
                        Operator::Plus
                        | Operator::Minus
                        | Operator::Multiply
                        | Operator::Divide
                        | Operator::Modulus
                        | Operator::Power => {
                            while !op_stack.is_empty()
                                && let Some(next) = op_stack.last()
                                && next.precedence() >= op.precedence()
                            {
                                let popped = op_stack.pop().unwrap();
                                postfix.push(Part::Operator(popped));
                            }
                            op_stack.push(op);
                        }
                        op => unimplemented!("Operator {op} not implemented."),
                    }
                }
            }

            // Save for debugging
            // if i == 10 {
            //     println!("Current token: {token}");
            //     for item in &postfix {
            //         let symbol = match item {
            //             Part::Operand(item) => item.symbol(),
            //             Part::Operator(item) => item.symbol(),
            //         };
            //         print!("{} ", symbol);
            //     }
            //     println!();
            //     for item in &op_stack {
            //         print!("{} ", item.symbol());
            //     }
            //     std::process::exit(1);
            // }
        }

        // Append remaining operators to postfix output
        for operator in op_stack.into_iter().rev() {
            postfix.push(Part::Operator(operator));
        }

        Postfix::new(postfix)
    }

    pub(super) fn convert_conditional(&mut self) -> Option<Postfix> {
        if self.infix.is_empty() {
            return None;
        }
        Some(self.convert())
    }

    fn process_var_query_builder(&mut self) {
        match self.part_builders.pop() {
            Some(Builder::VarQuery(query)) => self.infix.push(Part::VarQuery(query)),
            Some(Builder::MethodCall(mut mc)) => {
                mc.consume_buffer();
                match self.part_builders.pop().unwrap() {
                    Builder::Arr(_) => unreachable!(),
                    Builder::VarQuery(mut query) => query.push(VarQueryPart::MethodCall(mc)),
                    Builder::MethodCall(_) => unreachable!(),
                }
            }
            None => {}
            // If any other type of builder is set and not handled, that is a bug.
            _ => unreachable!()
        }
    }
}
