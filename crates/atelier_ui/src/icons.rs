pub use egui_phosphor::regular::*;

const FILL_FAMILY: &str = "phosphor-fill";
const REGULAR_FAMILY: &str = "phosphor-regular";

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum Style {
    #[default]
    Regular,
    Fill,
}

impl Style {
    fn family(self) -> egui::FontFamily {
        let name = match self {
            Self::Regular => REGULAR_FAMILY,
            Self::Fill => FILL_FAMILY,
        };
        egui::FontFamily::Name(name.into())
    }
}

pub fn styled(icon: &str, style: Style) -> egui::RichText {
    egui::RichText::new(icon).family(style.family())
}

pub fn fill(icon: &str) -> egui::RichText {
    styled(icon, Style::Fill)
}

pub fn regular(icon: &str) -> egui::RichText {
    styled(icon, Style::Regular)
}

pub fn add_fonts(fonts: &mut egui::FontDefinitions) {
    for (name, variant) in [
        (FILL_FAMILY, egui_phosphor::Variant::Fill),
        (REGULAR_FAMILY, egui_phosphor::Variant::Regular),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), variant.font_data().into());
        fonts
            .families
            .insert(egui::FontFamily::Name(name.into()), vec![name.to_owned()]);
    }
}
