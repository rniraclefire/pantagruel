use atelier_ui::theme::Theme;

use crate::panels::{
    explorer::Explorer, output::Output, properties::Properties, viewport::Viewport,
};

pub mod explorer;
pub mod output;
pub mod properties;
pub mod viewport;

pub enum Pane {
    Explorer,
    Output,
    Properties,
    Viewport,
}

pub type PanelTree = egui_tiles::Tree<Pane>;

#[derive(Default)]
pub struct Panels {
    pub explorer: Explorer,
    pub output: Output,
    pub properties: Properties,
    pub viewport: Viewport,
}

pub struct PanelBehavior<'a> {
    pub panels: &'a mut Panels,
    pub theme: Theme,
}

impl<'a> egui_tiles::Behavior<Pane> for PanelBehavior<'a> {
    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        tile_id: egui_tiles::TileId,
        pane: &mut Pane,
    ) -> egui_tiles::UiResponse {
        egui_tiles::UiResponse::None
    }

    fn tab_title_for_pane(&mut self, pane: &Pane) -> egui::WidgetText {
        match pane {
            Pane::Explorer => "Explorer",
            Pane::Output => "Output",
            Pane::Properties => "Properties",
            Pane::Viewport => "Viewport",
        }
        .into()
    }

    fn simplification_options(&self) -> egui_tiles::SimplificationOptions {
        egui_tiles::SimplificationOptions {
            all_panes_must_have_tabs: true,
            ..Default::default()
        }
    }

    fn tab_outline_stroke(
        &self,
        _visuals: &egui::Visuals,
        _tiles: &egui_tiles::Tiles<Pane>,
        _tile_id: egui_tiles::TileId,
        _state: &egui_tiles::TabState,
    ) -> egui::Stroke {
        egui::Stroke::NONE
    }

    fn gap_width(&self, _: &egui::Style) -> f32 {
        self.theme.divider_width
    }
}

pub fn default_tree() -> PanelTree {
    let mut tiles: egui_tiles::Tiles<Pane> = egui_tiles::Tiles::default();

    let explorer = tiles.insert_pane(Pane::Explorer);
    let output = tiles.insert_pane(Pane::Output);
    let properties = tiles.insert_pane(Pane::Properties);
    let viewport = tiles.insert_pane(Pane::Viewport);

    let side = tiles.insert_container(egui_tiles::Linear::new_binary(
        egui_tiles::LinearDir::Vertical,
        [explorer, properties],
        1.0 / 2.0,
    ));

    let main = tiles.insert_container(egui_tiles::Linear::new_binary(
        egui_tiles::LinearDir::Vertical,
        [viewport, output],
        2.0 / 3.0,
    ));

    let root = tiles.insert_container(egui_tiles::Linear::new_binary(
        egui_tiles::LinearDir::Horizontal,
        [side, main],
        1.0 / 3.0,
    ));

    egui_tiles::Tree::new("root", root, tiles)
}
