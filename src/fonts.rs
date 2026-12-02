use std::sync::Arc;

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let faces: [(&str, &'static [u8], egui::FontFamily); 2] = [
        (
            "katagami-text",
            include_bytes!("../assets/fonts/KatagamiText[wght].ttf"),
            egui::FontFamily::Proportional,
        ),
        (
            "katagami-mono",
            include_bytes!("../assets/fonts/KatagamiMono[wght].ttf"),
            egui::FontFamily::Monospace,
        ),
    ];
    for (name, bytes, family) in faces {
        fonts.font_data.insert(
            name.to_owned(),
            Arc::new(egui::FontData::from_static(bytes)),
        );
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(0, name.to_owned());
    }
    ctx.set_fonts(fonts);
}
