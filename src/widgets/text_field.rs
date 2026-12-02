use crate::theme::Theme;

pub fn text_field<'t>(ui: &egui::Ui, text: &'t mut dyn egui::TextBuffer) -> egui::TextEdit<'t> {
    let theme = Theme::of(ui);
    egui::TextEdit::singleline(text)
        .min_size(egui::vec2(0.0, theme.control_height))
        .margin(theme.text_margin())
}
