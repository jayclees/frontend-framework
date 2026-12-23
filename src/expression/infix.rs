use std::fmt::Formatter;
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
    ArrItem(Option<Infix>),
    VarQuery(Vec<VarQueryPart>),
    MethodCall(MethodCall),
}

#[derive(Debug)]
pub(crate) enum AddResult {
    Handled,
    NotHandled(ExprToken),
    HandleArrItemBuf(Postfix),
    HandleArr(Vec<Postfix>),
}

// impl std::fmt::Debug for PartBuilder {
//     fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
//         match self {
//             PartBuilder::Arr(items) => write!(f, "PartBuilder::Arr({})", items.len()),
//             PartBuilder::ArrItem(_) => write!(f, "PartBuilder::ArrItem()"),
//             PartBuilder::VarQuery(q) => write!(f, "PartBuilder::VarQuery({})", q.len()),
//             PartBuilder::MethodCall(mc) => write!(f, "PartBuilder::MethodCall({})", mc.args.len()),
//         }
//     }
// }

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
            PartBuilder::VarQuery(query) => query,
            _ => unreachable!(),
        }
    }

    fn var_query_pop(&mut self) -> Vec<VarQueryPart> {
        match self.part_builders.pop().unwrap() {
            PartBuilder::VarQuery(query) => query,
            _ => unreachable!(),
        }
    }

    fn arr_item_buf_replace(&mut self) -> Infix {
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::ArrItem(option) => option.replace(Infix::new()).unwrap(),
            _ => unreachable!(),
        }
    }

    fn arr_item_buf_pop(&mut self) -> Infix {
        match self.part_builders.pop().unwrap() {
            PartBuilder::ArrItem(mut option) => option.take().unwrap(),
            _ => unreachable!(),
        }
    }

    fn arr_builder(&mut self) -> &mut Vec<Postfix> {
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::Arr(items) => items,
            _ => unreachable!()
        }
    }

    fn arr_builder_pop(&mut self) -> Vec<Postfix> {
        match self.part_builders.pop().unwrap() {
            PartBuilder::Arr(items) => items,
            _ => unreachable!()
        }
    }

    fn method_call(&mut self) -> &mut MethodCall {
        match self.part_builders.last_mut().unwrap() {
            PartBuilder::MethodCall(mc) => mc,
            _ => unreachable!(),
        }
    }

    fn add_part(&mut self, part: Part) {
        self.infix.push(part)
    }

    pub fn add(&mut self, expr_tok: ExprToken, level: usize) -> AddResult {
        // if level == 0 {
        //     dbg!(&self.part_builders);
        // }
        if level > 100 {
            panic!("too many runs.")
        }
        // This handles the recursive part
        let returned = match self.part_builders.last_mut() {
            Some(PartBuilder::Arr(_)) => AddResult::NotHandled(expr_tok),
            Some(PartBuilder::ArrItem(arr_item_buf)) => {
                arr_item_buf.as_mut().unwrap().add(expr_tok, level + 1)
            },
            Some(PartBuilder::VarQuery(_)) => AddResult::NotHandled(expr_tok),
            Some(PartBuilder::MethodCall(mc)) => {
                mc.arg_buffer.as_mut().unwrap().add(expr_tok, level + 1)
            },
            None => AddResult::NotHandled(expr_tok),
        };

        let expr_tok = match returned {
            AddResult::Handled => return AddResult::Handled,
            AddResult::NotHandled(expr_tok) => expr_tok,
            AddResult::HandleArrItemBuf(postfix) => {
                match self.part_builders.last_mut() {
                    Some(builder) => match builder {
                        PartBuilder::Arr(arr) => {
                            arr.push(postfix);
                            return AddResult::Handled
                        }
                        PartBuilder::ArrItem(_) => {
                            dbg!(builder);
                            panic!("whoops")
                        },
                        PartBuilder::VarQuery(_) => {
                            dbg!(builder);
                            panic!("whoops")
                        }
                        PartBuilder::MethodCall(_) => {
                            dbg!(builder);
                            panic!("whoops")
                        }
                    },
                    None => return AddResult::HandleArrItemBuf(postfix),
                }
            }
            AddResult::HandleArr(vec) => {
                match self.part_builders.last_mut().unwrap() {
                    PartBuilder::Arr(_) => unreachable!(),
                    PartBuilder::ArrItem(item_buf) => {
                        item_buf.as_mut().unwrap().add_part(Part::ArrOperand(vec));
                        return AddResult::Handled;
                    },
                    PartBuilder::VarQuery(_) => unreachable!(),
                    PartBuilder::MethodCall(mc) => {
                        mc.arg_buffer.as_mut().unwrap().add_part(Part::ArrOperand(vec));
                        return AddResult::Handled;
                    }
                }
            }
        };

        match expr_tok {
            ExprToken::String(_)
            | ExprToken::Number(_)
            | ExprToken::True
            | ExprToken::False
            | ExprToken::Null => {
                self.infix.push(Part::Operand(expr_tok));
                AddResult::Handled
            }

            ExprToken::Operator(op) => {
                self.infix.push(Part::Operator(op));
                AddResult::Handled
            }

            ExprToken::Var(id) => {
                self.part_builders
                    .push(PartBuilder::VarQuery(vec![VarQueryPart::Var(id)]));
                AddResult::Handled
            }
            ExprToken::FieldAccessorVar(id) => {
                self.var_query().push(VarQueryPart::Var(id));
                AddResult::Handled
            }
            ExprToken::FieldAccessorDot => AddResult::Handled,

            ExprToken::MethodArgOpen => {
                let query = self.var_query();
                match query.pop().unwrap() {
                    VarQueryPart::Var(id) => self
                        .part_builders
                        .push(PartBuilder::MethodCall(MethodCall::new(id))),
                    VarQueryPart::MethodCall(_) => unreachable!(),
                }
                AddResult::Handled
            }
            ExprToken::MethodArgSeparator => {
                match self.part_builders.last_mut() {
                    Some(PartBuilder::MethodCall(mc)) => {
                        mc.consume_buffer();
                        AddResult::Handled
                    }
                    _ => AddResult::NotHandled(expr_tok)
                }
            }
            ExprToken::MethodArgClose => {
                if !matches!(self.part_builders.last(), Some(PartBuilder::MethodCall(_))) {
                    return AddResult::NotHandled(expr_tok)
                }

                let mc_builder = self.part_builders.pop().unwrap();
                let mut var_query = self.var_query_pop();
                match mc_builder {
                    PartBuilder::MethodCall(mc) => {
                        var_query.push(VarQueryPart::MethodCall(mc));
                        match self.part_builders.last_mut() {
                            None => {
                                self.infix.push(Part::VarQuery(var_query));
                                AddResult::Handled
                            },
                            Some(parent) => match parent {
                                PartBuilder::Arr(_) => todo!(),
                                PartBuilder::ArrItem(item_buf) => {
                                    item_buf.as_mut().unwrap().add_part(Part::VarQuery(var_query));
                                    AddResult::Handled
                                },
                                PartBuilder::VarQuery(_) => todo!(),
                                PartBuilder::MethodCall(_) => todo!(),
                            }
                        }
                    },
                    _ => unreachable!(),
                }
            }

            ExprToken::ArrayOpen => {
                self.part_builders.push(PartBuilder::Arr(vec![]));
                self.part_builders.push(PartBuilder::ArrItem(Some(Infix::new())));
                AddResult::Handled
            }
            ExprToken::ArrayItemSeparator => {
                if matches!(self.part_builders.last_mut(), Some(PartBuilder::ArrItem(_))) {
                    match self.part_builders.pop() {
                        Some(PartBuilder::ArrItem(mut item_buf)) => {
                            let postfix = item_buf.take().unwrap().convert();
                            self.arr_builder().push(postfix);
                            self.part_builders.push(PartBuilder::ArrItem(Some(Infix::new())));
                            AddResult::Handled
                        }
                        _ => AddResult::NotHandled(expr_tok)
                    }
                } else {
                    AddResult::NotHandled(expr_tok)
                }
            }
            ExprToken::ArrayClose => {
                if matches!(self.part_builders.last_mut(), Some(PartBuilder::ArrItem(_))) {
                    match self.part_builders.pop() {
                        Some(PartBuilder::ArrItem(mut item_buf)) => {
                            let mut arr = self.arr_builder_pop();
                            if let Some(postfix) = item_buf.take().unwrap().convert_conditional() {
                                arr.push(postfix);
                            }
                            if level == 0 {
                                self.infix.push(Part::ArrOperand(arr));
                                AddResult::Handled
                            } else {
                                AddResult::HandleArr(arr)
                            }
                        }
                        _ => AddResult::NotHandled(expr_tok)
                    }
                } else {
                    AddResult::NotHandled(expr_tok)
                }
            }

            ExprToken::UnresolvedDot => unimplemented!(),
            ExprToken::BracketAccessorOpen => unimplemented!(),
            ExprToken::BracketAccessorClose => unimplemented!(),
            ExprToken::FunctionArgsOpen => unimplemented!(),
            ExprToken::FunctionArgsClose => unimplemented!(),
        }
    }

    fn last_arr_operand(&mut self) -> &mut Vec<Postfix> {
        match self.infix.last_mut().unwrap() {
            Part::ArrOperand(items) => items,
            _ => unreachable!(),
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
            Some(PartBuilder::VarQuery(query)) => {
                self.infix.push(Part::VarQuery(query))
            }
            Some(PartBuilder::MethodCall(mut mc)) => {
                mc.consume_buffer();
                match self.part_builders.pop().unwrap() {
                    PartBuilder::Arr(_) => unreachable!(),
                    PartBuilder::ArrItem(_) => unreachable!(),
                    PartBuilder::VarQuery(mut query) => query.push(VarQueryPart::MethodCall(mc)),
                    PartBuilder::MethodCall(_) => unreachable!(),
                }
            }
            None => {}
            // If any other type of builder is set and not handled, that is a bug.
            t => {
                dbg!(t);
                unreachable!()
            },
        }
        // if let Some(builder) = self.part_builders.pop()
        //     && let PartBuilder::VarQuery(mut query) = builder
        // {
        //     query.push(VarQueryPart::MethodCall(method_call.take().unwrap()));
        //     self.infix.push(Part::VarQuery(query));
        // }
    }
}
