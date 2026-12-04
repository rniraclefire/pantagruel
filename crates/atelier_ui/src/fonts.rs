use std::sync::Arc;

use crate::icons;

pub fn fonts() -> egui::FontDefinitions {
    let mut fonts = egui::FontDefinitions::default();
    let egui::FontDefinitions {
        font_data,
        families,
    } = &mut fonts;

    let mut register = |name: &str, family: egui::FontFamily, data: &'static [u8]| {
        font_data.insert(name.to_owned(), Arc::new(egui::FontData::from_static(data)));
        families
            .entry(family)
            .or_default()
            .insert(0, name.to_owned());
    };

    register(
        "Katagami Text",
        egui::FontFamily::Proportional,
        include_bytes!("../assets/fonts/KatagamiText.ttf"),
    );

    register(
        "Katagami Mono",
        egui::FontFamily::Monospace,
        include_bytes!("../assets/fonts/KatagamiMono.ttf"),
    );

    icons::add_fonts(&mut fonts);

    fonts
}

pub fn install(ctx: &egui::Context) {
    ctx.set_fonts(fonts());
}
