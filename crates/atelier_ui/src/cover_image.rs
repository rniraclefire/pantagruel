pub struct CoverImage<'a> {
    source: egui::ImageSource<'a>,
    height: f32,
    align: egui::Align2,
}

impl<'a> CoverImage<'a> {
    pub fn new(source: impl Into<egui::ImageSource<'a>>, height: f32) -> Self {
        Self {
            source: source.into(),
            height,
            align: egui::Align2::CENTER_CENTER,
        }
    }

    pub fn align(mut self, align: egui::Align2) -> Self {
        self.align = align;
        self
    }
}

impl egui::Widget for CoverImage<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let target = egui::vec2(ui.available_width(), self.height);
        let image = egui::Image::new(self.source);

        let uv = image
            .load_for_size(ui.ctx(), target)
            .ok()
            .and_then(|poll| poll.size())
            .map_or(
                egui::Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
                |size| {
                    let scale = (target.x / size.x).max(target.y / size.y);
                    let visible = (target / (size * scale)).min(egui::Vec2::splat(1.0));
                    let slack = egui::Vec2::splat(1.0) - visible;
                    let min = egui::vec2(
                        slack.x * self.align.x().to_factor(),
                        slack.y * self.align.y().to_factor(),
                    );
                    egui::Rect::from_min_size(min.to_pos2(), visible)
                },
            );

        ui.add(
            image
                .uv(uv)
                .maintain_aspect_ratio(false)
                .fit_to_exact_size(target)
                .show_loading_spinner(true),
        )
    }
}
