use atelier_ui::theme::Theme;

use crate::{Editor, chrome::title_bar::TitleBar};

pub mod ribbon;
pub mod status_bar;
pub mod title_bar;

pub struct Chrome;

impl Chrome {
    pub fn show(ctx: &egui::Context, editor: &mut Editor) {
        let theme = Theme::of_ctx(ctx);

        egui::TopBottomPanel::bottom("editor_status_bar")
            .frame(theme.frame())
            .show(ctx, |ui| TitleBar::show(ui, editor));
    }
}
