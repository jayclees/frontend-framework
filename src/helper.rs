use crate::component::ComponentType;
use crate::error::ErrorType;
use crate::tree_builder::block::Block;
use serde_json::{Map, Number, Value};

#[macro_export]
macro_rules! dd {
    ( $( $x:expr ),* ) => {
        dbg!($($x),*);
        std::process::exit(1);
    };
}

#[allow(unused_imports)]
pub use dd;

#[macro_export]
macro_rules! ddif {
    ( $y:expr, $( $x:expr ),+ ) => {
        if $y {
            dbg!($($x),*);
            std::process::exit(1);
        }
    };
}

#[allow(unused_imports)]
pub use ddif;

pub(crate) fn value_as_string(value: &Value) -> String {
    match value {
        Value::String(s) => s.to_owned(),
        Value::Number(n) => n.to_string(),
        Value::Null => "null".to_string(),
        Value::Bool(bool) => bool.to_string(),
        Value::Array(_) => unimplemented!(),
        Value::Object(_) => unimplemented!(),
    }
}

pub(crate) fn value_as_bool(value: &Value) -> bool {
    match value {
        Value::Null => false,
        Value::Bool(bool) => *bool,
        Value::Number(n) => !n.eq(&Number::from_u128(0).unwrap()),
        Value::String(_) => panic!("String evaluation as boolean not supported."),
        Value::Array(_) => panic!("Array evaluation as boolean not supported."),
        Value::Object(_) => panic!("Object evaluation as boolean not supported."),
    }
}

pub(crate) fn hydrate_component_state(
    block: &Block,
    component_type: Option<&ComponentType>,
    states: &Vec<&Value>,
) -> Result<Value, ErrorType> {
    let mut prop_state = Value::Object(Map::new());
    if let Some(component) = component_type {
        for prop in block.props() {
            let prop_handle = prop.handle().replace(">", "");
            if let Value::Object(map) = &mut prop_state
                && component.prop_definitions().contains(&prop_handle)
            {
                let value = prop.evaluate(states)?.into_owned();
                map.insert(prop_handle, value);
            }
        }
    }
    Ok(prop_state)
}
