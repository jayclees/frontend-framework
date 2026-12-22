use crate::tokenizer::token::{ExprToken, Operator};
use crate::tree_builder::postfix::{Part, Postfix, VarQueryPart};

#[derive(Debug, Clone)]
pub(crate) struct Infix {
    infix: Vec<Part>,
    // var_query_buffer: Vec<VarQueryPart>,
    // method_call: Option<MethodCall>,
    // arr_buffer: Vec<Infix>,
    // arr_item: Option<Box<Infix>>,
    part_builders: Vec<PartBuilder>,
    closed: bool,
    converted: bool,
}

#[derive(Debug, Clone)]
enum PartBuilder {
    Arr(Vec<Postfix>, Option<Infix>),
    MethodCall(MethodCall),
    VarQuery(Vec<VarQueryPart>),
}

impl Infix {
    pub fn new() -> Infix {
        Infix {
            infix: vec![],
            part_builders: vec![],
            closed: false,
            converted: false,
        }
    }

    pub fn add(&mut self, expr_tok: ExprToken) {
        match expr_tok {
            ExprToken::String(_)
            | ExprToken::Number(_)
            | ExprToken::True
            | ExprToken::False
            | ExprToken::Null => match self.part_builders.last_mut() {
                None => self.infix.push(Part::Operand(expr_tok)),
                Some(part_builder) => match part_builder {
                    PartBuilder::Arr(_, Some(item_buffer)) => {
                        item_buffer.add(expr_tok);
                    }
                    PartBuilder::MethodCall(method_call) => {
                        method_call.arg_buffer.as_mut().unwrap().add(expr_tok);
                    }
                    _ => {
                        dbg!(expr_tok, self.part_builders.last());
                        unreachable!()
                    }
                },
            },
            ExprToken::Operator(_) => match self.part_builders.last_mut() {
                None => self.infix.push(Part::Operator(expr_tok.unwrap_op())),
                Some(builder) => match builder {
                    PartBuilder::Arr(_, Some(buf)) => buf.add(expr_tok),
                    PartBuilder::MethodCall(method_call) => {
                        method_call.arg_buffer.as_mut().unwrap().add(expr_tok)
                    }
                    PartBuilder::VarQuery(_) => self.process_var_query_builder(),
                    _ => unreachable!(),
                },
            },
            ExprToken::Var(str) => self
                .part_builders
                .push(PartBuilder::VarQuery(vec![VarQueryPart::Var(str)])),
            ExprToken::FieldAccessorVar(str) => {
                match self.part_builders.last_mut() {
                    Some(PartBuilder::VarQuery(query)) => {
                        query.push(VarQueryPart::Var(str));
                    }
                    _ => unreachable!(),
                };
            }
            ExprToken::FieldAccessorDot => {
                if !matches!(self.part_builders.last(), Some(PartBuilder::VarQuery(_))) {
                    panic!("Invalid state.");
                }
            }
            ExprToken::UnresolvedDot => {}
            ExprToken::BracketAccessorOpen => {}
            ExprToken::BracketAccessorClose => {}
            ExprToken::FunctionArgsOpen => {}
            ExprToken::FunctionArgsClose => {}
            ExprToken::MethodArgOpen => {
                match self.part_builders.last_mut() {
                    Some(PartBuilder::VarQuery(items)) => {
                        // method call for prev operand
                        match items.pop().unwrap() {
                            VarQueryPart::Var(identifier) => {
                                self.part_builders.push(PartBuilder::MethodCall(MethodCall {
                                    identifier,
                                    args: vec![],
                                    arg_buffer: Some(Infix::new()),
                                }))
                            }
                            _ => unreachable!(),
                        }
                    }
                    _ => unreachable!(),
                }
            }
            ExprToken::MethodArgSeparator => {
                match self.part_builders.last_mut() {
                    Some(PartBuilder::MethodCall(method_call)) => method_call.args.push(
                        method_call
                            .arg_buffer
                            .replace(Infix::new())
                            .unwrap()
                            .convert(),
                    ),
                    _ => unreachable!(),
                };
            }
            ExprToken::MethodArgClose => {
                // Pop method builder, process, then pop into the preceding var query builder.
                match self.part_builders.pop() {
                    Some(PartBuilder::MethodCall(mut method_call)) => {
                        let postfix = method_call.arg_buffer.take().unwrap().convert_conditional();
                        if let Some(postfix) = postfix {
                            method_call.args.push(postfix);
                        }
                        match self.part_builders.last_mut() {
                            Some(PartBuilder::VarQuery(items)) => {
                                items.push(VarQueryPart::MethodCall(method_call));
                            }
                            _ => unreachable!(),
                        }
                    }
                    _ => unreachable!(),
                };
            }
            ExprToken::ArrayOpen => {
                self.part_builders
                    .push(PartBuilder::Arr(vec![], Some(Infix::new())));
            }
            ExprToken::ArrayItemSeparator => match self.part_builders.last_mut() {
                Some(PartBuilder::Arr(items, sub_item_buffer)) => {
                    items.push(sub_item_buffer.replace(Infix::new()).unwrap().convert());
                }
                _ => unreachable!(),
            },
            ExprToken::ArrayClose => match self.part_builders.pop() {
                Some(PartBuilder::Arr(mut items, item_buffer)) => {
                    items.push(item_buffer.unwrap().convert());
                    self.infix.push(Part::ArrOperand(items));
                }
                _ => unreachable!(),
            },
        }
    }

    // pub fn add(&mut self, expr_tok: ExprToken) -> Option<ExprToken> {
    //     if self.closed {
    //         return Some(expr_tok);
    //     }
    //
    //     // If there are inner array infix items, attempt to add to them. If it fails, add to self.
    //     let returned = if let Some(arr_item) = self.arr_item.as_mut() {
    //         arr_item.add(expr_tok)
    //     } else {
    //         Some(expr_tok)
    //     };
    //
    //     if let Some(expr_tok) = returned {
    //         if !matches!(
    //             expr_tok,
    //             ExprToken::Var(_)
    //                 | ExprToken::FieldAccessorVar(_)
    //                 | ExprToken::FieldAccessorDot
    //                 | ExprToken::MethodArgOpen
    //                 | ExprToken::MethodArgSeparator
    //                 | ExprToken::MethodArgClose
    //         ) {
    //             self.process_var_query_buffer();
    //         }
    //
    //         match expr_tok {
    //             ExprToken::String(_)
    //             | ExprToken::Number(_)
    //             | ExprToken::True
    //             | ExprToken::False
    //             | ExprToken::Null => {
    //                 self.infix.push(Part::Operand(expr_tok));
    //             }
    //             ExprToken::Operator(op) => {
    //                 self.infix.push(Part::Operator(op));
    //             }
    //             ExprToken::Var(_)
    //             | ExprToken::FieldAccessorVar(_)
    //             | ExprToken::FieldAccessorDot => {
    //                 if !matches!(expr_tok, ExprToken::FieldAccessorDot) {
    //                     self.var_query_buffer.push(VarQueryPart::Var(expr_tok));
    //                 }
    //             }
    //             ExprToken::UnresolvedDot => unreachable!(),
    //             ExprToken::BracketAccessorOpen => todo!(),
    //             ExprToken::BracketAccessorClose => todo!(),
    //             ExprToken::FunctionArgsOpen => todo!(),
    //             ExprToken::FunctionArgsClose => todo!(),
    //             ExprToken::ArrayOpen => {
    //                 self.arr_item = Some(Box::new(Infix::new()));
    //             }
    //             ExprToken::ArrayItemSeparator => {
    //                 if self.arr_item.is_none() {
    //                     return Some(expr_tok);
    //                 } else {
    //                     self.arr_buffer.push(*self.arr_item.take().unwrap());
    //                     self.arr_item = Some(Box::new(Infix::new()));
    //                 }
    //             }
    //             ExprToken::ArrayClose => {
    //                 if self.arr_item.is_none() {
    //                     return Some(expr_tok);
    //                 } else {
    //                     self.arr_buffer.push(*self.arr_item.take().unwrap());
    //                     self.infix
    //                         .push(Part::ArrOperand(std::mem::take(&mut self.arr_buffer)));
    //                     self.closed = true;
    //                 }
    //             }
    //             ExprToken::MethodArgOpen => {
    //                 let last = match self.var_query_buffer.pop() {
    //                     Some(VarQueryPart::Var(expr_tok)) => expr_tok,
    //                     _ => unreachable!(),
    //                 };
    //                 self.method_call = Some(MethodCall {
    //                     identifier: last.string_trimmed(),
    //                     args: vec![],
    //                 });
    //             }
    //             ExprToken::MethodArgSeparator => {}
    //             ExprToken::MethodArgClose => {
    //                 let method_call = match self.method_call.take() {
    //                     Some(method_call) => method_call,
    //                     None => unreachable!(),
    //                 };
    //                 self.var_query_buffer
    //                     .push(VarQueryPart::MethodCall(method_call));
    //             }
    //         };
    //     }
    //
    //     None
    // }

    fn convert_conditional(&mut self) -> Option<Postfix> {
        if self.infix.is_empty() {
            return None;
        }

        Some(self.convert())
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

    fn process_var_query_builder(&mut self) {
        if let Some(builder) = self.part_builders.pop()
            && let PartBuilder::VarQuery(query) = builder
        {
            self.infix.push(Part::VarQuery(query));
        }
    }

    // fn set_array_item_infix(&mut self) {
    //     self.arr_item = Some(Box::new(Infix::new()));
    // }
}

#[derive(Debug, Clone)]
pub(super) struct MethodCall {
    identifier: String,
    args: Vec<Postfix>,
    arg_buffer: Option<Infix>,
}

impl MethodCall {
    pub(super) fn identifier(&self) -> &String {
        &self.identifier
    }

    pub(super) fn args_display(&self) -> String {
        let str = String::new();
        for vec in &self.args {}
        str
    }
}
