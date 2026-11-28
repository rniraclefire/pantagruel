mod context;
mod insert;
mod rows;
mod services;

use crate::{
    editor::{
        EditorState,
        commands::Command,
        dock::{DockContext, DockWidget},
        explorer::{
            context::context_menu,
            insert::{InsertPicker, creatable_classes},
            services::services,
        },
    },
    widgets::{layout::toolbar, search::Search, tree::TreeRow},
};
use rows::Row;
use std::collections::HashSet;

pub struct Rename {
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
    classes: Vec<Box<str>>,
}

impl Explorer {
    fn list(&mut self, ui: &mut egui::Ui, state: &mut EditorState, rows: Vec<Row>) {
        let place = &state.place;
        let selection = &state.selection;
        let commands = &mut state.commands;
        let dom = place.dom();

        let filtering = self.search.is_active();
        let row_height = TreeRow::height(ui);

        ui.spacing_mut().item_spacing.y = 0.0;
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            row_height,
            rows.len(),
            |ui, range| {
                for row in &rows[range] {
                    let Some(node) = dom.get(row.id) else {
                        continue;
                    };

                    let mut finished = false;
                    let renaming = self.rename.as_mut().filter(|r| r.id == row.id);

                    let out = TreeRow {
                        depth: row.depth,
                        has_children: row.has_children,
                        expanded: filtering || self.expanded.contains(&row.id),
                        selected: selection.contains(&row.id),
                    }
                    .show(ui, |ui| match renaming {
                        Some(rename) => {
                            let edit = ui.text_edit_singleline(&mut rename.text);
                            if std::mem::take(&mut rename.focus) {
                                edit.request_focus();
                            }
                            if edit.lost_focus() {
                                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                                    commands.push(Command::Rename {
                                        id: row.id,
                                        name: rename.text.clone(),
                                    });
                                }
                                finished = true;
                            }
                        }
                        None => {
                            ui.add(egui::Label::new(&*node.name.to_str_lossy()).truncate());
                        }
                    });

                    if finished {
                        self.rename = None;
                    }

                    out.response.context_menu(|ui| {
                        context_menu(
                            ui,
                            place,
                            selection,
                            commands,
                            &mut self.rename,
                            &mut self.insert,
                            row.id,
                        );
                    });

                    if out.response.clicked() {
                        commands.push(Command::Select(vec![row.id]));
                    }

                    let toggle = out.toggled || (row.has_children && out.response.double_clicked());
                    if toggle && !self.expanded.remove(&row.id) {
                        self.expanded.insert(row.id);
                    }
                }
            },
        );
    }
}

impl DockWidget for Explorer {
    fn title(&self) -> egui::WidgetText {
        "Explorer".into()
    }

    fn ui(&mut self, ctx: &mut DockContext<'_>) {
        ctx.ui.spacing_mut().item_spacing.y = 0.0;

        toolbar(ctx.ui, |ui| {
            self.search.ui(ui, "Search instances");
        });

        let rows = {
            let place = &ctx.state.place;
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
        };

        ctx.ui.scope(|ui| self.list(ui, ctx.state, rows));

        if let Some(picker) = &mut self.insert {
            if self.classes.is_empty() {
                self.classes = creatable_classes(ctx.state.place.reflection());
            }

            let first_frame = picker.focus;
            let shown = egui::Area::new(egui::Id::new("insert_picker"))
                .order(egui::Order::Foreground)
                .fixed_pos(picker.pos)
                .show(ctx.ui.ctx(), |ui| {
                    egui::Frame::popup(ui.style())
                        .show(ui, |ui| {
                            ui.set_width(220.0);
                            picker.ui(ui, &self.classes, &mut ctx.state.commands)
                        })
                        .inner
                });

            if shown.inner || (!first_frame && shown.response.clicked_elsewhere()) {
                self.insert = None;
            }
        }
    }
}
