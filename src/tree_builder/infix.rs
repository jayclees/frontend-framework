use crate::tokenizer::token::{ExprToken, Operator};
use crate::tree_builder::postfix::{Part, Postfix};

#[derive(Debug, Clone)]
pub(crate) struct Infix {
    infix: Vec<ExprToken>,
    converted: bool,
}

impl Infix {
    pub fn new() -> Infix {
        Infix {
            infix: vec![],
            converted: false,
        }
    }

    pub fn add(&mut self, token: ExprToken) {
        self.infix.push(token)
    }

    pub fn convert(&mut self) -> Postfix {
        assert!(!self.infix.is_empty(), "Infix list is empty.");

        if self.converted {
            panic!("already converted")
        }

        let mut postfix: Vec<Part> = vec![];
        let mut op_stack: Vec<Operator> = vec![];

        for token in std::mem::take(&mut self.infix) {
            match token {
                // If the token is an operand, append it to the end of the output list.
                ExprToken::Number(_) | ExprToken::String(_) => postfix.push(Part::Operand(token)),
                ExprToken::Var(_) | ExprToken::VarAccessorVar(_) => {
                    let last = postfix.last_mut();
                    if let Some(Part::VarOperand(_)) = last {
                        last.unwrap().append_var_part(token);
                    } else {
                        postfix.push(Part::VarOperand(vec![token]))
                    }
                }
                ExprToken::VarAccessorDot => {
                    let last = postfix.last_mut();
                    if let Some(Part::VarOperand(_)) = last {
                        last.unwrap().append_var_part(token);
                    } else {
                        dbg!(&postfix);
                        panic!("Prop accessor dot has no left hand var.")
                    }
                }
                ExprToken::True | ExprToken::False => postfix.push(Part::Operand(token)),
                ExprToken::Operator(op) => {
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
                tok => unimplemented!("Token {tok} not implemented."),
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
}
