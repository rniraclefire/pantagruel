use crate::{
    editor::{
        Session,
        panels::{Explorer, Output, Properties, Viewport},
        session::Outbox,
    },
    theme::Theme,
};

pub struct PanelContext<'a> {
    pub tile_id: egui_tiles::TileId,
    pub ui: &'a mut egui::Ui,
    pub session: &'a Session,
    pub outbox: &'a mut Outbox,
}

pub trait Panel {
    fn title(&self) -> egui::WidgetText;
    fn ui(&mut self, ctx: &mut PanelContext<'_>);
}

pub type BoxedPanel = Box<dyn Panel>;
pub type Dock = egui_tiles::Tree<BoxedPanel>;

pub struct DockBehavior<'a> {
    pub session: &'a Session,
    pub outbox: &'a mut Outbox,
    pub theme: &'a Theme,
}

impl<'a> egui_tiles::Behavior<BoxedPanel> for DockBehavior<'a> {
    fn tab_title_for_pane(&mut self, panel: &BoxedPanel) -> egui::WidgetText {
        panel.title()
    }

    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        tile_id: egui_tiles::TileId,
        panel: &mut BoxedPanel,
    ) -> egui_tiles::UiResponse {
        let mut ctx = PanelContext {
            ui,
            tile_id,
            session: self.session,
            outbox: &mut *self.outbox,
        };
        panel.ui(&mut ctx);
        egui_tiles::UiResponse::None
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
        _tiles: &egui_tiles::Tiles<BoxedPanel>,
        _tile_id: egui_tiles::TileId,
        _state: &egui_tiles::TabState,
    ) -> egui::Stroke {
        egui::Stroke::NONE
    }

    fn gap_width(&self, _style: &egui::Style) -> f32 {
        self.theme.gap
    }

    fn tab_bar_hline_stroke(&self, _visuals: &egui::Visuals) -> egui::Stroke {
        self.theme.border_stroke()
    }

    fn resize_stroke(&self, style: &egui::Style, state: egui_tiles::ResizeState) -> egui::Stroke {
        match state {
            egui_tiles::ResizeState::Idle => self.theme.border_stroke(),
            _ => style.visuals.widgets.hovered.fg_stroke,
        }
    }
}

pub fn default_dock() -> Dock {
    static SIDEBAR_FRACTION: f32 = 0.25;
    static VIEWPORT_FRACTION: f32 = 0.75;

    use egui_tiles::{Linear, LinearDir};

    let mut tiles = egui_tiles::Tiles::<BoxedPanel>::default();

    let viewport = tiles.insert_pane(Box::new(Viewport::default()));
    let explorer = tiles.insert_pane(Box::new(Explorer::default()));
    let output = tiles.insert_pane(Box::new(Output::default()));
    let properties = tiles.insert_pane(Box::new(Properties::default()));

    let sidebar = tiles.insert_vertical_tile(vec![explorer, properties]);
    let main = tiles.insert_container(Linear::new_binary(
        LinearDir::Vertical,
        [viewport, output],
        VIEWPORT_FRACTION,
    ));
    let root = tiles.insert_container(Linear::new_binary(
        LinearDir::Horizontal,
        [sidebar, main],
        SIDEBAR_FRACTION,
    ));

    egui_tiles::Tree::new("dock", root, tiles)
}
