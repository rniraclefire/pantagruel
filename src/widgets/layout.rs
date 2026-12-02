use crate::theme::Theme;

pub fn toolbar(ui: &mut egui::Ui, add_contents: impl FnOnce(&mut egui::Ui)) {
    let height = Theme::of(ui).toolbar_height;
    let pad_x = ui.spacing().menu_margin.left;

    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::new()
            .inner_margin(egui::Margin::symmetric(pad_x, 0))
            .show(ui, |ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), height),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.set_min_height(height);
                        add_contents(ui);
                    },
                );
            });
        ui.add(egui::Separator::default().spacing(0.0));
    });
}

pub fn toolbar_separator(ui: &mut egui::Ui) {
    ui.add(egui::Separator::default().vertical().spacing(0.0));
}
