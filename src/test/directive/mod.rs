use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;
use serde_json::json;
use crate::expression::Carrier;

#[test]
fn if_true() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_true", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_false", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div></div>");
    Ok(())
}

#[test]
fn if_true_else() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_true_else", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false_else() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_false_else", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div><p>bar</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_true() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_true_elseif_true", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_false() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_true_elseif_false", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false_elseif_false() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_false_elseif_false", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div></div>");
    Ok(())
}

#[test]
fn if_false_elseif_true() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/if_false_elseif_true", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div><p>bar</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_false_else() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "directive/if_true_elseif_false_else",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_true_elseif_true_else() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "directive/if_true_elseif_true_else",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, "<div><p>foo</p></div>");
    Ok(())
}

#[test]
fn if_false_elseif_true_else() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "directive/if_false_elseif_true_else",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, "<div><p>bar</p></div>");
    Ok(())
}

#[test]
fn if_false_elseif_false_else() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "directive/if_false_elseif_false_else",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, "<div><p>baz</p></div>");
    Ok(())
}

#[test]
fn for_loop() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/for_loop", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<p>a</p><p>b</p><p>c</p>");
    Ok(())
}

#[test]
fn for_loop_enumerated() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("directive/for_loop_enumerated", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<p>0</p><p>1</p><p>2</p>");
    Ok(())
}

#[test]
fn for_loop_nested_var_access() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "directive/for_loop_nested_var_access",
        &mut config,
        &Carrier::Owned(json!({
            "posts": [
                {
                    "title": "title 1",
                    "body": "body 1",
                },
                {
                    "title": "title 2",
                    "body": "body 2",
                }
            ]
        })),
    )?;
    assert_eq!(
        html,
        "<section><h1>title 1</h1><p>body 1</p></section><section><h1>title 2</h1><p>body 2</p></section>"
    );
    Ok(())
}
