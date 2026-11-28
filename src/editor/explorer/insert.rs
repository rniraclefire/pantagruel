use crate::{
    editor::commands::Command,
    widgets::{search::Search, tree::TreeRow},
};

pub fn creatable_classes(reflection: &ree::Reflection) -> Vec<Box<str>> {
    let mut classes: Vec<Box<str>> = reflection
        .all_classes()
        .map(|class| class.name.clone())
        .collect();
    classes.sort_unstable();
    classes
}

pub struct InsertPicker {
    pub parent: ree::InstanceId,
    pub pos: egui::Pos2,
    pub search: Search,
    pub focus: bool,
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

    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        classes: &[Box<str>],
        commands: &mut Vec<Command>,
    ) -> bool {
        let edit = self.search.ui(ui, "Search classes");
        if std::mem::take(&mut self.focus) {
            edit.request_focus();
        }

        let matches: Vec<&str> = classes
            .iter()
            .map(|c| &**c)
            .filter(|c| self.search.matches(c))
            .collect();

        let mut chosen = None;
        if edit.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            chosen = matches.first().copied();
        }

        // TODO: hardcoded
        egui::ScrollArea::vertical().max_height(300.0).show_rows(
            ui,
            TreeRow::height(ui),
            matches.len(),
            |ui, range| {
                for &class in &matches[range] {
                    if ui.selectable_label(false, class).clicked() {
                        chosen = Some(class);
                    }
                }
            },
        );

        if let Some(class) = chosen {
            commands.push(Command::Insert {
                parent: self.parent,
                class: class.into(),
            });
        }
        chosen.is_some() || ui.input(|i| i.key_pressed(egui::Key::Escape))
    }
}
