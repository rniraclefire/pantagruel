const BANNER: egui::ImageSource<'static> = egui::include_image!("../assets/banner.png");
const BANNER_SOURCE_TITLE: &str = "From 'Tower of Complexity and Volatility'";
const BANNER_SOURCE_SUBTITLE: &str = "by Miantoz1980, godmothersfir_e, ConfirmedIlluminatix";
const BANNER_SOURCE_URL: &str = "https://www.roblox.com/games/18276078701/";

pub fn show(ctx: &egui::Context) {
    egui::TopBottomPanel::top("browser_banner")
        .frame(egui::Frame::new())
        .show(ctx, |ui| {
            let banner = ui.add(
                egui::Image::new(BANNER)
                    .fit_to_exact_size(egui::vec2(ui.available_width(), 180.0))
                    .show_loading_spinner(true),
            );

            let mut overlay_ui = ui.new_child(
                egui::UiBuilder::default()
                    .max_rect(banner.rect)
                    .layout(egui::Layout::bottom_up(egui::Align::Max)),
            );

            overlay_ui.visuals_mut().override_text_color =
                Some(egui::Color32::from_white_alpha(128));

            let overlay = egui::Frame::new()
                .inner_margin(ui.spacing().window_margin)
                .show(&mut overlay_ui, |ui| {
                    ui.small(BANNER_SOURCE_SUBTITLE);
                    ui.label(BANNER_SOURCE_TITLE);
                });

            let response = overlay.response.interact(egui::Sense::click());
            if response.hovered() {
                ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
            }
            if response.clicked() {
                ctx.open_url(egui::OpenUrl::new_tab(BANNER_SOURCE_URL));
            }
        });
}
