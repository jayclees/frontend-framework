use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;
use serde_json::json;
use crate::expression::Carrier;

#[test]
fn two_operands() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("expression/operation/two_operands", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<p>3</p><p>4</p><p>12</p><p>1</p><p>27</p>");
    Ok(())
}

#[test]
fn order_of_operations() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "expression/operation/order_of_operations",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    let expected = [
        "<p>7</p>",
        "<p>9</p>",
        "<p>1.6666666666666665</p>",
        "<p>1</p>",
        "<p>2</p>",
        "<p>3</p>",
        "<p>0</p>",
        "<p>9</p>",
        "<p>27</p>",
        "<p>243</p>",
        "<p>14</p>",
    ];
    assert_eq!(html, expected.join(""));
    Ok(())
}
