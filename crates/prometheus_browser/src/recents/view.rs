use crate::{
    recents::{Recents, place::RecentPlace},
    sort::Sort,
};
use prometheus_ui::{button::Button, text_field::TextField, theme::Theme};
use std::path::PathBuf;

enum Action {
    Open,
    TogglePin,
    Remove,
}

#[derive(Default)]
pub struct RecentsView {
    pub search: String,
    pub sort: Sort,
    pub time: timeago::Formatter,
}

impl RecentsView {
    pub fn search(&mut self) -> TextField<'_> {
        TextField::new(&mut self.search).hint("Search recent places")
    }

    fn show_header(ui: &mut egui::Ui, title: &str) {
        ui.weak(title);
        ui.add_space(Theme::of(ui).spacing / 2.0);
    }

    fn show_section(
        &self,
        ui: &mut egui::Ui,
        places: &[&RecentPlace],
        widths: (f32, f32),
    ) -> Option<(Action, PathBuf)> {
        let mut action = None;

        for place in places {
            let response = place.show(ui, &self.time, widths);

            if response.double_clicked() {
                action = Some((Action::Open, place.path.clone()));
            }

            response.context_menu(|ui| {
                ui.spacing_mut().button_padding.x = Theme::of(ui).spacing;

                if ui.add(Button::text("Open")).clicked() {
                    action = Some((Action::Open, place.path.clone()));
                }

                if ui.add(Button::text("Copy Path")).clicked() {
                    ui.ctx().copy_text(place.path.display().to_string());
                }

                if ui
                    .add(Button::text(if place.pinned { "Unpin" } else { "Pin" }))
                    .clicked()
                {
                    action = Some((Action::TogglePin, place.path.clone()));
                }

                if ui.add(Button::text("Remove from Recents")).clicked() {
                    action = Some((Action::Remove, place.path.clone()));
                }
            });
        }

        action
    }

    pub fn show(&mut self, ctx: &egui::Context, recents: &mut Recents) -> Option<PathBuf> {
        let theme = Theme::of_ctx(ctx);
        let mut action = None;

        let query = self.search.trim().to_lowercase();
        let mut places: Vec<&RecentPlace> = recents
            .places
            .iter()
            .filter(|place| place.matches(&query))
            .collect();
        places.sort_by(|a, b| self.sort.compare(a, b));
        let (pinned, unpinned): (Vec<_>, Vec<_>) =
            places.into_iter().partition(|place| place.pinned);

        egui::CentralPanel::default()
            .frame(theme.frame())
            .show(ctx, |ui| {
                let widths = RecentPlace::column_widths(&recents.places, ui, &self.time);

                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;

                    if !pinned.is_empty() {
                        Self::show_header(ui, "Pinned");
                        action = self.show_section(ui, &pinned, widths);
                        ui.add_space(theme.spacing);
                        Self::show_header(ui, "Recent");
                    }

                    if let Some(unpinned_action) = self.show_section(ui, &unpinned, widths) {
                        action = Some(unpinned_action);
                    }
                });
            });

        match action? {
            (Action::Open, path) => Some(path),
            (Action::TogglePin, path) => {
                if let Some(place) = recents.get_mut(&path) {
                    place.pinned = !place.pinned;
                }
                None
            }
            (Action::Remove, path) => {
                recents.remove(&path);
                None
            }
        }
    }
}
