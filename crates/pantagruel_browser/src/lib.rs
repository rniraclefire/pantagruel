mod banner;

#[derive(Default)]
pub struct Browser {}

impl Browser {
    pub fn show(&mut self, ctx: &egui::Context) {
        banner::show(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(ctx.style().visuals.window_fill))
            .show(ctx, |ui| {
                ui.label("WIP");
            });
    }
}
