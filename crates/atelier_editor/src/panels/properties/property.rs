use atelier_ui::theme::Theme;

use crate::panels::properties::value_editor::ValueEditor;

pub struct Property {
    pub label: String,
    pub name: ree::NameId,
    pub value: ree::Value,
    pub read_only: bool,
    pub instance_ref_class: Option<Box<str>>,
}

impl Property {
    fn cell(
        ui: &mut egui::Ui,
        rect: egui::Rect,
        add_contents: impl FnOnce(&mut egui::Ui) -> egui::Response,
    ) -> egui::Response {
        let theme = Theme::of(ui);

        let rect = rect - theme.interact_margin();

        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect)
                .layout(egui::Layout::left_to_right(egui::Align::Center)),
        );

        child.set_clip_rect(rect.intersect(ui.clip_rect()));

        add_contents(&mut child)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, editor: &mut crate::Editor) -> egui::Response {
        let theme = Theme::of(ui);

        let width = (ui.clip_rect().right() - ui.cursor().left()).max(0.0);
        let (row, _) =
            ui.allocate_exact_size(egui::vec2(width, theme.row_height), egui::Sense::hover());
        let (name, value) = row.split_left_right_at_fraction(theme.label_fraction);

        Self::cell(ui, name, |ui| {
            ui.add(egui::Label::new(egui::RichText::new(&self.label).weak()).truncate())
        });

        Self::cell(ui, value, |ui| {
            ui.add_enabled(
                !self.read_only,
                &mut ValueEditor {
                    label: &self.label,
                    value: &mut self.value,
                    editor,
                },
            )
        })
    }
}
