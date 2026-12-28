use crate::error::ErrorType;
use crate::expression::{Part, Carrier, VarQueryPart};
use crate::helper::value_as_string;
use crate::tokenizer::token::{ExprToken, Operator};
use serde_json::{Number, Value};
use std::fmt::Formatter;

/// Read:
/// - https://runestone.academy/ns/books/published/pythonds/BasicDS/InfixPrefixandPostfixExpressions.html
/// - https://www.geeksforgeeks.org/dsa/convert-infix-expression-to-postfix-expression/
#[derive(Clone)]
pub struct Postfix {
    postfix: Vec<Part>,
}

impl Postfix {
    pub(crate) fn new(postfix: Vec<Part>) -> Postfix {
        Postfix { postfix }
    }

    pub fn evaluate<'state>(
        &self,
        states: &Vec<&'state Carrier>,
    ) -> Result<Carrier<'state>, ErrorType> {
        // Save for debugging
        // for part in &self.postfix {
        //     match part {
        //         Part::Operand(tok) => print!("{} ", tok.symbol()),
        //         Part::Operator(tok) => print!("{} ", tok.symbol()),
        //     }
        // }
        // println!();

        let no_operations = self
            .postfix
            .iter()
            .filter(|p| matches!(p, Part::Operator(_)))
            .collect::<Vec<&Part>>()
            .is_empty();
        if no_operations && let Some(Part::VarQuery(query)) = self.postfix.first() {
            return resolve_var_value(query, states);
        }

        let mut buffer: Vec<Value> = vec![];

        for part in &self.postfix {
            match part {
                Part::Operand(ExprToken::String(str)) => {
                    // Push operand onto operation stack
                    let mut str = str.clone();
                    str.remove(0);
                    str.pop();
                    buffer.push(Value::String(str));
                }
                Part::Operand(ExprToken::Number(num_str)) => {
                    // Push operand onto operation stack
                    buffer.push(Value::Number(if num_str.contains('.') {
                        Number::from_f64(num_str.parse().unwrap()).unwrap()
                    } else {
                        Number::from_i128(num_str.parse().unwrap()).unwrap()
                    }));
                }
                Part::Operand(ExprToken::True) => buffer.push(Value::Bool(true)),
                Part::Operand(ExprToken::False) => buffer.push(Value::Bool(false)),
                Part::Operator(operator) => {
                    // todo handle unary operators
                    // Pop last 2 operands from operation_stack and perform operation on them.
                    let right = buffer.pop().expect("Operand buffer is empty.");
                    let left = buffer.pop().expect("Only one operand left in buffer.");

                    match operator {
                        Operator::Plus => {
                            // todo should we separate Operator::Plus into Operator::Concat?
                            // todo potentially to have different operator precedence levels.
                            if should_concat(&left, &right) {
                                buffer.push(Value::String(format!(
                                    "{}{}",
                                    value_as_string(&left),
                                    value_as_string(&right)
                                )));
                            } else {
                                buffer.push(add(left, right))
                            }
                        }
                        Operator::Minus => buffer.push(subtract(left, right)),
                        Operator::Multiply => buffer.push(multiply(left, right)),
                        Operator::Divide => buffer.push(divide(left, right)),
                        Operator::Power => buffer.push(power(left, right)),
                        Operator::Modulus => buffer.push(modulus(left, right)),
                        operator => unimplemented!("Operator ({operator}) not implemented."),
                    }
                }
                Part::VarQuery(query) => {
                    buffer.push(match resolve_var_value(query, states)? {
                        Carrier::Reference(val) => val.to_owned(),
                        Carrier::Owned(val) => val,
                    });
                }
                Part::ArrOperand(arr) => {
                    let mut evaluated: Vec<Value> = vec![];

                    for postfix in arr {
                        evaluated.push(match postfix.evaluate(states)? {
                            Carrier::Reference(val) => val.to_owned(),
                            Carrier::Owned(val) => val,
                        })
                    }
                    buffer.push(Value::Array(evaluated))
                }
                operand => {
                    dbg!(&operand);
                    panic!("Operand not implemented.")
                }
            }
        }

        // todo return null?
        if buffer.len() != 1 {
            dbg!(buffer);
            panic!("Buf should have length of one at this point.")
        }

        Ok(Carrier::Owned(buffer.remove(0)))
    }
}

impl std::fmt::Debug for Postfix {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        // Clean up tree debug dumps a bit.
        write!(f, "Postfix: [ ")?;
        let len = self.postfix.len() - 1;
        for (i, part) in self.postfix.iter().enumerate() {
            part.fmt(f)?;
            if i < len {
                write!(f, ", ")?;
            }
        }
        write!(f, " ]")?;
        Ok(())
    }
}

pub(crate) fn query_display(query: &[VarQueryPart]) -> String {
    query
        .iter()
        .map(|q| match q {
            VarQueryPart::Var(identifier) => identifier.to_owned(),
            VarQueryPart::MethodCall(method_call) => format!(
                "{}({})",
                method_call.identifier(),
                method_call.args_display()
            ),
        })
        .collect::<Vec<String>>()
        .join(".")
}

fn add(left: Value, right: Value) -> Value {
    assert!(left.is_number());
    assert!(right.is_number());

    if left.is_f64() || right.is_f64() {
        return Value::Number(
            Number::from_f64(left.as_f64().unwrap() + right.as_f64().unwrap()).unwrap(),
        );
    }

    Value::Number(
        Number::from_i128(
            left.as_number().unwrap().as_i128().unwrap()
                + right.as_number().unwrap().as_i128().unwrap(),
        )
        .unwrap(),
    )
}

fn subtract(left: Value, right: Value) -> Value {
    assert!(left.is_number());
    assert!(right.is_number());

    if left.is_f64() || right.is_f64() {
        return Value::Number(
            Number::from_f64(left.as_f64().unwrap() - right.as_f64().unwrap()).unwrap(),
        );
    }

    Value::Number(
        Number::from_i128(
            left.as_number().unwrap().as_i128().unwrap()
                - right.as_number().unwrap().as_i128().unwrap(),
        )
        .unwrap(),
    )
}

fn multiply(left: Value, right: Value) -> Value {
    assert!(left.is_number());
    assert!(right.is_number());

    if left.is_f64() || right.is_f64() {
        return Value::Number(
            Number::from_f64(left.as_f64().unwrap() * right.as_f64().unwrap()).unwrap(),
        );
    }

    Value::Number(
        Number::from_i128(
            left.as_number().unwrap().as_i128().unwrap()
                * right.as_number().unwrap().as_i128().unwrap(),
        )
        .unwrap(),
    )
}

fn divide(left: Value, right: Value) -> Value {
    assert!(left.is_number());
    assert!(right.is_number());

    let quotient = left.as_f64().unwrap() / right.as_f64().unwrap();
    if quotient == (quotient as i128) as f64 && quotient.fract() == 0.0 {
        Value::Number(Number::from_i128(quotient as i128).unwrap())
    } else {
        Value::Number(Number::from_f64(quotient).unwrap())
    }
}

fn power(left: Value, right: Value) -> Value {
    assert!(left.is_number());
    assert!(right.is_number());

    if left.is_f64() || right.is_f64() {
        let left = left.as_f64().unwrap();
        let right = right.as_f64().unwrap();
        return Value::Number(Number::from_f64(left.powf(right)).unwrap());
    }

    let left = left.as_number().unwrap().as_i128().unwrap();
    let right = right.as_number().unwrap().as_i128().unwrap();

    if right > u32::MAX as i128 {
        panic!("Exponent too high.")
    }

    Value::Number(Number::from_i128(left.pow(right as u32)).unwrap())
}

fn modulus(left: Value, right: Value) -> Value {
    assert!(left.is_number());
    assert!(right.is_number());

    if left.is_f64() || right.is_f64() {
        return Value::Number(
            Number::from_f64(left.as_f64().unwrap() % right.as_f64().unwrap()).unwrap(),
        );
    }

    Value::Number(
        Number::from_i128(
            left.as_number().unwrap().as_i128().unwrap()
                % right.as_number().unwrap().as_i128().unwrap(),
        )
        .unwrap(),
    )
}

fn should_concat(left: &Value, right: &Value) -> bool {
    matches!(left, Value::String(_)) || matches!(right, Value::String(_))
}

fn resolve_var_value<'state, 'a>(
    query: &[VarQueryPart],
    states: &'a Vec<&'state Carrier<'state>>,
) -> Result<Carrier<'state>, ErrorType> {
    assert!(!query.is_empty(), "Var accessor query is empty.");
    fn no_method_err(id: &str, val_type: String) -> Result<(), ErrorType> {
        Err(ErrorType::expression(format!(
            "No method \".{id}()\" found for {val_type}."
        )))
    }

    for state in states.iter().rev() {
        // Query this state, if any part of query returns
        // None, break loop and go to the next state
        match state {
            Carrier::Reference(state) => {
                let mut x = *state;
                for (i, part) in query.iter().enumerate() {
                    match part {
                        VarQueryPart::Var(str) => match x.get(str) {
                            Some(result) => x = result,
                            None => break,
                        },
                        VarQueryPart::MethodCall(method_call) => {
                            // todo create method definition structs or enum.
                            // e.g. Arr::Len {identifier: String, args: Vec<ArgDef>}
                            match x {
                                Value::Null => {}      // check if method exists for null, then call
                                Value::Bool(_) => {}   // check if method exists for bool, then call
                                Value::Number(_) => {} // check if method exists for number, then call
                                Value::String(_) => {} // check if method exists for string, then call
                                Value::Array(arr) => {
                                    match method_call.identifier().as_ref() {
                                        "len" => {
                                            return Ok(Carrier::Owned(Value::Number(arr.len().into())));
                                        } // todo validate args and arg count.
                                        id => no_method_err(
                                            id,
                                            format!(
                                                "var \"{}\" (Array)",
                                                query.get(i - 1).unwrap().get_identifier()
                                            ),
                                        )?,
                                    };
                                }
                                Value::Object(_) => {} // check if method exists for object, then call
                            }
                        }
                    }

                    if i == query.len() - 1 {
                        return Ok(Carrier::Reference(x));
                    }
                }
            }
            Carrier::Owned(state) => {
                let mut x = state;
                for (i, part) in query.iter().enumerate() {
                    match part {
                        VarQueryPart::Var(str) => match x.get(str) {
                            Some(result) => x = result,
                            None => break,
                        },
                        VarQueryPart::MethodCall(method_call) => {
                            // todo create method definition structs or enum.
                            // e.g. Arr::Len {identifier: String, args: Vec<ArgDef>}
                            match x {
                                Value::Null => {}      // check if method exists for null, then call
                                Value::Bool(_) => {}   // check if method exists for bool, then call
                                Value::Number(_) => {} // check if method exists for number, then call
                                Value::String(_) => {} // check if method exists for string, then call
                                Value::Array(arr) => {
                                    match method_call.identifier().as_ref() {
                                        "len" => {
                                            return Ok(Carrier::Owned(Value::Number(arr.len().into())));
                                        } // todo validate args and arg count.
                                        id => no_method_err(
                                            id,
                                            format!(
                                                "var \"{}\" (Array)",
                                                query.get(i - 1).unwrap().get_identifier()
                                            ),
                                        )?,
                                    };
                                }
                                Value::Object(_) => {} // check if method exists for object, then call
                            }
                        }
                    }

                    if i == query.len() - 1 {
                        return Ok(Carrier::Reference(x));
                    }
                }
            }
        }
    }
    panic!(
        "Variable query ({}) not found in data.",
        query_display(query)
    );
    // Err(ErrorType::expression(format!(
    //     "Variable query ({}) not found in data.",
    //     query_display(query)
    // )))
    // Ok(ValueType::New(Value::Null))
}
