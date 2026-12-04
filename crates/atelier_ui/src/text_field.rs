use crate::theme::Theme;

pub struct TextField<'a> {
    text: &'a mut String,
    hint: egui::WidgetText,
    min_width: f32,
}

impl<'a> TextField<'a> {
    pub fn new(text: &'a mut String) -> Self {
        Self {
            text,
            hint: egui::WidgetText::default(),
            min_width: 0.0,
        }
    }

    pub fn hint(mut self, hint_text: impl Into<egui::WidgetText>) -> Self {
        self.hint = hint_text.into();
        self
    }

    pub fn min_width(mut self, min_width: f32) -> Self {
        self.min_width = min_width;
        self
    }
}

impl<'a> egui::Widget for TextField<'a> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = Theme::of(ui);
        egui::TextEdit::singleline(self.text)
            .hint_text(self.hint)
            .min_size(egui::vec2(self.min_width, theme.control_height))
            .vertical_align(egui::Align::Center)
            .margin(theme.interact_margin())
            .show(ui)
            .response
    }
}
