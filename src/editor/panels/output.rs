use crate::{
    editor::dock::{Panel, PanelContext},
    logging,
    widgets::layout::toolbar,
};

#[derive(Default)]
pub struct Output {}

impl Panel for Output {
    fn title(&self) -> egui::WidgetText {
        "Output".into()
    }

    fn ui(&mut self, ctx: &mut PanelContext<'_>) {
        let ui = &mut *ctx.ui;
        ui.spacing_mut().item_spacing.y = 0.0;

        toolbar(ui, |ui| {
            if ui.button("Clear").clicked() {
                logging::clear();
            }
        });

        let visuals = ui.visuals().clone();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .stick_to_bottom(true)
            .show(ui, |ui| {
                logging::with_entries(|entries| {
                    for entry in entries {
                        let color = match entry.level {
                            log::Level::Error => visuals.error_fg_color,
                            log::Level::Warn => visuals.warn_fg_color,
                            _ => visuals.text_color(),
                        };
                        let text = egui::RichText::new(&entry.message).color(color);
                        ui.label(text).on_hover_text(&entry.target);
                    }
                });
            });
    }
}
