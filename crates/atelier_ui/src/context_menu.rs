use crate::theme::Theme;

#[derive(Default)]
pub struct ContextMenu;

impl ContextMenu {
    pub fn show(self, response: &egui::Response, add_contents: impl FnOnce(&mut egui::Ui)) {
        egui::Popup::context_menu(response).show(|ui| Self::contents(ui, add_contents));
    }

    pub fn show_on_click(
        self,
        response: &egui::Response,
        add_contents: impl FnOnce(&mut egui::Ui),
    ) {
        egui::Popup::menu(response).show(|ui| Self::contents(ui, add_contents));
    }

    fn contents(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
        ui.spacing_mut().button_padding.x = Theme::of(ui).spacing;
        ui.spacing_mut().item_spacing.y = 0.0;
        add_contents(ui);
    }
}
