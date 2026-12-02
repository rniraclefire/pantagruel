pub fn show(ui: &mut egui::Ui) {
    let stable_dt = ui.input(|i| i.stable_dt);
    let fps = (1.0 / stable_dt).floor();
    ui.label(format!("FPS {fps}"));
}
