use crate::{
    panels::{PanelBehavior, PanelTree, Panels, default_tree},
    session::Session,
};
use atelier_place::Place;
use atelier_ui::theme::Theme;

pub mod history;
pub mod panels;
pub mod session;

pub struct Editor {
    pub session: Session,
    pub panels: Panels,
    pub panel_tree: PanelTree,
}

impl Editor {
    pub fn new(place: Place) -> Self {
        let session = Session { place };
        Self {
            session,
            panels: Panels::default(),
            panel_tree: default_tree(),
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        let theme = Theme::of_ctx(ctx);

        egui::CentralPanel::default()
            .frame(
                theme
                    .frame()
                    .inner_margin(egui::Margin::ZERO)
                    .outer_margin(egui::Margin::symmetric(0, theme.divider_margin())),
            )
            .show(ctx, |ui| {
                self.panel_tree.ui(
                    &mut PanelBehavior {
                        panels: &mut self.panels,
                        theme: Theme::of(ui),
                    },
                    ui,
                )
            });
    }
}
