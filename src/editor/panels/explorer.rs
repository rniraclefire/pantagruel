mod drag;
mod insert;
mod list;
mod pick;
mod rows;
mod selection;
mod services;

use crate::{
    editor::{
        Outbox, PropertyTarget, Request, Session,
        dock::{Panel, PanelContext},
    },
    widgets::{layout::toolbar, search::Search},
};
use insert::{Catalog, InsertPicker};
use services::services;
use std::collections::HashSet;

struct Rename {
    id: ree::InstanceId,
    text: String,
    focus: bool,
}

#[derive(Default)]
pub struct Explorer {
    search: Search,
    rename: Option<Rename>,
    expanded: HashSet<ree::InstanceId>,
    insert: Option<InsertPicker>,
    catalog: Option<Catalog>,
    anchor: Option<ree::InstanceId>,
    pick: Option<PropertyTarget>,
    drop_hover: Option<(ree::InstanceId, f64)>,
}

impl Explorer {
    fn handle_requests(&mut self, ui: &egui::Ui, session: &Session, outbox: &mut Outbox) {
        let mine = outbox.take_requests(|r| {
            matches!(
                r,
                Request::Rename(_) | Request::Insert(_) | Request::PickInstance(_)
            )
        });
        for request in mine {
            match request {
                Request::Rename(id) => {
                    self.rename = Some(Rename {
                        id,
                        text: session.place.name(id),
                        focus: true,
                    });
                }
                Request::Insert(id) => {
                    let pos = ui
                        .ctx()
                        .pointer_latest_pos()
                        .unwrap_or_else(|| ui.max_rect().center());
                    self.insert = Some(InsertPicker::new(id, pos));
                }
                Request::PickInstance(target) => self.pick = Some(target),
            }
        }
    }

    fn rows(&self, session: &Session) -> Vec<rows::Row> {
        let place = &session.place;
        let dom = place.dom();
        let game = place.world().game;
        let filter = self
            .search
            .is_active()
            .then(|| rows::matching_rows(&dom, game, |name| self.search.matches(name)));
        rows::flatten_rows(
            &dom,
            services(&dom, place.reflection(), game),
            &self.expanded,
            filter.as_ref(),
        )
    }

    fn insert_popup(&mut self, ctx: &egui::Context, session: &Session, outbox: &mut Outbox) {
        let Some(picker) = &mut self.insert else {
            return;
        };
        let catalog = self
            .catalog
            .get_or_insert_with(|| Catalog::new(session.place.reflection()));
        if picker.popup(ctx, catalog, &mut outbox.commands) {
            self.insert = None;
        }
    }
}

impl Panel for Explorer {
    fn title(&self) -> egui::WidgetText {
        "Explorer".into()
    }

    fn ui(&mut self, ctx: &mut PanelContext<'_>) {
        self.handle_requests(ctx.ui, ctx.session, ctx.outbox);
        ctx.ui.spacing_mut().item_spacing.y = 0.0;

        let mut cancel_pick =
            self.pick.is_some() && ctx.ui.input(|i| i.key_pressed(egui::Key::Escape));
        toolbar(ctx.ui, |ui| match &self.pick {
            Some(target) => cancel_pick |= pick::banner(ui, target),
            None => {
                self.search.ui(ui, "Search instances");
            }
        });
        if cancel_pick {
            self.pick = None;
        }

        let rows = self.rows(ctx.session);
        ctx.ui
            .scope(|ui| self.list(ui, ctx.session, ctx.outbox, &rows));

        drag::label(ctx.ui.ctx(), &ctx.session.place);
        self.insert_popup(ctx.ui.ctx(), ctx.session, ctx.outbox);
    }
}
