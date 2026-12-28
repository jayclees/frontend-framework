use crate::config::Config;
use crate::expression::Carrier;
use crate::test::generate;
use serde_json::json;

mod array;
mod operation;

#[test]
fn complex_expression() {
    let mut config = Config::testing();

    let result = generate(
        "expression/complex_expression",
        &mut config,
        &Carrier::Owned(json!({
            "letters": ["a", "b", "c", "d"],
        })),
    );

    assert!(result.is_err(), "Error expected but no error was returned.");
    assert_eq!(
        result.err().unwrap().msg(),
        "ErrorType::Expression: Variable query (sdf.do_thing(<postfix_expr>, <postfix_expr>, <postfix_expr>)) not found in data."
    );
}
