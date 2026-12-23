use crate::expression::postfix::Postfix;
use crate::expression::{MethodCall, Part, VarQueryPart};
use crate::tokenizer::token::{ExprToken, Operator};

#[derive(Debug, Clone)]
pub(crate) struct Infix {
    infix: Vec<Part>,
    part_builders: Vec<PartBuilder>,
    converted: bool,
}

#[derive(Debug, Clone)]
enum PartBuilder {
    Arr(Vec<Postfix>),
    ArrItem(Infix),
    VarQuery(Vec<VarQueryPart>),
    MethodCall(MethodCall),
}

impl Infix {
    pub fn new() -> Infix {
        Infix {
            infix: vec![],
            part_builders: vec![],
            converted: false,
        }
    }

    fn process_expr_tok(&mut self, expr_tok: ExprToken) {
        match self.part_builders.last_mut() {
            None => self.infix.push(Part::Operand(expr_tok)),
            Some(builder) => match builder {
                PartBuilder::Arr(_) => unreachable!(),
                PartBuilder::ArrItem(infix) => infix.add(expr_tok),
                PartBuilder::VarQuery(query) => match expr_tok {
                    ExprToken::Var(str) | ExprToken::FieldAccessorVar(str) => {
                        query.push(VarQueryPart::Var(str))
                    }
                    _ => unreachable!(),
                },
                PartBuilder::MethodCall(mc) => mc.arg_buffer.as_mut().unwrap().add(expr_tok),
            },
        }
    }

    fn create_var_query_buffer(&mut self, id: String) {
        self.part_builders
            .push(PartBuilder::VarQuery(vec![VarQueryPart::Var(id)]));
    }

    fn append_to_var_query(&mut self, id: String) {
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::VarQuery(query) => query.push(VarQueryPart::Var(id)),
            _ => unreachable!(),
        }
    }

    fn create_method_call_builder(&mut self) {
        let id = match self.part_builders.last_mut().unwrap() {
            PartBuilder::VarQuery(query) => match query.pop().unwrap() {
                VarQueryPart::Var(str) => str,
                _ => unreachable!(),
            },
            _ => unreachable!(),
        };
        self.part_builders
            .push(PartBuilder::MethodCall(MethodCall::new(id)))
    }

    fn consume_method_call_arg_buffer(&mut self) {
        match self.part_builders.last_mut() {
            Some(PartBuilder::MethodCall(method_call)) => method_call.consume_buffer(),
            _ => unreachable!(),
        }
    }

    fn consume_method_call_into_var_query(&mut self) {
        let mut method_call = match self.part_builders.pop().unwrap() {
            PartBuilder::MethodCall(method_call) => method_call,
            _ => unreachable!(),
        };
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::VarQuery(query) => {
                method_call.consume_buffer();
                query.push(VarQueryPart::MethodCall(method_call))
            }
            _ => unreachable!(),
        }
    }

    fn create_array_builder(&mut self) {
        self.part_builders.push(PartBuilder::Arr(vec![]));
        self.part_builders.push(PartBuilder::ArrItem(Infix::new()));
    }

    fn consume_array_item_buffer(&mut self) {
        let mut item_buffer = match self.part_builders.pop().unwrap() {
            PartBuilder::ArrItem(infix) => infix,
            _ => unreachable!(),
        };
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::Arr(items) => items.push(item_buffer.convert()),
            _ => unreachable!(),
        }

        // while let Some(builder) = self.part_builders.pop() {
        //     match builder {
        //         PartBuilder::Arr(mut items, mut item_buffer) => {
        //             if let Some(postfix) = item_buffer.unwrap().convert_conditional() {
        //                 items.push(postfix);
        //             }
        //             match self.part_builders.last_mut() {
        //                 None => self.infix.push(Part::ArrOperand(items)),
        //                 Some(_) => {
        //                     // self.consume_array_item_buffer();
        //                 }
        //             }
        //         }
        //         PartBuilder::VarQuery(mut query, method_call) => {
        //             if let Some(mut method_call) = method_call {
        //                 method_call.consume_buffer();
        //                 query.push(VarQueryPart::MethodCall(method_call));
        //             }
        //             match self.part_builders.last_mut() {
        //                 None => self.infix.push(Part::VarQuery(query)),
        //                 Some(_) => {
        //                     // self.consume_array_item_buffer();
        //                 }
        //             }
        //         }
        //     }
        // }

        // match self.part_builders.last_mut() {
        //     Some(PartBuilder::Arr(items, item_buffer)) => {
        //         items.push(item_buffer.replace(Infix::new()).unwrap().convert())
        //     }
        //     what => {
        //         dbg!(what);
        //         unreachable!()
        //     },
        // }
    }

    fn consume_array_builder(&mut self) {
        let items = match self.part_builders.pop().unwrap() {
            PartBuilder::Arr(items) => items,
            _ => unreachable!(),
        };
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::Arr(_) => unreachable!(),
            PartBuilder::ArrItem(infix) => infix.add_part(Part::ArrOperand(items)),
            PartBuilder::VarQuery(_) => unreachable!(),
            PartBuilder::MethodCall(_) => unreachable!(),
        }
    }

    fn add_part(&mut self, part: Part) {
        self.infix.push(part)
    }

    pub fn add(&mut self, expr_tok: ExprToken) {
        if matches!(self.part_builders.last(), Some(PartBuilder::VarQuery(_)))
            && !matches!(
                expr_tok,
                ExprToken::Var(_)
                    | ExprToken::FieldAccessorVar(_)
                    | ExprToken::FieldAccessorDot
                    | ExprToken::MethodArgOpen
                    | ExprToken::MethodArgSeparator
                    | ExprToken::MethodArgClose
            )
        {
            match self.part_builders.pop().unwrap() {
                PartBuilder::Arr(_) => {}
                PartBuilder::ArrItem(_) => {}
                PartBuilder::VarQuery(query) => self.infix.push(Part::VarQuery(query)),
                PartBuilder::MethodCall(_) => {}
            }
        };

        match expr_tok {
            ExprToken::String(_)
            | ExprToken::Number(_)
            | ExprToken::True
            | ExprToken::False
            | ExprToken::Null
            | ExprToken::Operator(_) => self.process_expr_tok(expr_tok),

            ExprToken::Var(id) => {
                self.create_var_query_buffer(id);
            }
            ExprToken::FieldAccessorVar(id) => {
                self.append_to_var_query(id);
            }
            ExprToken::FieldAccessorDot => {}
            ExprToken::MethodArgOpen => {
                self.create_method_call_builder();
            }
            ExprToken::MethodArgSeparator => {
                self.consume_method_call_arg_buffer();
            }
            ExprToken::MethodArgClose => {
                self.consume_method_call_into_var_query();
            }

            ExprToken::UnresolvedDot => unimplemented!(),
            ExprToken::BracketAccessorOpen => unimplemented!(),
            ExprToken::BracketAccessorClose => unimplemented!(),
            ExprToken::FunctionArgsOpen => unimplemented!(),
            ExprToken::FunctionArgsClose => unimplemented!(),
            ExprToken::ArrayOpen => {
                self.create_array_builder();
            }
            ExprToken::ArrayItemSeparator => {
                // todo recursively consume builders until closing array
                self.consume_array_item_buffer();
            }
            ExprToken::ArrayClose => {
                self.consume_array_builder();
            }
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
            Some(PartBuilder::MethodCall(mut mc)) => {
                mc.consume_buffer();
                match self.part_builders.pop().unwrap() {
                    PartBuilder::Arr(_) => {}
                    PartBuilder::ArrItem(_) => {}
                    PartBuilder::VarQuery(mut query) => query.push(VarQueryPart::MethodCall(mc)),
                    PartBuilder::MethodCall(_) => {}
                }
            }
            None => {}
            // If any other type of builder is set and not handled, that is a bug.
            _ => unreachable!(),
        }
        // if let Some(builder) = self.part_builders.pop()
        //     && let PartBuilder::VarQuery(mut query) = builder
        // {
        //     query.push(VarQueryPart::MethodCall(method_call.take().unwrap()));
        //     self.infix.push(Part::VarQuery(query));
        // }
    }
}
