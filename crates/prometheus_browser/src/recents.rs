use std::{path::PathBuf, time::SystemTime};

use prometheus_ui::{button::Button, icons, text_field::TextField, theme::Theme};

use crate::sort::Sort;

#[derive(Clone, serde::Serialize, serde::Deserialize)]
pub struct RecentPlace {
    pub path: PathBuf,
    pub name: String,
    pub created: SystemTime,
    pub modified: SystemTime,
    pub pinned: bool,
    pub thumbnail: Option<PathBuf>,
}

#[derive(Default, serde::Serialize, serde::Deserialize)]
pub struct Recents {
    places: Vec<RecentPlace>,
}

impl Recents {
    const KEY: &str = "recents";
    const LIMIT: usize = 50;

    pub fn load(storage: Option<&dyn eframe::Storage>) -> Self {
        storage
            .and_then(|storage| eframe::get_value(storage, Self::KEY))
            .unwrap_or_default()
    }

    pub fn save(&self, storage: &mut dyn eframe::Storage) {
        eframe::set_value(storage, Self::KEY, self);
    }

    pub fn places(&self) -> &[RecentPlace] {
        &self.places
    }

    pub fn get_mut(&mut self, path: &std::path::Path) -> Option<&mut RecentPlace> {
        self.places.iter_mut().find(|place| place.path == path)
    }

    pub fn opened(&mut self, path: PathBuf, name: String) {
        let now = SystemTime::now();
        let place = match self.places.iter().position(|place| place.path == path) {
            Some(index) => {
                let mut place = self.places.remove(index);
                place.name = name;
                place.modified = now;
                place
            }

            None => RecentPlace {
                path,
                name,
                created: now,
                modified: now,
                pinned: false,
                thumbnail: None,
            },
        };

        self.places.insert(0, place);

        let mut unpinned = 0;
        self.places.retain(|place| {
            if place.pinned {
                return true;
            }
            unpinned += 1;
            unpinned <= Self::LIMIT
        });
    }

    pub fn remove(&mut self, path: &std::path::Path) {
        self.places.retain(|place| place.path != path);
    }

    pub fn prune_missing(&mut self) {
        self.places.retain(|place| place.path.exists());
    }
}

#[derive(Default)]
pub struct RecentsView {
    search: String,
    sort: Option<Sort>,
    time: timeago::Formatter,
}

impl RecentsView {
    pub fn search(&mut self) -> TextField<'_> {
        TextField::new(&mut self.search).hint("Search recent places")
    }

    fn place_content_height(ui: &egui::Ui) -> f32 {
        ui.text_style_height(&egui::TextStyle::Body) * 2.0
        // + ui.text_style_height(&egui::TextStyle::Small)
        // + Theme::of(ui).spacing
    }

    fn place_height(ui: &egui::Ui) -> f32 {
        Self::place_content_height(ui) + 2.0 * Theme::of(ui).spacing
    }

    fn since_timestamp(&self, ui: &mut egui::Ui, timestamp: SystemTime) {
        let now = SystemTime::now();
        if let Ok(since) = now.duration_since(timestamp) {
            ui.weak(if since.as_secs() <= 60 {
                "Just now".into()
            } else {
                self.time.convert(since)
            });
        };
    }

    fn show_place(&self, place: &RecentPlace, row: &mut egui_extras::TableRow) -> egui::Response {
        let mut background = None;
        let mut last = egui::Rect::NOTHING;

        row.col(|ui| {
            let theme = Theme::of(ui);

            background = Some((
                ui.painter().clone(),
                ui.painter().add(egui::Shape::Noop),
                ui.max_rect(),
            ));

            ui.add_space(theme.spacing);
            if ui.add(Button::icon(icons::PUSH_PIN)).clicked() {}

            // theme
            //     .frame()
            //     .fill(theme.colors.sunken())
            //     .outer_margin(theme.spacing)
            // 	.sho
            //     .show(ui, |_| {});
        });

        row.col(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), Self::place_content_height(ui)),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(place.name.clone());
                    ui.weak(place.path.display().to_string());
                },
            );
        });

        row.col(|ui| self.since_timestamp(ui, place.modified));
        row.col(|ui| self.since_timestamp(ui, place.created));

        row.col(|ui| {
            let theme = Theme::of(ui);
            if ui.add(Button::icon(icons::DOTS_THREE)).clicked() {
                // ...
            };
            last = ui.max_rect();
            ui.add_space(theme.spacing / 2.0);
        });

        let response = row.response();

        if let Some((painter, index, first)) = background {
            let theme = Theme::of_ctx(&response.ctx);
            let rect = first.union(last);
            let hovered = response.ctx.rect_contains_pointer(painter.layer_id(), rect);

            let fill = if hovered {
                theme.colors.surface()
            } else {
                egui::Color32::TRANSPARENT
            };

            painter.set(
                index,
                egui::epaint::RectShape::filled(rect, theme.corner_radius(), fill),
            );

            if hovered {
                response.ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
        }

        response
    }

    fn ui_sort_toggle(
        &mut self,
        ui: &mut egui::Ui,
        sort: Sort,
        label: impl Into<egui::WidgetText>,
    ) {
        if ui.add(Button::icon_text(icons::CARET_UP, label)).clicked() {}
    }

    pub fn show(&mut self, ctx: &egui::Context, recents: &mut Recents) -> Option<PathBuf> {
        let mut open = None;
        let theme = Theme::of_ctx(ctx);

        egui::CentralPanel::default()
            .frame(theme.frame())
            .show(ctx, |ui| {
                ui.visuals_mut().widgets.hovered.bg_fill = egui::Color32::TRANSPARENT;

                let height = Self::place_height(ui);
                egui_extras::TableBuilder::new(ui)
                    .sense(egui::Sense::click())
                    .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                    .column(egui_extras::Column::auto())
                    .column(egui_extras::Column::remainder().clip(true))
                    .column(egui_extras::Column::remainder())
                    .column(egui_extras::Column::remainder())
                    .column(egui_extras::Column::auto())
                    .header(theme.control_height, |mut row| {
                        row.col(|_| {});
                        row.col(|ui| self.ui_sort_toggle(ui, Sort::Name, "Name"));
                        row.col(|ui| self.ui_sort_toggle(ui, Sort::Modified, "Modified"));
                        row.col(|ui| self.ui_sort_toggle(ui, Sort::Created, "Created"));
                        row.col(|_| {});
                    })
                    .body(|body| {
                        body.rows(height, recents.places.len(), |mut row| {
                            let place = &recents.places[row.index()];
                            if self.show_place(place, &mut row).double_clicked() {
                                open = Some(place.path.clone())
                            };
                        });
                    });
            });

        open
    }
}
