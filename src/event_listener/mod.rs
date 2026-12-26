#[derive(Debug, Clone)]
pub(crate) struct EventListener {
    id: String,
    handler: String,
}

impl EventListener {
    pub fn new(id: String) -> EventListener {
        EventListener {
            id,
            handler: "".to_owned(),
        }
    }
}
