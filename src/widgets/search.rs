use crate::widgets::text_field::text_field;

#[derive(Default)]
pub struct Search {
    pub query: String,
}

impl Search {
    pub fn ui(&mut self, ui: &mut egui::Ui, hint: impl Into<egui::WidgetText>) -> egui::Response {
        let edit = text_field(ui, &mut self.query)
            .hint_text(hint)
            .desired_width(f32::INFINITY);
        ui.add(edit)
    }

    pub fn is_active(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub fn matches(&self, s: &str) -> bool {
        s.to_lowercase().contains(&self.query.trim().to_lowercase())
    }
}
