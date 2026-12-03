use egui::text::LayoutJob;

pub use egui_phosphor::regular::*;

const FILL_FAMILY: &str = "phosphor-fill";
const REGULAR_FAMILY: &str = "phosphor-regular";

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

pub fn fill(icon: &str) -> egui::RichText {
    egui::RichText::new(icon).family(egui::FontFamily::Name(FILL_FAMILY.into()))
}

pub fn regular(icon: &str) -> egui::RichText {
    egui::RichText::new(icon).family(egui::FontFamily::Name(REGULAR_FAMILY.into()))
}

pub fn with_text(
    ui: &egui::Ui,
    icon: egui::RichText,
    text: impl Into<egui::RichText>,
) -> LayoutJob {
    let style = ui.style();
    let mut job = LayoutJob::default();
    for part in [icon, egui::RichText::new(" "), text.into()] {
        part.append_to(
            &mut job,
            style,
            egui::FontSelection::Default,
            egui::Align::Center,
        );
    }
    job
}

pub fn regular_text(ui: &egui::Ui, icon: &str, text: impl Into<egui::RichText>) -> LayoutJob {
    with_text(ui, regular(icon), text)
}

pub fn fill_text(ui: &egui::Ui, icon: &str, text: impl Into<egui::RichText>) -> LayoutJob {
    with_text(ui, fill(icon), text)
}
