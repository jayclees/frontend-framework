#[derive(Debug, Clone)]
pub enum Function {
    Text(Option<String>),
    Html(Option<String>),
    Extend(Extend),
    Yield(Yield),
    Slot(Slot),
    Include(Include),
}

impl Function {
    pub fn from(str: String) -> Function {
        match str.as_ref() {
            "text" => Function::Text(None),
            "html" => Function::Html(None),
            "extend" => Function::Extend(Extend::empty()),
            "yield" => Function::Yield(Yield::empty()),
            "include" => Function::Include(Include::empty()),
            "slot" => Function::Slot(Slot::empty()),
            _ => panic!("Unknown function identifier \"@{str}(..)\"."),
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Extend {
    layout: Option<String>,
}

impl Extend {
    pub(crate) fn empty() -> Extend {
        Extend { layout: None }
    }

    pub(crate) fn layout(&self) -> &String {
        self.layout.as_ref().unwrap()
    }

    pub(crate) fn set_layout(&mut self, layout: String) {
        if self.layout.is_some() {
            panic!("Cannot set layout twice.")
        }

        self.layout = Some(layout);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Yield {
    name: Option<String>,
}

impl Yield {
    pub(crate) fn empty() -> Yield {
        Yield { name: None }
    }

    pub(crate) fn name(&self) -> &String {
        self.name.as_ref().unwrap()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        if self.name.is_some() {
            panic!("Cannot set name twice.")
        }

        self.name = Some(name);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Slot {
    name: Option<String>,
}

impl Slot {
    pub(crate) fn empty() -> Slot {
        Slot { name: None }
    }

    pub(crate) fn name(&self) -> &String {
        self.name.as_ref().unwrap()
    }

    pub(crate) fn set_name(&mut self, name: String) {
        if self.name.is_some() {
            panic!("Cannot set name twice.")
        }

        self.name = Some(name);
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Include {
    source_path: Option<String>,
}

impl Include {
    pub(crate) fn empty() -> Include {
        Include { source_path: None }
    }

    pub(crate) fn set_source(&mut self, path: String) {
        if self.source_path.is_some() {
            panic!("Cannot set source_path twice.")
        }

        self.source_path = Some(path);
    }

    pub(crate) fn source(&self) -> Option<&String> {
        self.source_path.as_ref()
    }
}
