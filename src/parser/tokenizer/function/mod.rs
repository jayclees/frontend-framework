#[derive(Debug)]
pub enum Function<'token> {
    Text(Option<&'token String>),
    Html(Option<&'token String>),
    Yield(Yield<'token>),
    Include(Include<'token>),
}

impl<'token> Function<'token> {
    pub fn from(str: &str) -> Function<'token> {
        match str {
            "text" => Function::Text(None),
            "html" => Function::Html(None),
            "yield" => Function::Yield(Yield::empty()),
            "include" => Function::Include(Include::empty()),
            _ => panic!("Unknown function identifier."),
        }
    }
}

#[derive(Debug)]
pub(crate) struct Yield<'token> {
    name: Option<&'token String>,
}

impl<'token> Yield<'token> {
    pub(crate) fn empty() -> Yield<'token> {
        Yield { name: None }
    }

    pub(crate) fn set_name(&mut self, name: &'token String) {
        if self.name.is_some() {
            panic!("Cannot set name twice.")
        }

        self.name = Some(name);
    }
}

#[derive(Debug)]
pub(crate) struct Include<'token> {
    source_path: Option<&'token String>,
}

impl<'token> Include<'token> {
    pub(crate) fn empty() -> Include<'token> {
        Include { source_path: None }
    }

    pub(crate) fn set_source(&mut self, path: &'token String) {
        if self.source_path.is_some() {
            panic!("Cannot set source_path twice.")
        }

        self.source_path = Some(path);
    }
}
