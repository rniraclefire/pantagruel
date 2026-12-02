use std::fmt::Display;

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Sort {
    #[default]
    LastOpened,
    LastModified,
    Name,
}

impl Display for Sort {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LastModified => write!(f, "Last Modified"),
            Self::LastOpened => write!(f, "Last Opened"),
            Self::Name => write!(f, "Name"),
        }
    }
}

impl Sort {
    pub const ALL: [Self; 3] = [Self::LastModified, Self::LastOpened, Self::Name];

    pub fn show(&mut self, ui: &mut egui::Ui, label: impl Into<egui::WidgetText>) {
        egui::ComboBox::from_label(label)
            .selected_text(format!("{}", self))
            .show_ui(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                for value in Self::ALL {
                    ui.selectable_value(self, value, format!("{}", value));
                }
            });
    }
}
