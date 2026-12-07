#[derive(Debug)]
pub(crate) struct EventListener {
    id: String,
    handler: Option<String>
}

impl EventListener {
    pub fn new(id: String) -> EventListener {
        EventListener {
            id,
            handler: None,
        }
    }

    pub fn set_handler(&mut self, id: String) {
        if self.handler.is_some() {
            panic!("Can only set handler once.")
        }

        self.handler = Some(id)
    }
}
