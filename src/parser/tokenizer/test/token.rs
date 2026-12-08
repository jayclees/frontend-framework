use crate::parser::tokenizer::token::{ExprToken, Kind, Operator};

#[test]
#[rustfmt::skip]
fn test_token_len_with_val() {
    assert_eq!(11, Kind::BlockIdentifier("MyComponent".to_owned()).len());
    assert_eq!(4, Kind::BlockIdentifier("Page".to_owned()).len());
    assert_eq!(1, Kind::BlockIdentifier("p".to_owned()).len());

    //

    assert_eq!(8, Kind::LineComment("// hello".to_owned()).len());
    assert_eq!(2, Kind::LineComment("//".to_owned()).len());
    assert_eq!(3, Kind::LineComment("//1".to_owned()).len());

    //

    assert_eq!(17, Kind::BlockComment("/* hello world */".to_owned()).len());
    assert_eq!(6, Kind::BlockComment("/*  */".to_owned()).len());
    assert_eq!(4, Kind::BlockComment("/**/".to_owned()).len());
    assert_eq!(5, Kind::BlockComment("/* */".to_owned()).len());
    assert_eq!(18, Kind::BlockComment("/*\nhello world!\n*/".to_owned()).len());

    //

    assert_eq!(5, Kind::AttrIdentifier("title".to_owned()).len());
    assert_eq!(2, Kind::AttrIdentifier("id".to_owned()).len());
    assert_eq!(11, Kind::AttrIdentifier("data-custom".to_owned()).len());

    //

    assert_eq!(2, Kind::DirectiveIdentifier("if".to_owned()).len());
    assert_eq!(3, Kind::DirectiveIdentifier("for".to_owned()).len());
    assert_eq!(16, Kind::DirectiveIdentifier("marker-directive".to_owned()).len());

    //

    assert_eq!(9, Kind::DirectiveValue("something".to_owned()).len());
    assert_eq!(13, Kind::DirectiveValue("post in posts".to_owned()).len());

    //

    assert_eq!(5, Kind::EventListenerIdentifier("click".to_owned()).len());
    assert_eq!(4, Kind::EventListenerIdentifier("load".to_owned()).len());
    assert_eq!(12, Kind::EventListenerIdentifier("custom-event".to_owned()).len());

    //

    assert_eq!(10, Kind::EventListenerHandler("do_thing()".to_owned()).len());
    assert_eq!(9, Kind::EventListenerHandler("counter++".to_owned()).len());
    assert_eq!(13, Kind::EventListenerHandler("something = 1".to_owned()).len());

    //

    assert_eq!(13, Kind::ExprToken(ExprToken::String(r#""hello world""#.to_owned())).len());
    assert_eq!(13, Kind::ExprToken(ExprToken::String(r#""hello world""#.to_owned())).len());
    assert_eq!(20, Kind::ExprToken(ExprToken::String(r#""this is a sentence""#.to_owned())).len());
    assert_eq!(3, Kind::ExprToken(ExprToken::String(r#""a""#.to_owned())).len());

    //

    assert_eq!(1, Kind::ExprToken(ExprToken::Number("1".to_owned())).len());
    assert_eq!(3, Kind::ExprToken(ExprToken::Number("123".to_owned())).len());
    assert_eq!(5, Kind::ExprToken(ExprToken::Number("12345".to_owned())).len());

    //

    assert_eq!(1, Kind::ExprToken(ExprToken::Var("x".to_owned())).len());
    assert_eq!(6, Kind::ExprToken(ExprToken::Var("my_var".to_owned())).len());
    assert_eq!(8, Kind::ExprToken(ExprToken::Var("my_var_2".to_owned())).len());
    assert_eq!(11, Kind::ExprToken(ExprToken::Var("another_var".to_owned())).len());

    //

    assert_eq!(7, Kind::ExprToken(ExprToken::Var("my_func".to_owned())).len());
    assert_eq!(13, Kind::ExprToken(ExprToken::Var("my_other_func".to_owned())).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::Var("a".to_owned())).len());
}

#[test]
fn test_token_len_static() {
    assert_eq!(1, Kind::BlockOpen.len());
    assert_eq!(1, Kind::BlockClose.len());
    assert_eq!(1, Kind::AttrColon.len());
    assert_eq!(1, Kind::AttrSeparator.len());
    assert_eq!(1, Kind::DirectiveOpen.len());
    assert_eq!(1, Kind::DirectiveClose.len());
    assert_eq!(1, Kind::DirectiveColon.len());
    assert_eq!(2, Kind::EventListenerOpen.len()); // event listener open
    assert_eq!(1, Kind::EventListenerClose.len());
    assert_eq!(1, Kind::EventListenerColon.len());
    assert_eq!(1, Kind::ExprToken(ExprToken::UnresolvedDot).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::BracketAccessorOpen).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::BracketAccessorClose).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::FunctionArgsOpen).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::FunctionArgsClose).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::ArrayOpen).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::ArrayClose).len());
}

#[test]
fn test_symbol_len() {
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::Plus)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::Minus)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::Multiply)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::Power)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::Divide)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::Modulus)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::Assign)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::Increment)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::Decrement)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::IncrementBy)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::DecrementBy)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::MultiplyBy)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::DivideBy)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::EqualTo)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::NotEqualTo)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::GreaterThan)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::GreaterThanOrEqualTo)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::LessThan)).len()
    );
    assert_eq!(
        2,
        Kind::ExprToken(ExprToken::Operator(Operator::LessThanOrEqualTo)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::ParenthesisOpen)).len()
    );
    assert_eq!(
        1,
        Kind::ExprToken(ExprToken::Operator(Operator::ParenthesisClose)).len()
    );
    assert_eq!(2, Kind::ExprToken(ExprToken::Operator(Operator::And)).len());
    assert_eq!(2, Kind::ExprToken(ExprToken::Operator(Operator::Or)).len());
    assert_eq!(1, Kind::ExprToken(ExprToken::Operator(Operator::Not)).len());
}
