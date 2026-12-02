use std::path::PathBuf;

use log::error;

use crate::{
    theme::Theme,
    widgets::{
        layout::{toolbar, toolbar_separator},
        text_field::text_field,
    },
};

pub static TEMPLATE: &[u8] = include_bytes!("../assets/template.rbxl");

#[derive(Debug, Default, PartialEq)]
pub enum Sort {
    #[default]
    Modified,
    Name,
    Path,
}

#[derive(Debug, Default, PartialEq)]
pub enum View {
    #[default]
    List,
    Grid,
}

#[derive(Default)]
pub struct Browser {
    pub search: String,
    pub sort: Sort,
    pub view: View,
}

impl Browser {
    pub fn show(&mut self, ctx: &egui::Context) -> Option<PathBuf> {
        let mut open: Option<PathBuf> = None;
        let style = ctx.style();
        let frame = egui::Frame::new().fill(style.visuals.panel_fill);

        egui::TopBottomPanel::top("browser_banner")
            .frame(frame)
            .show(ctx, |ui| {
                let banner = ui.add(
                    egui::Image::new(egui::include_image!("../assets/banner.png"))
                        .fit_to_exact_size(egui::vec2(ui.available_width(), 180.0))
                        .show_loading_spinner(true),
                );

                let mut overlay = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(banner.rect)
                        .layout(egui::Layout::right_to_left(egui::Align::Max)),
                );

                overlay.visuals_mut().hyperlink_color = egui::Color32::from_white_alpha(120);

                egui::Frame::new()
                    .inner_margin(ui.spacing().window_margin)
                    .show(&mut overlay, |ui| {
                        ui.hyperlink_to(
                            "From 'Tower of Complexity and Volatility'",
                            "https://www.roblox.com/games/18276078701/",
                        );
                    });
            });

        egui::CentralPanel::default().frame(frame).show(ctx, |ui| {
            toolbar(ui, |ui| {
                if ui.button("New Place").clicked() {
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

                if ui.button("Open Place").clicked() {
                    open = rfd::FileDialog::default()
                        .add_filter("Roblox Place", &["rbxl"])
                        .pick_file()
                }

                text_field(ui, &mut self.search)
                    .hint_text("Search places")
                    .show(ui);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    egui::ComboBox::from_id_salt("browser_sort")
                        .selected_text(format!("{:?}", self.sort))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.sort, Sort::Modified, "Modified");
                            ui.selectable_value(&mut self.sort, Sort::Name, "Name");
                            ui.selectable_value(&mut self.sort, Sort::Path, "Path");
                        });

                    ui.label("Sort by");

                    egui::ComboBox::from_id_salt("browser_view")
                        .selected_text(format!("{:?}", self.view))
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut self.view, View::List, "List");
                            ui.selectable_value(&mut self.view, View::Grid, "Grid");
                        });

                    ui.label("View by");
                });
            });
        });

        open
    }
}
