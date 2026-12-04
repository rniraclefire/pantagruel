use std::collections::HashSet;

use atelier_ui::{text_field::TextField, theme::Theme, toolbar::Toolbar};

use crate::Editor;

struct Field {
    label: String,
    name: ree::NameId,
    value: ree::Value,
    read_only: bool,
    instance_class: Option<Box<str>>,
}

impl Field {
    pub fn show(&self, ui: &mut egui::Ui) {
        let theme = Theme::of(ui);
        let layout = egui::Layout::left_to_right(egui::Align::Center);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;

            let available_width = ui.available_width();
            let name_width = (available_width * theme.table_split).floor();
            let value_width = available_width - name_width;

            ui.allocate_ui_with_layout(egui::vec2(name_width, theme.row_height), layout, |ui| {
                ui.set_min_size(egui::vec2(name_width, theme.row_height));
                ui.weak(self.label.as_str());
            });

            ui.allocate_ui_with_layout(egui::vec2(value_width, theme.row_height), layout, |ui| {
                ui.set_min_size(egui::vec2(value_width, theme.row_height));
                ui.add(egui::Label::new(format!("{:?}", self.value)).truncate());
            });
        });
    }
}

#[derive(Default)]
pub struct Properties {
    search: String,
}

impl Properties {
    fn entries_of(editor: &mut Editor, id: ree::InstanceId) -> Vec<(String, Vec<Field>)> {
        let reflection = editor.place.reflection();
        let mut entries: Vec<(String, Vec<Field>)> = Vec::new();
        let mut seen = HashSet::new();

        for class in reflection.class_chain(editor.place.class_id(id)) {
            for info in reflection.own_properties(class) {
                if !seen.insert(info.name) || info.is_deprecated() || !info.permits.allows("Read") {
                    continue;
                }

                let Some(category) = info.category() else {
                    continue;
                };

                let label = reflection.name(info.name);
                let instance_class = (info.script_type == ree::reflection::ScriptType::Instance)
                    .then(|| {
                        info.instance_type
                            .clone()
                            .unwrap_or_else(|| "Instance".into())
                    });

                let value = match editor.place.get(id, info.name) {
                    Some(value) => value,
                    None if instance_class.is_some() => ree::Value::Nil,
                    None => continue,
                };

                let index = match entries.iter().position(|(name, _)| name == category) {
                    Some(index) => index,
                    None => {
                        entries.push((category.to_owned(), Vec::new()));
                        entries.len() - 1
                    }
                };

                entries[index].1.push(Field {
                    label: label.to_owned(),
                    name: info.name,
                    value,
                    read_only: info.read_only || !info.permits.allows("Write"),
                    instance_class,
                });
            }
        }

        for (_, fields) in &mut entries {
            fields.sort_by(|lhs, rhs| lhs.label.cmp(&rhs.label));
        }

        entries
    }

    pub fn show(&mut self, ui: &mut egui::Ui, editor: &mut Editor) {
        ui.spacing_mut().item_spacing.y = 0.0;

        Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search properties")
                    .min_width(ui.available_width()),
            );
        });

        let &[id] = editor.selection.as_slice() else {
            ui.centered_and_justified(|ui| {
                ui.weak(if editor.selection.is_empty() {
                    "Nothing selected"
                } else {
                    "Multiple selected"
                })
            });
            return;
        };

        let theme = Theme::of(ui);
        let mut entries = Self::entries_of(editor, id);

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                egui::Frame::NONE
                    .inner_margin(egui::Margin {
                        left: theme.spacing as i8,
                        ..egui::Margin::ZERO
                    })
                    .show(ui, |ui| {
                        for (category, fields) in &mut entries {
                            ui.collapsing(category.to_string(), |ui| {
                                for field in fields {
                                    field.show(ui);
                                }
                            });
                        }
                    });
            });
    }
}
