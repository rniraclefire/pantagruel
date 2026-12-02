mod catalog;

use crate::{
    editor::commands::Command,
    theme::Theme,
    widgets::{search::Search, tree::TreeRow},
};
pub use catalog::Catalog;
use catalog::OTHER;
use std::collections::HashSet;

enum Entry<'a> {
    Header { name: &'static str, open: bool },
    Class { name: &'a str, depth: usize },
}

pub struct InsertPicker {
    parent: ree::InstanceId,
    pos: egui::Pos2,
    search: Search,
    focus: bool,
}

impl InsertPicker {
    pub fn new(parent: ree::InstanceId, pos: egui::Pos2) -> Self {
        Self {
            parent,
            pos,
            search: Search::default(),
            focus: true,
        }
    }

    pub fn popup(
        &mut self,
        ctx: &egui::Context,
        catalog: &Catalog,
        commands: &mut Vec<Command>,
    ) -> bool {
        let width = Theme::of_ctx(ctx).insert_picker_width;
        let first_frame = self.focus;
        let shown = egui::Area::new(egui::Id::new("insert_picker"))
            .order(egui::Order::Foreground)
            .fixed_pos(self.pos)
            .show(ctx, |ui| {
                egui::Frame::popup(ui.style())
                    .show(ui, |ui| {
                        ui.set_width(width);
                        self.ui(ui, catalog, commands)
                    })
                    .inner
            });
        shown.inner || (!first_frame && shown.response.clicked_elsewhere())
    }

    fn ui(&mut self, ui: &mut egui::Ui, catalog: &Catalog, commands: &mut Vec<Command>) -> bool {
        let edit = self.search.ui(ui, "Search classes");
        if std::mem::take(&mut self.focus) {
            edit.request_focus();
        }

        ui.add_space(ui.spacing().item_spacing.y);
        ui.spacing_mut().item_spacing.y = 0.0;

        let open_id = egui::Id::new("insert_picker_open_categories");
        let mut open: HashSet<&'static str> = ui.data(|d| d.get_temp(open_id)).unwrap_or_default();

        let entries = if self.search.is_active() {
            self.matches(catalog)
        } else {
            browse(catalog, &open)
        };

        let first_match = self
            .search
            .is_active()
            .then(|| entries.first())
            .flatten()
            .and_then(|entry| match entry {
                Entry::Class { name, .. } => Some(*name),
                Entry::Header { .. } => None,
            });

        let mut chosen = None;
        if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            chosen = first_match;
        }

        egui::ScrollArea::vertical()
            .max_height(Theme::of(ui).insert_picker_max_height)
            .auto_shrink([false, true])
            .show_rows(ui, TreeRow::height(ui), entries.len(), |ui, range| {
                for entry in &entries[range] {
                    match *entry {
                        Entry::Header {
                            name,
                            open: is_open,
                        } => {
                            let row = TreeRow {
                                depth: 0,
                                has_children: true,
                                expanded: is_open,
                                selected: false,
                                draggable: false,
                            }
                            .show(ui, |ui| {
                                ui.strong(name);
                            });
                            if (row.toggled || row.response.clicked()) && !open.remove(name) {
                                open.insert(name);
                            }
                        }
                        Entry::Class { name, depth } => {
                            let row = TreeRow {
                                depth,
                                has_children: false,
                                expanded: false,
                                selected: Some(name) == first_match,
                                draggable: false,
                            }
                            .show(ui, |ui| {
                                ui.add(egui::Label::new(name).truncate());
                            });
                            if row.response.clicked() {
                                chosen = Some(name);
                            }
                        }
                    }
                }
            });

        ui.data_mut(|d| d.insert_temp(open_id, open));

        if let Some(class) = chosen {
            commands.push(Command::Insert {
                parent: self.parent,
                class: class.into(),
            });
        }
        chosen.is_some() || ui.input(|i| i.key_pressed(egui::Key::Escape))
    }

    fn matches<'a>(&self, catalog: &'a Catalog) -> Vec<Entry<'a>> {
        let query = self.search.query.trim().to_lowercase();
        let mut found: Vec<(u8, bool, &str)> = catalog
            .all()
            .filter_map(|(category, name)| {
                let lower = name.to_lowercase();
                let rank = if lower == query {
                    0
                } else if lower.starts_with(&query) {
                    1
                } else if lower.contains(&query) {
                    2
                } else {
                    return None;
                };
                Some((rank, category == OTHER, name))
            })
            .collect();
        found.sort_unstable();

        found
            .into_iter()
            .map(|(_, _, name)| Entry::Class { name, depth: 0 })
            .collect()
    }
}

fn browse<'a>(catalog: &'a Catalog, open: &HashSet<&'static str>) -> Vec<Entry<'a>> {
    let mut entries = Vec::new();
    for category in &catalog.categories {
        let is_open = open.contains(category.name);
        entries.push(Entry::Header {
            name: category.name,
            open: is_open,
        });
        if is_open {
            entries.extend(category.classes.iter().map(|class| Entry::Class {
                name: &**class,
                depth: 1,
            }));
        }
    }
    entries
}
