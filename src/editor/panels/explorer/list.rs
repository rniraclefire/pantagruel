use super::{Explorer, drag, rows::Row};
use crate::{
    editor::{
        DraggedInstances, Outbox, Session,
        commands::Command,
        menus::{self, MenuItem},
    },
    widgets::{
        text_field::text_field,
        tree::{TreeRow, TreeRowOutput},
    },
};

impl Explorer {
    pub(super) fn list(
        &mut self,
        ui: &mut egui::Ui,
        session: &Session,
        outbox: &mut Outbox,
        rows: &[Row],
    ) {
        let row_height = TreeRow::height(ui);
        let context = menus::explorer_context();
        let mut drop_hovered = None;

        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            row_height,
            rows.len(),
            |ui, range| {
                for row in &rows[range] {
                    if let Some(id) = self.row(ui, session, outbox, rows, row, &context) {
                        drop_hovered = Some(id);
                    }
                }
                drag::autoscroll(ui);
            },
        );

        let expandable = drop_hovered.filter(|&id| {
            rows.iter()
                .any(|row| row.id == id && row.has_children && !self.expanded.contains(&id))
        });
        self.hover_expand(ui, expandable);
    }

    fn row(
        &mut self,
        ui: &mut egui::Ui,
        session: &Session,
        outbox: &mut Outbox,
        rows: &[Row],
        row: &Row,
        context: &[MenuItem],
    ) -> Option<ree::InstanceId> {
        let selected = session.selection.contains(&row.id);
        let shown = self.draw_row(ui, session, outbox, row, selected)?;
        let response = &shown.response;

        response.context_menu(|ui| menus::show_items(ui, context, session, &mut outbox.actions));

        if self.pick.is_some() {
            if response.hovered() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
            }
            if response.clicked() {
                self.finish_pick(&session.place, row.id, outbox);
            }
        } else if response.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            let ids = self.click_selection(modifiers, session, rows, row.id);
            outbox.command(Command::Select(ids));
        } else if response.secondary_clicked() && !selected {
            outbox.command(Command::Select(vec![row.id]));
        }

        if response.drag_started() {
            if !selected {
                outbox.command(Command::Select(vec![row.id]));
            }
            let ids = drag::selection(session, row.id);
            if !ids.is_empty() {
                egui::DragAndDrop::set_payload(ui.ctx(), DraggedInstances(ids));
            }
        }

        let drop_hovered = self.drop_target(ui, &session.place, outbox, row.id, response);

        let toggle = shown.toggled || (row.has_children && response.double_clicked());
        if toggle && !self.expanded.remove(&row.id) {
            self.expanded.insert(row.id);
        }

        drop_hovered
    }

    fn draw_row(
        &mut self,
        ui: &mut egui::Ui,
        session: &Session,
        outbox: &mut Outbox,
        row: &Row,
        selected: bool,
    ) -> Option<TreeRowOutput> {
        let name = session
            .place
            .dom()
            .get(row.id)?
            .name
            .to_str_lossy()
            .into_owned();
        let mut finished = false;
        let renaming = self.rename.as_mut().filter(|rename| rename.id == row.id);

        let shown = TreeRow {
            depth: row.depth,
            has_children: row.has_children,
            expanded: self.search.is_active() || self.expanded.contains(&row.id),
            selected,
            draggable: self.pick.is_none(),
        }
        .show(ui, |ui| match renaming {
            Some(rename) => {
                let edit = ui.add(text_field(ui, &mut rename.text));
                if std::mem::take(&mut rename.focus) {
                    edit.request_focus();
                }
                if edit.lost_focus() {
                    if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        outbox.command(Command::Rename {
                            id: row.id,
                            name: rename.text.clone(),
                        });
                    }
                    finished = true;
                }
            }
            None => {
                ui.add(egui::Label::new(name).truncate());
            }
        });

        if finished {
            self.rename = None;
        }
        Some(shown)
    }
}
