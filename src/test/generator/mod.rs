use crate::config::Config;
use crate::error::ErrorType;
use crate::test::generate;
use serde_json::json;
use std::path::PathBuf;
use crate::expression::Carrier;

#[test]
fn basic_html() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/basic_html", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div></div>");
    Ok(())
}

#[test]
fn html_attr() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/html_attr", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div class=\"foo\"></div>");
    Ok(())
}

#[test]
fn html_nested() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/html_nested", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, "<div class=\"foo\"><p></p></div>");
    Ok(())
}

#[test]
fn html_nested_attr() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/html_nested_attr", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, r#"<div class="foo"><p id="bar"></p></div>"#);
    Ok(())
}

#[test]
fn html_nested_attr_deep() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/html_nested_attr_deep", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(
        html,
        r#"<div class="foo"><p id="bar"><span></span></p></div>"#
    );
    Ok(())
}

#[test]
fn basic_extend() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/basic_extend", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, r#"<div><p>hello world</p></div>"#);
    Ok(())
}

#[test]
fn extend_nested() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/extend_nested", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(
        html,
        r#"<article><header><h1>this is the title</h1></header><div><p>hello world</p></div></article>"#
    );
    Ok(())
}

#[test]
fn basic_slot_component() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "BasicWithSlot".to_owned(),
        PathBuf::from("generate/component/basic_with_slot_component"),
    );
    let html = generate(
        "generate/use_basic_with_slot_component",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, r#"<b>foo</b>"#);
    Ok(())
}

#[test]
fn use_profile_card_component() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "ProfileCard".to_owned(),
        PathBuf::from("generate/component/profile_card_component"),
    );
    let html = generate(
        "generate/use_profile_card_component",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(
        html,
        r#"<article class="user"><header><h1 class="user-name">John Doe</h1></header><div><p class="bio">is a programmer</p></div></article>"#,
    );
    Ok(())
}

#[test]
fn use_profile_card_component_in_page() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "Page".to_owned(),
        PathBuf::from("generate/component/page_component"),
    );
    config.register_component(
        "ProfileCard".to_owned(),
        PathBuf::from("generate/component/profile_card_component"),
    );
    let html = generate(
        "generate/use_profile_card_component_in_page",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(
        html,
        r#"<main class="page"><article class="user"><header><h1 class="user-name">John Doe</h1></header><div><p class="bio">is a programmer</p></div></article></main>"#
    );
    Ok(())
}

#[test]
fn plain_include() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/plain_include", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, r#"<p>foo</p>"#);
    Ok(())
}

#[test]
fn nested_include() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate("generate/nested_include", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(
        html,
        r#"<div><p>foo</p><header><h1>bar</h1></header></div>"#
    );
    Ok(())
}

#[test]
fn include_with_multiple_root_items() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "generate/include_with_multiple_root_items",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, r#"<p>item 1</p><p>item 2</p><p>item 3</p>"#);
    Ok(())
}

#[test]
fn include_into_block_with_multiple_root_items() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    let html = generate(
        "generate/include_into_block_with_multiple_root_items",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(
        html,
        r#"<section><p>item 1</p><p>item 2</p><p>item 3</p></section>"#
    );
    Ok(())
}

#[test]
fn use_component_with_include() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "ComponentWithInclude".to_owned(),
        PathBuf::from("generate/component/component_with_include"),
    );
    let html = generate(
        "generate/use_component_with_include",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, r#"<main><section><p>foo</p></section></main>"#,);
    Ok(())
}

#[test]
fn use_include_with_component() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "Foobar".to_owned(),
        PathBuf::from("generate/component/foobar_component"),
    );
    let html = generate(
        "generate/use_include_with_component",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(html, r#"<section><p>foobar1</p><p>foobar2</p></section>"#,);
    Ok(())
}

#[test]
fn use_internal_component() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component_internal(
        "RouterLink",
        "a { href: \"/about\", @text(\"about page\") }",
    );
    let html = generate("generate/use_internal_component", &mut config, &Carrier::Owned(json!({})))?;
    assert_eq!(html, r#"<a href="/about">about page</a>"#);
    Ok(())
}

#[test]
fn use_page_component_that_extends_app() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_internal_components();
    config.register_component(
        "PageThatUsesApp".to_owned(),
        PathBuf::from("generate/component/page_component_that_uses_app"),
    );
    let html = generate(
        "generate/use_page_component_that_extends_app",
        &mut config,
        &Carrier::Owned(json!({})),
    )?;
    assert_eq!(
        html,
        "<!doctype html>\
        <html lang=\"en\">\
        <head><title>test app</title></head>\
        <body>\
        <h1>foobar</h1><script src=\"/dist/framework.mjs\" type=\"module\"></script>\
        </body>\
        </html>",
    );
    Ok(())
}

#[test]
fn use_recursive_comment_simple() -> Result<(), ErrorType> {
    let mut config = Config::testing();
    config.register_component(
        "Comment".to_owned(),
        PathBuf::from("generate/component/recursive_comment_simple"),
    );
    let state = json!({
        "comment": {
            "body": "hello0",
            "reply": {
                "body": "hello1",
                "reply": {
                    "body": "hello2",
                    "reply": {
                        "body": "hello3",
                        "reply": {
                            "body": "hello4",
                            "reply": {
                                "body": "hello5",
                                "reply": null,
                            }
                        }
                    }
                }
            }
        }
    });
    let html = generate("generate/use_recursive_comment_simple", &mut config, &Carrier::Owned(state))?;
    assert_eq!(html, r#"test"#,);
    Ok(())
}
//
// #[test]
// fn use_recursive_comment_component() -> Result<(), ErrorType> {
//     let mut config = Config::testing();
//     config.register_component(
//         "Comment".to_owned(),
//         PathBuf::from("generate/component/recursive_comment_component"),
//     );
//     let state = json!({
//         "comment": {
//             "author": "john doe",
//             "body": "level 1",
//             "children": [
//                 {
//                     "author": "jane doe",
//                     "body": "level 2 - 1",
//                     "children": [
//                        {
//                             "author": "foo bar",
//                             "body": "level 3 - 1",
//                             "children": []
//                         }
//                     ]
//                 },
//                 {
//                     "author": "baz",
//                     "body": "level 2 - 2",
//                     "children": [
//                        {
//                             "author": "asdf",
//                             "body": "level 3 - 2",
//                             "children": []
//                         },
//                         {
//                             "author": "123",
//                             "body": "level 3 - 3",
//                             "children": []
//                         },
//                     ]
//                 },
//             ]
//         }
//     });
//     let html = generate("generate/use_recursive_comment_component", &mut config, &state)?;
//     assert_eq!(html, r#"test"#,);
//     Ok(())
// }
