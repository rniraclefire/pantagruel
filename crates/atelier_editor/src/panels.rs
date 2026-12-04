use atelier_ui::theme::Theme;

use crate::{
    Editor,
    panels::{explorer::Explorer, output::Output, properties::Properties, viewport::Viewport},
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
    pub editor: &'a mut Editor,
    pub panels: &'a mut Panels,
    pub theme: Theme,
}

pub fn flatten_tabs(tiles: &mut egui_tiles::Tiles<Pane>) {
    let ids: Vec<_> = tiles.tile_ids().collect();

    for id in ids {
        let Some(egui_tiles::Tile::Container(egui_tiles::Container::Tabs(tabs))) = tiles.get(id)
        else {
            continue;
        };

        let mut children = Vec::with_capacity(tabs.children.len());
        let mut nested = Vec::new();

        for &child in &tabs.children {
            match tiles.get(child) {
                Some(egui_tiles::Tile::Container(egui_tiles::Container::Tabs(inner))) => {
                    children.extend(inner.children.iter().copied());
                    nested.push(child);
                }
                _ => children.push(child),
            }
        }

        if nested.is_empty() {
            continue;
        }

        for child in nested {
            tiles.remove(child);
        }

        if let Some(egui_tiles::Tile::Container(egui_tiles::Container::Tabs(tabs))) =
            tiles.get_mut(id)
        {
            if tabs
                .active
                .is_some_and(|active| !children.contains(&active))
            {
                tabs.active = children.first().copied();
            }
            tabs.children = children;
        }
    }
}

impl<'a> egui_tiles::Behavior<Pane> for PanelBehavior<'a> {
    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        _: egui_tiles::TileId,
        pane: &mut Pane,
    ) -> egui_tiles::UiResponse {
        match pane {
            Pane::Explorer => self.panels.explorer.show(ui, self.editor),
            Pane::Properties => self.panels.properties.show(ui, self.editor),
            _ => {}
        };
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
