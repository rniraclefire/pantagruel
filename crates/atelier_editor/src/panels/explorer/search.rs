use super::{Explorer, query::Query};
use crate::Editor;
use atelier_place::DomVersion;

pub struct Search {
    source: String,
    dom_version: DomVersion,
    pub roots: Vec<ree::InstanceId>,
    pub matches: Vec<ree::InstanceId>,
    pub matched: std::collections::HashSet<ree::InstanceId>,
    pub children: std::collections::HashMap<ree::InstanceId, Vec<ree::InstanceId>>,
}

impl Search {
    pub fn new(editor: &Editor, source: &str) -> Option<Self> {
        let query = Query::parse(source)?;
        let mut search = Self {
            source: source.to_owned(),
            dom_version: editor.place.dom_version(),
            roots: Vec::new(),
            matches: Vec::new(),
            matched: Default::default(),
            children: Default::default(),
        };

        search.roots = editor
            .place
            .children(editor.place.world().game)
            .into_iter()
            .filter(|&id| search.visit(editor, &query, id))
            .collect();

        Some(search)
    }

    pub fn is_stale(&self, editor: &Editor, source: &str) -> bool {
        self.source != source || self.dom_version != editor.place.dom_version()
    }

    fn visit(&mut self, editor: &Editor, query: &Query, id: ree::InstanceId) -> bool {
        let matched = query.matches(editor, id);
        if matched {
            self.matches.push(id);
            self.matched.insert(id);
        }

        let children: Vec<_> = Explorer::children(editor, id)
            .into_iter()
            .filter(|&child| self.visit(editor, query, child))
            .collect();

        let visible = matched || !children.is_empty();
        if visible {
            self.children.insert(id, children);
        }

        visible
    }
}
