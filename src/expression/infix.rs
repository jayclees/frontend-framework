use crate::expression::postfix::Postfix;
use crate::expression::{MethodCall, Part, VarQueryPart};
use crate::tokenizer::token::{ExprToken, Operator};

#[derive(Debug, Clone)]
pub(crate) struct Infix {
    infix: Vec<Part>,
    part_builders: Vec<Builder>,
    converted: bool,
}

impl Infix {
    pub fn new() -> Infix {
        Infix {
            infix: vec![],
            part_builders: vec![],
            converted: false,
        }
    }

    pub fn is_empty(&self) -> bool {
        self.infix.is_empty()
    }

    pub fn inner(&self) -> &Vec<Part> {
        &self.infix
    }

    fn var_query_builder(&mut self) -> &mut VarQueryBuilder {
        match self.part_builders.last_mut().unwrap() {
            Builder::VarQuery(builder) => builder,
            _ => unreachable!(),
        }
    }

    fn var_query_builder_pop(&mut self) -> VarQueryBuilder {
        match self.part_builders.pop().unwrap() {
            Builder::VarQuery(builder) => builder,
            _ => unreachable!(),
        }
    }

    fn add_part(&mut self, part: Part) {
        self.infix.push(part)
    }

    pub fn process(&mut self, expr_tok: ExprToken) {
        self.process_inner(expr_tok, 0);
    }

    fn process_inner(&mut self, expr_tok: ExprToken, level: usize) -> Result {
        // This handles the recursive part
        let returned = match self.part_builders.last_mut() {
            Some(Builder::Arr(builder)) => builder.add_to_buf(expr_tok, level + 1),
            Some(Builder::VarQuery(builder)) => {
                if builder.mc_set() {
                    builder.add_mc_buf(expr_tok, level + 1)
                } else {
                    Result::NotHandled(expr_tok)
                }
            }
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
                let mut builder = VarQueryBuilder::new();
                builder.add_query_part(VarQueryPart::Var(id));
                self.part_builders.push(Builder::VarQuery(builder));
                Result::Handled
            }
            ExprToken::FieldAccessorVar(id) => {
                self.var_query_builder()
                    .add_query_part(VarQueryPart::Var(id));
                Result::Handled
            }
            ExprToken::FieldAccessorDot => Result::Handled,

            ExprToken::MethodArgOpen => {
                self.var_query_builder().create_mc();
                Result::Handled
            }
            ExprToken::MethodArgSeparator => match self.part_builders.last_mut() {
                Some(Builder::VarQuery(builder)) => {
                    builder.consume_mc_buf(true);
                    Result::Handled
                }
                _ => Result::NotHandled(expr_tok),
            },
            ExprToken::MethodArgClose => {
                if !matches!(self.part_builders.last(), Some(Builder::VarQuery(_))) {
                    return Result::NotHandled(expr_tok);
                }
                let mut builder = self.var_query_builder_pop();

                self.infix.push(Part::VarQuery(builder.consume()));
                Result::Handled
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

    pub fn into_postfix(&mut self) -> Postfix {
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
        Some(self.into_postfix())
    }

    fn process_var_query_builder(&mut self) {
        match self.part_builders.pop() {
            Some(Builder::VarQuery(mut builder)) => {
                self.infix.push(Part::VarQuery(builder.consume()))
            }
            None => {}
            // If any other type of builder is set and not handled, that is a bug.
            _ => unreachable!(),
        }
    }
}

#[derive(Debug, Clone)]
enum Builder {
    Arr(ArrBuilder),
    VarQuery(VarQueryBuilder),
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

    fn add_to_buf(&mut self, expr_tok: ExprToken, level: usize) -> Result {
        self.buf
            .as_mut()
            .unwrap()
            .process_inner(expr_tok, level + 1)
    }

    fn consume_buf(&mut self) {
        self.items
            .push(self.buf.replace(Infix::new()).unwrap().into_postfix());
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

#[derive(Debug, Clone)]
struct VarQueryBuilder {
    query: Vec<VarQueryPart>,
    method_call: Option<MethodCall>,
    method_call_buf: Option<Infix>,
}

impl VarQueryBuilder {
    fn new() -> Self {
        Self {
            query: vec![],
            method_call: None,
            method_call_buf: None,
        }
    }

    fn add_query_part(&mut self, part: VarQueryPart) {
        self.query.push(part);
    }

    fn mc_set(&self) -> bool {
        self.method_call.is_some()
    }

    fn create_mc(&mut self) {
        match self.query.pop().unwrap() {
            VarQueryPart::Var(id) => {
                self.method_call = Some(MethodCall::new(id));
                self.method_call_buf = Some(Infix::new());
            }
            _ => unreachable!(),
        }
    }

    fn add_mc_buf(&mut self, expr_tok: ExprToken, level: usize) -> Result {
        self.method_call_buf
            .as_mut()
            .unwrap()
            .process_inner(expr_tok, level + 1)
    }

    fn consume_mc_buf(&mut self, replace: bool) {
        let postfix = self.method_call_buf.take().unwrap().convert_conditional();
        if replace {
            self.method_call_buf = Some(Infix::new());
        }

        if let Some(postfix) = postfix {
            self.method_call.as_mut().unwrap().args.push(postfix);
        }
    }

    fn consume_mc(&mut self) {
        self.consume_mc_buf(false);
        self.query
            .push(VarQueryPart::MethodCall(self.method_call.take().unwrap()))
    }

    fn consume(&mut self) -> Vec<VarQueryPart> {
        if self.method_call.is_some() {
            self.consume_mc();
        }

        std::mem::take(&mut self.query)
    }
}
