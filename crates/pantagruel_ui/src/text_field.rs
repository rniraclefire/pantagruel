use crate::theme::Theme;

pub struct TextField<'a> {
    text: &'a mut String,
    hint: egui::WidgetText,
}

impl<'a> TextField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: egui::WidgetText::default(),
        }
    }

    pub fn hint(mut self, hint_text: impl Into<egui::WidgetText>) -> Self {
        self.hint = hint_text.into();
        self
    }
}

impl<'a> egui::Widget for TextField<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = Theme::of(ui);
        egui::TextEdit::singleline(self.text)
            .hint_text(self.hint)
            .min_size(egui::vec2(0.0, theme.control_height))
            .vertical_align(egui::Align::Center)
            .margin(theme.interact_margin())
            .show(ui)
            .response
    }
}
