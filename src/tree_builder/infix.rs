use std::ops::Deref;
use crate::tokenizer::token::{ExprToken, Operator};
use crate::tree_builder::postfix::{Part, Postfix};

#[derive(Debug, Clone)]
pub(crate) struct Infix {
    infix: Vec<Part>,
    var_query_buffer: Vec<ExprToken>,
    arr_buffer: Vec<Infix>,
    arr_item: Option<Box<Infix>>,
    closed: bool,
    converted: bool,
    level: usize,
}

impl Infix {
    pub fn new() -> Infix {
        Infix {
            infix: vec![],
            var_query_buffer: vec![],
            arr_buffer: vec![],
            arr_item: None,
            closed: false,
            converted: false,
            level: 0,
        }
    }

    fn level_up(&mut self) {
        self.level += 1;
    }

    pub fn add(&mut self, expr_tok: ExprToken) -> Option<ExprToken> {
        if self.closed {
            return Some(expr_tok);
        }

        // If there are inner array infix items, attempt to add to them. If it fails, add to self.
        let returned = if let Some(arr_item) = self.arr_item.as_mut() {
            arr_item.add(expr_tok)
        } else {
            Some(expr_tok)
        };

        if let Some(expr_tok) = returned {
            if !matches!(
                expr_tok,
                ExprToken::Var(_) | ExprToken::VarAccessorVar(_) | ExprToken::VarAccessorDot
            ) {
                self.process_var_query_buffer();
            }

            return match expr_tok {
                ExprToken::String(_)
                | ExprToken::Number(_)
                | ExprToken::True
                | ExprToken::False
                | ExprToken::Null => {
                    println!(">added {expr_tok} to level {}: {:?}", self.level, self);
                    self.infix.push(Part::Operand(expr_tok));
                    // problem is on comma, you should drop back down a level and create a new infix
                    None
                },
                ExprToken::Operator(op) => {
                    self.infix.push(Part::Operator(op));
                    None
                }
                ExprToken::Var(_)
                | ExprToken::VarAccessorVar(_)
                | ExprToken::VarAccessorDot => {
                    self.var_query_buffer.push(expr_tok);
                    None
                }
                ExprToken::UnresolvedDot => unreachable!(),
                ExprToken::BracketAccessorOpen => todo!(),
                ExprToken::BracketAccessorClose => todo!(),
                ExprToken::FunctionArgsOpen => todo!(),
                ExprToken::FunctionArgsClose => todo!(),
                ExprToken::ArrayOpen => {
                    println!(">created new inner array item infix");
                    let mut infix = Infix::new();
                    infix.level_up();
                    self.arr_item = Some(Box::new(infix));
                    None
                },
                ExprToken::ArrayItemSeparator => {
                    if self.arr_item.is_none() {
                        Some(expr_tok)
                    } else {
                        self.arr_buffer.push(*self.arr_item.take().unwrap());
                        self.arr_item = Some(Box::new(Infix::new()));
                        None
                    }
                }
                ExprToken::ArrayClose => {
                    if self.arr_item.is_none() {
                        Some(expr_tok)
                    } else {
                        self.arr_buffer.push(*self.arr_item.take().unwrap());
                        self.infix
                            .push(Part::ArrOperand(std::mem::take(&mut self.arr_buffer)));
                        self.closed = true;
                        None
                    }
                }
            }
        }

        None
    }

    pub fn convert(&mut self) -> Postfix {
        // process remaining items in buffer
        self.process_var_query_buffer();

        assert!(!self.infix.is_empty(), "Infix list is empty.");

        if self.converted {
            panic!("already converted")
        }

        let mut postfix: Vec<Part> = vec![];
        let mut op_stack: Vec<Operator> = vec![];

        for part in std::mem::take(&mut self.infix) {
            match part {
                Part::Operand(_) => postfix.push(part),
                Part::VarOperand(inner) => postfix.push(Part::VarOperand(inner)),
                Part::ArrOperand(inner) => {
                    // todo convert inner as well
                    let mut converted = vec![];

                    for mut infix in inner {
                        converted.push(infix.convert())
                    }

                    postfix.push(Part::ArrOperandConverted(converted))
                }
                Part::ArrOperandConverted(_) => unreachable!(),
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
            // match part {
            //     // If the token is an operand, append it to the end of the output list.
            //     ExprToken::Number(_) | ExprToken::String(_) => postfix.push(Part::Operand(part)),
            //     ExprToken::Var(_) | ExprToken::VarAccessorVar(_) => {
            //         let last = postfix.last_mut();
            //         if let Some(Part::VarOperand(_)) = last {
            //             last.unwrap().append_var_part(part);
            //         } else {
            //             postfix.push(Part::VarOperand(vec![part]))
            //         }
            //     }
            //     ExprToken::VarAccessorDot => {
            //         let last = postfix.last_mut();
            //         if let Some(Part::VarOperand(_)) = last {
            //             last.unwrap().append_var_part(part);
            //         } else {
            //             dbg!(&postfix);
            //             panic!("Prop accessor dot has no left hand var.")
            //         }
            //     }
            //     ExprToken::True | ExprToken::False => postfix.push(Part::Operand(part)),
            //     ExprToken::Operator(op) => {
            //         match op {
            //             // If the token is a left parenthesis, push it on the opstack.
            //             Operator::ParenthesisOpen => op_stack.push(op),
            //             // If the token is a right parenthesis, pop the opstack until
            //             // the corresponding left parenthesis is removed. Append
            //             // each operator to the end of the output list.
            //             Operator::ParenthesisClose => {
            //                 let mut top_op = op_stack.pop().unwrap();
            //                 while !matches!(top_op, Operator::ParenthesisOpen)
            //                     && !op_stack.is_empty()
            //                 {
            //                     postfix.push(Part::Operator(top_op));
            //                     top_op = op_stack.pop().unwrap();
            //                 }
            //             }
            //             // If the token is an operator, *, /, +, or -, push it on the opstack. However,
            //             // first remove any operators already on the opstack that have higher or
            //             // equal precedence and append them to the output list.
            //             Operator::Plus
            //             | Operator::Minus
            //             | Operator::Multiply
            //             | Operator::Divide
            //             | Operator::Modulus
            //             | Operator::Power => {
            //                 while !op_stack.is_empty()
            //                     && let Some(next) = op_stack.last()
            //                     && next.precedence() >= op.precedence()
            //                 {
            //                     let popped = op_stack.pop().unwrap();
            //                     postfix.push(Part::Operator(popped));
            //                 }
            //                 op_stack.push(op);
            //             }
            //             op => unimplemented!("Operator {op} not implemented."),
            //         }
            //     }
            //     tok => unimplemented!("Token {tok} not implemented."),
            // }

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

    fn process_var_query_buffer(&mut self) {
        if !self.var_query_buffer.is_empty() {
            self.infix
                .push(Part::VarOperand(std::mem::take(&mut self.var_query_buffer)));
        }
    }

    fn set_array_item_infix(&mut self) {
        self.arr_item = Some(Box::new(Infix::new()));
    }
}
