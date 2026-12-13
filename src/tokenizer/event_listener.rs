use crate::error::ErrorType;

#[derive(Debug, Clone)]
pub(crate) struct EventListener {
    id: String,
    handler: Option<String>,
}

impl EventListener {
    pub fn new(id: String) -> EventListener {
        EventListener { id, handler: None }
    }

    pub fn set_handler(&mut self, id: String) -> Result<(), &str> {
        if self.handler.is_some() {
            return Err("Can only set handler once.")
        }
        self.handler = Some(id);
        Ok(())
    }
}
