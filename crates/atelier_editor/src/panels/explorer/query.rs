use crate::Editor;

pub enum Query {
    Name(String),
}

impl Query {
    pub fn parse(source: &str) -> Option<Self> {
        let source = source.trim();
        (!source.is_empty()).then(|| Self::Name(source.to_lowercase()))
    }

    pub fn matches(&self, editor: &Editor, id: ree::InstanceId) -> bool {
        match self {
            Self::Name(needle) => editor.place.name(id).to_lowercase().contains(needle),
        }
    }
}
