use crate::{icons, theme::Theme};

#[derive(Default)]
pub struct Button<'a> {
    atoms: egui::Atoms<'a>,
    square: bool,
    selected: bool,
    ghost: bool,
}

impl<'a> Button<'a> {
    pub fn text(text: impl Into<egui::WidgetText>) -> Self {
        let text: egui::WidgetText = text.into();
        Self {
            atoms: egui::Atoms::new(text),
            ..Default::default()
        }
    }

    pub fn icon(icon: &str) -> Self {
        Self {
            atoms: egui::Atoms::new(icons::regular(icon)),
            square: true,
            ..Default::default()
        }
    }

    pub fn icon_text(icon: &str, text: impl Into<egui::WidgetText>) -> Self {
        let text: egui::WidgetText = text.into();
        Self {
            atoms: egui::Atoms::new((icons::regular(icon), text)),
            ..Default::default()
        }
    }

    pub fn ghost(mut self) -> Self {
        self.ghost = true;
        self
    }

    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }
}

impl egui::Widget for Button<'_> {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let height = Theme::of(ui).control_height;
        let min_size = if self.square {
            egui::Vec2::splat(height)
        } else {
            egui::vec2(0.0, height)
        };

        ui.add(
            egui::Button::new(self.atoms)
                .min_size(min_size)
                .selected(self.selected)
                .frame_when_inactive(!self.ghost),
        )
    }
}
