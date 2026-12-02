use crate::sort::Sort;
use log::error;
use pantagruel_ui::{button::Button, icons, text_field::TextField, theme::Theme, toolbar::Toolbar};
use std::path::PathBuf;

pub mod banner;
pub mod sort;

const TEMPLATE: &[u8] = include_bytes!("../assets/template.rbxl");

#[derive(Default)]
pub struct Browser {
    sort: Sort,
    search: String,
}

impl Browser {
    pub fn ui(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let mut open = None;
        let theme = Theme::of_ctx(ctx);

        banner::ui(ctx);

        egui::TopBottomPanel::top("browser_toolbar")
            .frame(egui::Frame::new().fill(theme.colors.background))
            .show_separator_line(false)
            .show(ctx, |ui| {
                Toolbar::show(ui, |ui| {
                    if ui.add(Button::icon_text(icons::PLUS, "Create")).clicked() {
                        open = rfd::FileDialog::default()
                            .add_filter("Roblox Place", &["rbxl"])
                            .save_file()
                            .map(|mut path| {
                                if path.extension().is_none() {
                                    path.set_extension("rbxl");
                                }
                                path
                            })
                            .and_then(|path| match std::fs::write(&path, TEMPLATE) {
                                Ok(_) => Some(path),
                                Err(err) => {
                                    error!("failed to save {:?}: {}", path, err);
                                    None
                                }
                            });
                    }

                    if ui.add(Button::icon_text(icons::FOLDER, "Import")).clicked() {
                        open = rfd::FileDialog::default()
                            .add_filter("Roblox Place", &["rbxl"])
                            .pick_file();
                    }

                    ui.add(TextField::new(&mut self.search).hint("Search places"));

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        self.sort.show(ui, "Sort");
                    });
                });
            });

        egui::CentralPanel::default()
            .frame(theme.frame())
            .show(ctx, |_| {
                // WIP
            });

        open
    }
}
