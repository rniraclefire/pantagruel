mod editors;

use crate::{
    editor::{
        PropertyTarget, Request,
        commands::Command,
        dock::{Panel, PanelContext},
    },
    place::Place,
    theme::Theme,
    widgets::{layout::toolbar, search::Search, tree::TreeRow},
};
use std::collections::HashSet;

struct Field {
    label: String,
    name: ree::NameId,
    value: ree::Value,
    read_only: bool,
    instance_class: Option<Box<str>>,
}

fn fields(place: &Place, id: ree::InstanceId, search: &Search) -> Vec<(String, Vec<Field>)> {
    let reflection = place.reflection();
    let mut groups: Vec<(String, Vec<Field>)> = Vec::new();
    let mut seen = HashSet::new();

    for class in reflection.class_chain(place.class_id(id)) {
        for info in reflection.own_properties(class) {
            if !seen.insert(info.name) || info.is_deprecated() || !info.permits.allows("Read") {
                continue;
            }

            let label = reflection.name(info.name);
            if search.is_active() && !search.matches(label) {
                continue;
            }

            let instance_class =
                (info.script_type == ree::reflection::ScriptType::Instance).then(|| {
                    info.instance_type
                        .clone()
                        .unwrap_or_else(|| "Instance".into())
                });

            let value = match place.get(id, info.name) {
                Some(value) => value,
                None if instance_class.is_some() => ree::Value::Nil,
                None => continue,
            };

            let category = info.category().unwrap_or("Other");
            let index = match groups.iter().position(|(name, _)| name == category) {
                Some(index) => index,
                None => {
                    groups.push((category.to_owned(), Vec::new()));
                    groups.len() - 1
                }
            };

            groups[index].1.push(Field {
                label: label.to_owned(),
                name: info.name,
                value,
                read_only: info.read_only || !info.permits.allows("Write"),
                instance_class,
            });
        }
    }

    for (_, fields) in &mut groups {
        fields.sort_by(|lhs, rhs| lhs.label.cmp(&rhs.label));
    }
    groups
}

#[derive(Default)]
pub struct Properties {
    search: Search,
    collapsed: HashSet<String>,
}

impl Panel for Properties {
    fn title(&self) -> egui::WidgetText {
        "Properties".into()
    }

    fn ui(&mut self, ctx: &mut PanelContext<'_>) {
        ctx.ui.spacing_mut().item_spacing.y = 0.0;

        toolbar(ctx.ui, |ui| {
            self.search.ui(ui, "Search properties");
        });

        let &[id] = ctx.session.selection.as_slice() else {
            ctx.ui.centered_and_justified(|ui| {
                ui.weak(if ctx.session.selection.is_empty() {
                    "Nothing selected"
                } else {
                    "Multiple selected"
                })
            });
            return;
        };

        let mut groups = fields(&ctx.session.place, id, &self.search);
        let filtering = self.search.is_active();
        let name_width = (ctx.ui.available_width() * Theme::of(ctx.ui).property_name_split)
            .max(ctx.ui.spacing().interact_size.x);

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ctx.ui, |ui| {
                for (category, fields) in &mut groups {
                    let expanded = filtering || !self.collapsed.contains(category);

                    let header = TreeRow {
                        depth: 0,
                        has_children: true,
                        expanded,
                        selected: false,
                        draggable: false,
                    }
                    .show(ui, |ui| {
                        ui.strong(category.as_str());
                    });

                    if (header.toggled || header.response.clicked())
                        && !self.collapsed.remove(category)
                    {
                        self.collapsed.insert(category.clone());
                    }

                    if !expanded {
                        continue;
                    }

                    for field in fields {
                        if let Some(class) = &field.instance_class {
                            let edit = ui
                                .add_enabled_ui(!field.read_only, |ui| {
                                    editors::instance_ref(
                                        ui,
                                        ctx.session,
                                        name_width,
                                        &field.label,
                                        &field.value,
                                    )
                                })
                                .inner;
                            match edit {
                                editors::RefEdit::Unchanged => {}
                                editors::RefEdit::Pick => {
                                    ctx.outbox.request(Request::PickInstance(PropertyTarget {
                                        id,
                                        property: field.name,
                                        label: field.label.clone(),
                                        class: class.clone(),
                                    }));
                                }
                                editors::RefEdit::Set(Some(target))
                                    if !ctx.session.place.is_a(target, class) =>
                                {
                                    log::warn!("{} must be a {class}", field.label);
                                }
                                editors::RefEdit::Set(target) => {
                                    ctx.outbox.command(Command::SetProperty {
                                        id,
                                        name: field.name,
                                        value: target.map_or(ree::Value::Nil, ree::Value::Instance),
                                    });
                                }
                            }
                            continue;
                        }

                        let changed = ui
                            .add_enabled_ui(!field.read_only, |ui| {
                                editors::edit(
                                    ui,
                                    ctx.session,
                                    name_width,
                                    &field.label,
                                    &mut field.value,
                                )
                            })
                            .inner;

                        if changed {
                            ctx.outbox.command(Command::SetProperty {
                                id,
                                name: field.name,
                                value: field.value.clone(),
                            });
                        }
                    }
                }
            });
    }
}
