use prometheus_ui::button::Button;
use prometheus_ui::icons;
use prometheus_ui::theme::Theme;
use std::path::PathBuf;
use std::time::SystemTime;

#[derive(Clone, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct RecentPlace {
    pub path: PathBuf,
    pub name: String,
    pub modified: SystemTime,
    pub pinned: bool,
    pub thumbnail: Option<PathBuf>,
    #[serde(default)]
    pub size: Option<u64>,
}

impl RecentPlace {
    pub fn matches(&self, query: &str) -> bool {
        query.is_empty()
            || self.name.to_lowercase().contains(query)
            || self.path.to_string_lossy().to_lowercase().contains(query)
    }

    pub fn content_height(ui: &egui::Ui) -> f32 {
        ui.text_style_height(&egui::TextStyle::Body) * 2.0
    }

    pub fn frame_height(ui: &egui::Ui) -> f32 {
        Self::content_height(ui) + 2.0 * Theme::of(ui).spacing
    }

    pub fn read_size(path: &std::path::Path) -> Option<u64> {
        std::fs::metadata(path)
            .ok()
            .filter(|m| m.is_file())
            .map(|m| m.len())
    }

    fn format_size(bytes: u64) -> String {
        const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
        if bytes < 1024 {
            return format!("{bytes} B");
        }
        let mut size = bytes as f64;
        let mut unit = 0;
        while size >= 1024.0 && unit < UNITS.len() - 1 {
            size /= 1024.0;
            unit += 1;
        }
        format!("{size:.1} {}", UNITS[unit])
    }

    fn size_text(&self) -> Option<String> {
        self.size.map(Self::format_size)
    }

    fn text_width(ui: &egui::Ui, text: String) -> f32 {
        egui::WidgetText::from(text)
            .into_galley(
                ui,
                Some(egui::TextWrapMode::Extend),
                f32::INFINITY,
                egui::TextStyle::Body,
            )
            .size()
            .x
    }

    fn modified_text(&self, time: &timeago::Formatter) -> Option<String> {
        let since = SystemTime::now().duration_since(self.modified).ok()?;
        Some(if since.as_secs() <= 60 {
            "Just now".into()
        } else {
            time.convert(since)
        })
    }

    fn show_thumbnail(&self, ui: &mut egui::Ui, size: f32) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());

        if ui.is_rect_visible(rect) {
            let theme = Theme::of(ui);
            let visuals = ui.visuals();
            ui.painter().rect(
                rect,
                theme.corner_radius(),
                visuals.extreme_bg_color,
                visuals.widgets.noninteractive.bg_stroke,
                egui::StrokeKind::Inside,
            );
        }

        response
    }

    pub fn column_widths(places: &[Self], ui: &egui::Ui, time: &timeago::Formatter) -> (f32, f32) {
        places.iter().fold((0.0, 0.0), |(modified, size), place| {
            (
                place
                    .modified_text(time)
                    .map_or(modified, |text| modified.max(Self::text_width(ui, text))),
                place
                    .size_text()
                    .map_or(size, |text| size.max(Self::text_width(ui, text))),
            )
        })
    }

    pub fn show(
        &self,
        ui: &mut egui::Ui,
        time: &timeago::Formatter,
        (modified_width, size_width): (f32, f32),
    ) -> egui::Response {
        let theme = Theme::of(ui);
        let (rect, response) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), Self::frame_height(ui)),
            egui::Sense::click(),
        );

        if ui.rect_contains_pointer(rect) {
            ui.painter()
                .rect_filled(rect, theme.corner_radius(), theme.colors.surface());
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }

        let mut ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink2(egui::vec2(theme.spacing, 0.0)))
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
        );
        ui.style_mut().interaction.selectable_labels = false;
        ui.spacing_mut().item_spacing.x = theme.spacing;
        let height = Self::content_height(&ui);

        ui.allocate_ui_with_layout(
            egui::vec2(size_width, height),
            egui::Layout::right_to_left(egui::Align::Center),
            |ui| {
                ui.set_min_width(size_width);
                if let Some(text) = self.size_text() {
                    ui.weak(text);
                }
            },
        );

        ui.allocate_ui_with_layout(
            egui::vec2(modified_width, height),
            egui::Layout::left_to_right(egui::Align::Center),
            |ui| {
                ui.set_min_width(modified_width);
                if let Some(text) = self.modified_text(time) {
                    ui.weak(text);
                }
            },
        );

        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            self.show_thumbnail(ui, height);
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), height),
                egui::Layout::top_down(egui::Align::LEFT),
                |ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.add(egui::Label::new(&self.name).truncate());
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(self.path.display().to_string()).weak(),
                        )
                        .truncate(),
                    );
                },
            );
        });

        response
    }
}
