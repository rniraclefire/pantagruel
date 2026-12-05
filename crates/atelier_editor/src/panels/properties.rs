use crate::{Editor, commands::Command, panels::properties::collection::Collection};
use atelier_ui::{text_field::TextField, theme::Theme, toolbar::Toolbar};
use std::collections::HashSet;

mod collection;
mod property;
mod value_editor;

#[derive(Clone, PartialEq, Eq, Hash)]
enum Node {
    Category(usize),
    Property(ree::NameId),
}

#[derive(Default)]
pub struct Properties {
    search: String,
    tree: egui_ltreeview::TreeViewState<Node>,
}

impl Properties {
    fn build_property_nodes(
        builder: &mut egui_ltreeview::TreeViewBuilder<Node>,
        editor: &mut Editor,
        id: ree::InstanceId,
    ) {
        for (
            idx,
            Collection {
                category,
                properties,
            },
        ) in collection::collect(editor, id).into_iter().enumerate()
        {
            builder.node(
                egui_ltreeview::NodeBuilder::dir(Node::Category(idx)).label(category.as_str()),
            );

            for mut property in properties {
                let mut changed = false;
                builder.node(
                    egui_ltreeview::NodeBuilder::leaf(Node::Property(property.name)).label_ui(
                        |ui| {
                            ui.spacing_mut().interact_size.y = Theme::of(ui).control_height;
                            changed = property.show(ui, editor).changed();
                        },
                    ),
                );

                if changed {
                    editor.commands.push(Command::SetProperty {
                        id,
                        name: property.name,
                        value: property.value,
                    });
                }
            }

            builder.close_dir();
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, editor: &mut Editor) {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.spacing_mut().interact_size.y = Theme::of(ui).row_height;

        Toolbar::show(ui, |ui| {
            ui.add(
                TextField::new(&mut self.search)
                    .hint("Search properties")
                    .min_width(ui.available_width()),
            );
        });

        let &[id] = editor.selection.as_slice() else {
            ui.centered_and_justified(|ui| {
                ui.weak(if editor.selection.is_empty() {
                    "Nothing selected"
                } else {
                    "Multiple selected"
                })
            });

            return;
        };

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                self.tree.set_selected(Vec::new());

                egui_ltreeview::TreeView::new(ui.make_persistent_id("properties"))
                    .allow_drag_and_drop(false)
                    .allow_multi_selection(false)
                    .show_state(ui, &mut self.tree, |builder| {
                        Self::build_property_nodes(builder, editor, id)
                    })
            });
    }
}
