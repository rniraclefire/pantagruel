use crate::Editor;

pub struct TitleBar;

impl TitleBar {
    pub fn show(ui: &mut egui::Ui, editor: &mut Editor) {
        ui.horizontal(|ui| {
            let fps = (1.0 / ui.input(|input| input.stable_dt)).round();
            ui.weak(format!("FPS {fps}"));
        });
    }
}
