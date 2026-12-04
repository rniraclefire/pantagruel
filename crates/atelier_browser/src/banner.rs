use atelier_ui::cover_image::CoverImage;

const BANNER_CAPTION: &str = "'Citadel of Windblown Abyss' by Miantoz1980";
const BANNER_CAPTION_URL: &str = "https://www.roblox.com/games/98711678607105/";

const BACKGROUND: egui::ImageSource<'static> = egui::include_image!("../assets/background.png");
const WORDMARK: egui::ImageSource<'static> = egui::include_image!("../assets/wordmark.png");

pub fn ui(ctx: &egui::Context) {
    egui::TopBottomPanel::top("browser_banner")
        .frame(egui::Frame::NONE)
        .frame(egui::Frame::NONE)
        .show(ctx, |ui| {
            let banner =
                ui.add(CoverImage::new(BACKGROUND, 120.0).align(egui::Align2::CENTER_CENTER));

            let wordmark = egui::Image::new(WORDMARK).max_height(72.0);
            if let Some(size) = wordmark.load_and_calc_size(ui, banner.rect.size()) {
                ui.put(
                    egui::Rect::from_center_size(banner.rect.center(), size),
                    wordmark,
                );
            }

            let mut overlay_ui = ui.new_child(
                egui::UiBuilder::default()
                    .max_rect(banner.rect)
                    .layout(egui::Layout::bottom_up(egui::Align::Max)),
            );

            overlay_ui.visuals_mut().hyperlink_color = egui::Color32::from_white_alpha(64);

            egui::Frame::new()
                .inner_margin(ui.spacing().window_margin)
                .show(&mut overlay_ui, |ui| {
                    ui.hyperlink_to(BANNER_CAPTION, BANNER_CAPTION_URL);
                });
        });
}
