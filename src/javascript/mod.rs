use std::collections::HashMap;
use serde_json::Value;

trait Action {
    fn call(&self, id: String);
}

struct JS<'state> {
    state: &'state Value,
    listener_handlers: HashMap<String, Box<dyn Action>>
}
